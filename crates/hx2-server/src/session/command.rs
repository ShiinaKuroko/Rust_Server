//! 读线程 → 世界循环的请求。
//!
//! 读线程只拆包、不做判断；凡是需要看世界状态的分支，都变成这里的一个变体。
//! 反过来说，不碰世界状态、也不需要回包的上行包不该出现在这里——
//! 「右键使用物品」「右键点场景」现在只打日志，留在读线程就地处理。

use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::Arc;

/// 一条上行包翻译成的动作。`connection_id` 由读线程接入时分配，全局唯一。
pub enum ClientCommand {
    /// 新连接接入，登记写队列和 ENTERCODE 校验码。
    ///
    /// 必须早于该连接的任何其它命令到达，后续命令全靠 `connection_id` 找连接。
    Attach {
        connection_id: u64,
        peer: String,
        /// 连接克隆，世界循环下线时要靠它真的 shutdown（见 `SessionState::close_socket`）。
        stream: TcpStream,
        writer: Sender<Vec<u8>>,
        enter_code: u32,
        /// 读线程退出信号，世界循环处理下线时置位。
        shutdown: Arc<AtomicBool>,
    },

    /// 连接结束（读线程退出或读包出错）。世界循环负责把实体摘出九宫格。
    Detach { connection_id: u64 },

    /// 客户端回传的 MAC 包（849 字节）。解出 actor_id，回 TURNRUN。
    Mac { connection_id: u64, packet: Vec<u8> },

    /// 容器上行 (5,7)。`body` 已切掉 4 字节包头。
    Container { connection_id: u64, body: Vec<u8> },

    /// 客户端确认地图读完了（0x1047 的 cmd 6）。唯一真正「进世界」的时机。
    ///
    /// 0x1047 一号两用：进图时 body = `[u32 6]`，进世界后同一动作号是**仓库命令**
    /// （cmd 1 存钱 / 2 取钱 / 3 仓库升级 / 5 设目标 / 7 翻页）。分流在 `scene.rs`，
    /// 仓库命令走下面的 `Depot`。
    MapLoaded { connection_id: u64 },

    /// 仓库命令（上行 0x1047，body = `[u32 cmd][参数...]`）。
    ///
    /// 只有进图之后客户端才会发这些；进图那一条（cmd 6、body 4 字节）已经在
    /// `scene.rs` 里分给 `MapLoaded`，不会进这里。
    Depot {
        connection_id: u64,
        body: Vec<u8>,
    },

    /// 移动（ACTION_MOVE）。整包带过来，世界循环再解。
    Move { connection_id: u64, packet: Vec<u8> },

    /// 施法（ACTION_SKILL_CAST）。同上。
    SkillCast { connection_id: u64, packet: Vec<u8> },

    /// 切行走模式（ctrl+z）。
    MoveMode { connection_id: u64 },

    /// PK 模式上报（0x103F）。只有子类型 5 是切模式，3/4 是查询。
    PkMode {
        connection_id: u64,
        subtype: u16,
        mode: u8,
    },

    /// UI 设置上报（80 字节），进图时原样填回私有上下文。
    UiSettings {
        connection_id: u64,
        body: Vec<u8>,
    },

    /// 右键使用背包物品（0x1042）。body 20 字节：
    /// `[u32 uid_low][u32 uid_high][u32 16][u32 0][u32 打包坐标(x<<16|y)]`。
    ///
    /// 物品效果（回血/回蓝/BUFF/回复量）统一走效果框架，
    /// 绝不能在这里给每件物品写一条分支。
    UseItem {
        connection_id: u64,
        body: Vec<u8>,
    },

    /// 右键把背包物品丢到地上（0x1044）。body 16 字节：
    /// `[8 字节 uid][u16 x][u16 y][u32 容器号]`。
    ///
    /// 比参考源码的 `CS_THROWGOODS_CONTEXT` 少 4 字节 `nPos`（那是 20 字节），
    /// 所以格位只能拿 uid 去账本里反查。落地后生成的是 **CBox 地面盒**，
    /// 不是物品实体（version.1 的 class 6，见 hx2-world/src/thing.rs）。
    DropGoods {
        connection_id: u64,
        body: Vec<u8>,
    },

    /// 客户端请求下线（0x102A）。存盘后置 shutdown，让读线程收尾。
    Logout { connection_id: u64, flag: u32 },

    /// GM 调试 API 要求重发主角上下文（改等级 / 换装备后刷面板）。
    ///
    /// 不来自网络：GM 命令跑在独立监听线程里，只有 `Arc<AppState>`，
    /// 拿不到 `&mut WorldState`，所以把「重发 `(5,2)`」这件事投给世界循环做。
    RefreshHero { actor_id: i32 },

    /// GM / 坐骑 / 药水 / 技能要求改移速等级（0..8）。
    ///
    /// 世界循环里做两件事：改实体上的 `speed_level`、重发主角私有上下文。
    /// **不发 0x1002 销毁包** —— 主角不是 ThingTable 里的普通实体，销毁会让
    /// 客户端把它降级成 CActor（期望 97 字节私有上下文），再发 329 字节的
    /// CHero 结构就长度不符，人物直接消失（2026-12-02 trace 实测）。
    SetSpeedLevel { actor_id: i32, level: u8 },

    /// GM 下发一条「属性刷新」动作（THING 动作 0x1035），并同步服务端实体。
    ///
    /// 客户端 `CCreatureAction_Creature_OpenBox_CSC`（`ThingClient!0x10017720`）
    /// 读完 body 的 `[u32 1][u32 propId][u32 value]` 后，末尾会
    /// `v4 = GetPropNum(40); sub_10019F20(&v4)` 按新等级重算动画帧 —— 这是目前
    /// 唯一能让「改了移速等级、客户端画面立刻变快/变慢」的通道。
    /// root 0x0F 的 `SC_SyncProp` 只写属性值不重算动画（2026-12-03 实测）。
    ///
    /// 所以这条命令做两件事：① 发动作包让客户端重算动画；② 改服务端实体
    /// 的 `speed_level`，否则客户端 4 秒走完、服务端还按旧节奏走 15 秒。
    BrushProp { actor_id: i32, prop_id: u32, value: u32 },

    /// GM 要求把角色瞬间搬到指定格（联调测速 NPC / 复活点 / 跨图前先定位）。
    ///
    /// 只改服务端的 tile 并广播一个点（客户端当「校正摆位」直接摆过去），
    /// 不走「从旧位置走过去」那条路——否则走 400 格要好几分钟。
    /// 不切地图：目标图必须和当前图一致，换图要走正常的切图流程。
    Teleport { actor_id: i32, x: i16, y: i16 },

    /// GM 开/关「移动 gap 面板」：屏幕上方固定公告位每 200ms 刷一条
    /// 「跑了多久 / 应走几格 / 服务端插值位置 / 目的地」。
    ///
    /// 用途是量「客户端动画」和「服务端插值」差多少：服务端看不见客户端画面，
    /// 只能把自己的推算摆到屏幕上让用户对照。
    ToggleGapPanel { actor_id: i32, on: bool },

    /// GM 要求把装备栏与背包里的物品上下文再发一遍（`(5,1)` 私有上下文 + 容器记录）。
    ///
    /// 联调用途：客户端第一次收到某件物品的上下文时，走的是工厂里「只 memcpy、不解析效果」
    /// 的那条路，所以装备详情页的词条行永远是空的。第二次收到同一件物品的上下文才有可能
    /// 走「重建并解析效果」的那条路。这个命令就是制造第二次。
    RefreshItems { actor_id: i32 },

    /// GM 要求把背包某一格里的装备穿上（右键穿戴的备用入口）。
    ///
    /// 2026-11-23 实测：客户端右键**装备**根本不发 0x1042
    /// （`MedicineClient!sub_10002EF0` 查不到使用效果就直接 return），
    /// 所以服务端永远收不到这个事件。GM 命令绕开客户端直接调同一段穿装备逻辑。
    /// `force` 为真时跳过职业/等级限制（只给 GM 调试用）。
    WearFromBag { actor_id: i32, bag_place: i32, force: bool },

    /// GM 要求真实扣血（不是覆盖显示值）。
    ///
    /// 验药必须有「血不满」这个前提：`hp` 命令只改下发值，服务端 `ActorRuntime.hp`
    /// 还是满的，喝药会被 `heal` 的上限钳住，血条纹丝不动——看起来像药没用。
    /// 这个变体走战斗同一套 `take_damage`，把真实血量打下去。
    Damage { actor_id: i32, amount: i32 },

    /// GM 要求把血量上限改大、当前血设成 10%（用户 2026-11-26 要测自动补血）。
    /// 只改运行时，不动存档：重登会从库里读回原值。
    SetHpCap { actor_id: i32, hp_max: i32 },

    /// GM 要求往客户端推一条屏幕浮动提示（SMT_FLOAT，走 (5,5) 的 0x103E）。
    /// 存在意义是单独验提示通道，不必先制造「血满 / 已有更强 BUFF」这些前置条件。
    Notice {
        actor_id: i32,
        text: String,
        message_type: i32,
    },

    /// 客户端点地上的掉落盒（0x103B）。`box_uid` 是盒子的 8 字节 uid，
    /// `subtype` 是上行尾部的 u32（实测看是 1 还是 3）。
    ///
    /// 服务端要做的是：回一条让客户端把 4×6 物品列表窗口（135）弹出来的下行，
    /// 再按客户端的请求把盒子里的东西交给它。下行格式还没定案，
    /// 先用这个变体把上行包体记下来。
    OpenBox {
        connection_id: u64,
        box_uid: i64,
        subtype: u32,
    },

    /// GM 要求在该角色脚下凭空生成一只掉落盒（不占背包、不经过客户端操作）。
    ///
    /// 联调用途：测试掉落/拾取链路时不用每次先往背包塞一件再右键丢到地上。
    GmDropGoods {
        actor_id: i32,
        goods_id: i32,
        number: i32,
    },

    /// GM 要求把一段 HTML 推到该角色的交互窗口（root 5 / main 9 / 子类型 0）。
    ///
    /// 联调用途：确认这条通道打不打得开 `CInteractWindow`（窗口 460）。
    /// 传的是原始字节不是 String —— 客户端要 GBK，而 Rust 标准库没有 GBK 编码器，
    /// 编码在调用方（GM 命令读文件）就已经完成，这一层不做任何转换。
    GmInteract { actor_id: i32, html: Vec<u8> },

    /// 客户端在交互窗口里点了 <a href>（上行 root 5 / main 9 / 子类型 0）。
    ///
    /// body 原样带过来：它由 [u16 子类型] + 一串字节组成，子类型 0 时后面是
    /// GBK 编码的 href 字符串加结尾 NUL。解析放在 interact 层做，这一层不解释。
    InteractReply { connection_id: u64, body: Vec<u8> },

    /// 客户端右键点了一个场景实体（上行 root 5 / main 5 / action 0x1038）。
    ///
    /// payload = `[u32 uid_low][u32 uid_high]`，整包 14 字节 = 6 头 + 8 body。
    /// 依据伪服 `hx2server/interaction.py:20-31`（真机抓包验证过）：
    /// `struct.pack("<HHHII", 5, 5, NPC_MEET_ACTION, self.UID, 0)` —— **uid_high 恒为 0**。
    /// 客户端只对「可对话的 NPC」发这条；解析放 npc 层，这一层只转发原始字节。
    NpcMeet { connection_id: u64, payload: Vec<u8> },

    /// GM 推一条系统公告（客户端右侧那个公告图标，ChatClient 的 CBulletin 家族）。
    ///
    /// 通道还没定案，interact::send_sys_notice 会同时试 (1,13) 和 (2,13) 两条。
    GmNotice { actor_id: i32, text: String },

    /// GM 把一段**原始字节**直接推给该角色的场景服连接。
    ///
    /// 未知包格式排查时，改一次源码 + 重启太慢；有这条就能逐字节试：
    /// raw <角色> <hex>，hex 里的空格会被忽略。
    GmRaw { actor_id: i32, bytes: Vec<u8> },

    /// GM 要求把该角色身上所有状态的剩余时间压到 N 秒。
    ///
    /// 只给调试用：BUFF 的规则里有「剩余 5 分钟提醒一次」，正常要等 25 分钟才看得到，
    /// 压到 5 秒就能立刻验证。清掉 `low_time_warned` 并重发 ADD 让客户端图标倒计时同步，
    /// 只改内存不落库。
    BuffRush { actor_id: i32, seconds: u32 },

    /// GM 让角色掉「上限的百分比」血和蓝（默认 50%）。
    ///
    /// 验回复药的前提是「血蓝都不满」。hp 命令只改下发值，服务端真血量还是满的，
    /// 喝药会被上限钳住；hurt 只能扣血、扣不了蓝。这条同时扣两样，且按上限算，
    /// 所以血满时也能稳定掉一半。
    Drain { actor_id: i32, percent: u32 },

    /// GM 要求直接给该角色弹个人仓库窗口（`(5,5) 0x1047`）。
    ///
    /// 正常入口是右键点仓库掌柜（`NpcMeet`），但那个要人跑到 NPC 旁边；
    /// 这条是调试用的旁路，验窗口格式时不用找 NPC。
    OpenDepot { actor_id: i32 },

    /// GM 要求直接给该角色弹 NPC 商店窗口（`(5,5) 0x1045`，subcmd 0）。
    ///
    /// 正常入口是右键点商人 NPC（`NpcMeet`），但那个要人跑到 NPC 旁边、而且要先在
    /// `npc_shop.res` 里匹配上；这条旁路只验窗口格式。
    ///
    /// `npc_uid` 为 None 时由世界循环挑「当前地图上第一个商人 NPC」；
    /// `arg_a` / `arg_b` 是客户端 `sub_1001B280` 读的 `a2[0]` / `a2[1]`，语义未知，
    /// 所以留成旋钮（改 GM 命令的参数即可，不用重启客户端）。
    OpenShop {
        actor_id: i32,
        npc_uid: Option<u32>,
        /// body 里第 1 个 u32。客户端 `CNpcTrade::OnAction` 把它存进 CNpcTrade+12，
        /// 后面既当 `sub_1001E150` 的 a2（交易对象的查找/创建键），又当 OnTimer
        /// 里 `sub_1002F700(shop, f0, f1)` 的第一个参数。None = NPC 的 uid_low。
        body_f0: Option<u32>,
        /// body 里第 2 个 u32（同上，进 CNpcTrade+16）。None = 0。
        body_f1: Option<u32>,
        /// 子体里的 A（`sub_1001B280` 读成 `a2[0]`）。None = uid_low。
        arg_a: Option<u32>,
        /// 子体里的 B（`a2[1]`）。None = 0。
        arg_b: Option<u32>,
    },
    /// 客户端 0x1045 上行：商店买/卖/修理请求（整包原样交给世界循环解析）。
    ShopTrade { connection_id: u64, packet: Vec<u8> },

    /// 客户端 `root = 3` 频道聊天上行（`body` 为不含 root 的原始聊天包体）。
    Chat { connection_id: u64, body: Vec<u8> },

    /// 客户端 `0x1070` 神魔天赋加点上行。
    SkillV2Study { connection_id: u64, skill_v2_id: u16 },
}
