//! 进图之后的 THING 包（root = 5）。
//!
//! 时序见客户端 trace.txt：收到 (2,2) TURNRUN 后客户端自己读本地地图
//! （"载入地图耗时 156"），然后等 `(5,1)` 的主角私有信息才
//! "开始创建主角! [uid = 000175F400080001]"。
//!
//! 布局来自前人伪服 `hx2server/hero_context.py`（已跑通另一个客户端版本），
//! 这里逐偏移复刻并按字节断言。

pub const CMD_ROOT_THING: u16 = 5;  // THING 的根消息号。
pub const THING_MAIN_PRIVATE_CONTEXT: u16 = 1;  // (5,1)：主角私有信息。
/// (5,2)：公有信息（别人/NPC/怪物出现在视野里）。头是 `<HHIIHH>`，
/// 最后一个 u16 是 **body 字节数**（伪服 `npc.py:1856` 实证：
pub const THING_MAIN_PUBLIC_CONTEXT: u16 = 2;  // `struct.pack("<HHIIHH", 5, ROOTTHING_SC_PUBLIC_CONTEXT, uid_low, 0, class, body_size)`）。
pub const THING_MAIN_ACTION: u16 = 5;  // (5,5)：THING 动作包（走、攻击等）。客户端 version.1 用 5 而不是原厂源码的 4。
/// (5,9)：交互（NPC 对话 / 任务 / 技能学习）窗口。
///
/// 依据 `InteractClient!sub_1000E5E0` 里的注册调用
/// `pServerGlobal->vtable[3]()->vtable[12](sink, 5, 9)`，接收器是
/// `sub_1000EC00`，**它是 `__stdcall(data, len)`、第一个 u16 直接当子类型读**，
/// 所以这条包的 body 里**没有 8 字节 uid 前缀**，和 (5,5) 动作包不是一种排布。
pub const THING_MAIN_INTERACT: u16 = 9;

/// (5,5) 动作包里「杂项消息」的事件号：客户端 CMiscMsgCenter 监听的就是它。
///
/// 2026-12-11 定案（推翻源码算出来的 0x176）：反汇编
/// WndMgr!sub_1005BAC0（CMiscMsgCenter::Start）里写死
/// mov $0x105b,%edx + push $0x3（SRC_TYPE_ID_ACTOR），
/// 而原厂源码 MAINACTION_CIRCULTYPE_CSC=1 与 MAINACTION_MSGID_LUA_LABLE=118
/// 算出来是 0x176。二进制版的 CIRCULTYPE 枚举与源码不同，**以二进制的 0x105B 为准**。
///
/// 实测：[u16 5][u16 5][uid_low][uid_high][u16 0x105B][u32 nMSGID]... 发出去，
/// 客户端 CDropScrollWnd 的图标链表立即增长；把 main 换成 4（源码值）则完全没反应。
pub const THING_ACTION_EVENT: u16 = 0x105B;

/// 杂项消息（DMiscFormat.h 的 MISCMSGBASE 枚举）里我们用到的那几个。
///
/// ⚠ 数值来自**二进制**，不是源码：源码 MSGID_ADDPOINT=0, REMOVEPOINT=1, PLAYSOUND=2,
/// SELECTACTOR=3, ADDSCROLL=4, REMOVESCROLL=5；二进制里没有 SELECTACTOR 这一项，
/// 所以整体左移一位 —— 反汇编 sub_1005B2D0 调 OnEvent(199, 1, ...)（ADDSCROLL），
/// sub_1005B310 调 OnEvent(199, 2, ...)（REMOVESCROLL）。
pub const MISC_MSG_ADD_TASK_POINT: u32 = 0;    // CTaskPointMgr 添加大地图任务标点
pub const MISC_MSG_REMOVE_TASK_POINT: u32 = 1; // CTaskPointMgr 删除大地图任务标点
pub const MISC_MSG_ADD_SCROLL: u32 = 3;     // CDropScrollWnd::OnEvent 事件 1
pub const MISC_MSG_REMOVE_SCROLL: u32 = 4;  // 事件 2，按 scrollID 删
pub const MISC_MSG_CLEAR_SCROLL: u32 = 5;   // 事件 3，全清

/// `tagLUATASKPOINT` 长度（88 字节小端，`WndMgr!sub_10078420` 实证）。
pub const TASK_POINT_LEN: usize = 88;

/// 编码一条 `0x105B` 大地图任务标点包（`CTaskPointMgr`）。
///
/// 布局：`[i32 msg_id][i32 point_id][i32 map_id][i32 x][i32 y][i32 icon_type][char desc[64]]`。
/// `icon_type` 仅 14 个预加载值有效：`0..=3`, `10..=14`, `50..=54`。
#[allow(clippy::too_many_arguments)]
pub fn encode_task_point(
    actor_uid: i64,
    msg_id: u32,
    point_id: i32,
    map_id: i32,
    x: i32,
    y: i32,
    icon_type: i32,
    desc_gbk: &[u8],
) -> Option<Vec<u8>> {
    let mut body = Vec::with_capacity(TASK_POINT_LEN);
    body.extend_from_slice(&msg_id.to_le_bytes());
    body.extend_from_slice(&point_id.to_le_bytes());
    body.extend_from_slice(&map_id.to_le_bytes());
    body.extend_from_slice(&x.to_le_bytes());
    body.extend_from_slice(&y.to_le_bytes());
    body.extend_from_slice(&icon_type.to_le_bytes());
    let mut desc = [0u8; 64];
    let copy_len = desc_gbk.iter().position(|&b| b == 0).unwrap_or(desc_gbk.len()).min(63);
    desc[..copy_len].copy_from_slice(&desc_gbk[..copy_len]);
    body.extend_from_slice(&desc);
    let mut packet = vec![0u8; crate::wire::THING_ACTION_HEAD_LEN + body.len()];
    let len = crate::wire::encode_thing_action(actor_uid, THING_ACTION_EVENT, &body, &mut packet)
        .ok()?;
    packet.truncate(len);
    Some(packet)
}

/// 读条进度条：payload 是 `tagLUASHOWPROCESSBAR`
/// （`[i32 毫秒][i32 x][i32 y][char 描述[33]][i32 正向]`，毫秒 <= 0 表示收起）。
///
/// 源码里是 `MSGID_SHOWPROCESSBAR = 7`，二进制和 ADDSCROLL 一样少一位 → 6。
/// 待实测：若客户端没反应，先把这个值改成 7 试一次，别改其他地方。
pub const MISC_MSG_SHOW_PROCESS: u32 = 6;

/// 卷轴图标在客户端里的边长（px）：sub_100246D0 里矩形的宽高都是 36。
///
/// 只用于服务端排版推算（例如判断 8 个图标会不会超出窗口），不参与协议。
pub const DROP_SCROLL_ITEM_SIZE: u32 = 36;

/// 卷轴回调串的长度上限（含结尾 NUL）。
///
/// 客户端 LUAADDSCROLL.callback 是 char[65]（源码版），二进制版实测是内联字符串、
/// 没有固定长度校验；我们按 64 字节 + NUL 发送，和源码版一致，避免超长串。
pub const DROP_SCROLL_CALLBACK_MAX: usize = 64;


/// 客户端报告「地图加载完」。客户端发的是短包 `(5,5,action)`——
/// THING 动作一般不带 UID，action 落在 body 偏移 4（见伪服 `world_action`）。
///
/// 伪服注释：先前只发到 POINT（16 字节）时客户端会回 0x1047 但走不完 CreateNewWorld，
/// 所以主角必须等这个包之后再下发。
pub const THING_ACTION_MAP_LOADED: u16 = 0x1047;

pub const CLIENT_THING_ACTION_OFFSET: usize = 4;  // 客户端发来的 THING 动作包：`<HHH>` = root + main + action。

pub const PRIVATE_CONTEXT_HEADER_LEN: usize = 16;  // `<HHIIHH>`：root + main + uid_low + uid_high + thing_class_id + 保留。
/// header 之后的上下文长度。
///
/// 依据是客户端自己的硬校验，不是伪服常量：`ThingClient.dll` 的
/// `CHero::OnSetPrivateContext`（`sub_10012F60`，反编译原文）
///
/// ```c
/// if ( a2 != 0 && n329 == 329 ) { sub_10020F20(this + 16, a2, 329); ... return 1; }
/// else { Trace("CHero::OnSetPrivateContext Failed! [nLen != sizeof(SACTOR_PROPERTY_PRIVATE)]"); return 0; }
/// ```
///
/// 也就是 **`sizeof(SACTOR_PROPERTY_PRIVATE) == 329`**（0x149）。
///
/// 注意 329 是**数据区**长度，不含 16 字节的 `[root][main][uid_low][uid_high][class][pad]` 头——
/// 两次实测坐实了这一点：发 333（数据区 317）报错，发 329（数据区 313）仍然报错；
/// 若 329 指整包则第二次必过。所以整包 = 16 + 329 = **345**。
///
pub const PRIVATE_CONTEXT_LEN: usize = 0x149;  // 伪服的 `HERO_PRIVATE_CONTEXT_SIZE = 0x13D`（317）针对的是另一个客户端版本，不能照抄。
pub const THING_CLASS_HERO: u16 = 1;  // 主角的 thing 类别。
pub const HERO_BASE_STAT: u32 = 100;  // 属性区没被战斗属性覆盖的槽位填这个基线值。
pub const EQUIPMENT_CONTAINER_ID: u32 = 1;
pub const INVENTORY_CONTAINER_ID: u32 = 2;
/// 面板属性槽在私有上下文数据区里的落点：selector 11..=34 共 24 槽，每槽 4 字节。
///
/// 起点 0x79 的推导链（两处独立吻合，不是估的）：
/// 1. `CHero::OnSetPrivateContext`（`ThingClient!sub_10012F60`）第一句就是
///    `sub_10020F20(this + 16, body, 329)` —— 整块 329 字节被 memcpy 到 `this + 16`，
///    所以 `CHero::SetPropNum` 里的 `this + X` 恒对应 body 偏移 `X - 16`。
///    紧接着它把 `*(this + 69)` 钳到 0..8，69 - 16 = 53 = 0x35，而 0x35 正是本结构体的
///    `movement_speed_level`，两条路径对上同一格。
/// 2. `SetPropNum` 的 `case 0xB`（selector 11）写 `this + 137`，137 - 16 = 121 = 0x79。
///
/// 步长 4，第 24 槽（selector 34）落在 0xD5，所以属性区是 `0x79..0xD9`。
pub const ATTRIBUTE_SLOT_COUNT: usize = 24;

/// 属性区起点：selector 11。
pub const ATTRIBUTE_SLOT_START: usize = 0x79;

/// 五维（力 / 体 / 智 / 精 / 敏）在数据区里的落点。
///
/// 顺序不是想当然：`WndMgr!sub_1002AE20` 往面板前五格写的 selector 依次是
/// **1010 / 1012 / 1016 / 1018 / 1014**（敏捷排在最后，编号反而最小），
/// 而 `WndToolTip.res`（客户端包 `1c756d6b`）的「状态栏」组 201~205 是
/// 力量 / 体质 / 智力 / 精神 / 敏捷。四条语义按 `SetPropNum` 的 case 落到数据区：
/// 1010 → `this+117` → 0x65、1012 → 121 → 0x69、1016 → 129 → 0x71、
/// 1018 → 133 → 0x75、1014 → 125 → **0x6D**。
///
/// ⚠ 0x6D 历史上被当成「携带金钱」在用（`sync.rs` 与 `docs/HX2/属性与伤害公式.md` 同源错误），
/// 实际它是敏捷槽 —— 面板第 5 格会显示这个数，填金币就是把金币当敏捷画出来。
pub const FIVE_ATTR_OFFSETS: [usize; 5] = [0x65, 0x69, 0x71, 0x75, 0x6D];
/// 属性区覆盖范围：`0x79..0xD9` 每 4 字节一个槽（24 槽 = 96 字节）。
///
/// 起点是 **`0x79` 不是 `0x71`**：客户端 `ThingClient!sub_10013270` 的 selector
/// `11`（`case 0xBu`）写 `this+137` = `+0x89`，减去 16 字节包头正好 `0x79`。

/// UI 设置（九个显示开关 + 快捷栏）在私有上下文数据区里的落点。
///
/// 证据：WndMgr.dll `sub_10050F90`（主角私有上下文 onReceived 的 UI 刷新层）末尾
/// `sub_1007BBC0(v6 + 245, 80)` —— 245 = 0xF5；`sub_1007BBC0` 里第一句是
/// `if (a2 == nullptr || n80 == 0 || *a2 == 0) return 0;`，说明这 80 字节第 0 个字节为 0
/// 时客户端直接跳过。我们此前一直发 0，所以设置永远不恢复。
pub const UI_SETTINGS_OFFSET: usize = 0xF5;  // 0xF5 + 80 = 0x145 = 325 < 329，尾巴 4 字节留空。
pub const UI_SETTINGS_LEN: usize = 80;

/// 名字颜色（属性 1064 = 0x428）在私有上下文数据区里的落点。
///
/// 证据链（PKClient.dll）：
/// 1. `CHero::SetPropNum`（ThingClient!sub_10013270）的 `case 0x428` 写 `this+93`，
///    减去 16 字节包头 = 数据区 `+0x4D`。
/// 2. PKClient!sub_1000BF30 取 `(*(playerVtable+100))(player, 1064)` 当颜色用，
///    经 sub_1000A390 转 RGB565：`((u8)a2>>3) | (a2>>5)&0x7E0 | (a2>>8)&0xF800`
///    —— 即该 DWORD 是 Windows COLORREF 格式 `0x00BBGGRR`。
/// 3. 我们一直填 0 = 黑色，这就是「勾选显示玩家名称后名字是黑的」。
///
/// 用纯白 0x00FFFFFF：三个通道都满，通道顺序反了也还是白。
pub const NAME_COLOR_OFFSET: usize = 0x4D;
pub const NAME_COLOR_WHITE: u32 = 0x00FF_FFFF;

/// 神魔修验三字段（`CHero::SetPropNum` 实证，减 16B 包头）。
pub const SHENMO_SIDE_OFFSET: usize = 0x59;  // selector 1071 (0=未入道, 1=魔道, 2=神道)
pub const SHENMO_LEVEL_OFFSET: usize = 0x5D; // selector 1072 (0..=100)
pub const SHENMO_EXP_OFFSET: usize = 0x145;  // selector 1073 (325..329，占满 329B 末尾)

/// 主角阵营（selector 5，`CHero::SetPropNum` 写 `this+113`，减 16 = `+0x61`）。
///
/// `camp.cse` 中 `0` 为怪物阵营（对怪物关系 `+100` 友好，画黄圈不可打），
/// `1` 为华夏阵营（对怪物关系 `-100 < -50` 敌对，画红圈可攻击）。
pub const CAMP_OFFSET: usize = 0x61;
pub const HERO_CAMP_HUAXIA: u32 = 1;

/// 身上金钱（selector **1003**）在数据区里的落点。
///
/// 证据链（2026-11-23，全是客户端静态证据，没有一条来自伪服）：
/// 1. `CHero::SetPropNum`（`ThingClient!sub_10013270`）里 1003 走的是单独一支：
///    `else if ( n1003 == 1003 ) { *(_DWORD *)(this + 233) = a3; }`，233 − 16 = 217 = 0xD9。
/// 2. `WndMgr!sub_1004F860` 依次读 `GetPropNum(1003)` / `(1004)` / `(1005)` 并分别
///    套上「身上金钱」/「仓库金钱」/「经验」三个标签格式化输出。
/// 3. `SkillClient!sub_100033B0` 与 `TradeClient` 共 6 处拿 1003 比「钱够不够」、
///    拿 1005 比「经验够不够」，与 2 的语义互相印证。
pub const MONEY_OFFSET: usize = 0xD9;

/// 仓库金钱（selector **1004**）：`case 0x3EC` → `this + 237` → 237 − 16 = 221 = 0xDD。
pub const DEPOT_MONEY_OFFSET: usize = 0xDD;

/// 经验（selector **1005**）：`case 0x3ED` → `this + 241` → 241 − 16 = 225 = 0xE1。
///
/// 面板第 25 格（`WndMgr!sub_1002AE20` 的 `+111`）读的就是它。
pub const EXPERIENCE_OFFSET: usize = 0xE1;

/// selector **1007** 与 **1008** 的落点，语义未知，保持 0。
///
/// `case 0x3EF` → `this + 245` → 0xE5；`case 0x3F0` → `this + 249` → 0xE9。
/// 历史上这两格被误填成装备/背包容器的 dwID —— 那是伪服从别的客户端版本抄来的偏移，
/// 真正的容器 selector 是 1060 / 1061（下面 `CONTAINER_*` 那两格）。
pub const UNKNOWN_1007_OFFSET: usize = 0xE5;
pub const UNKNOWN_1008_OFFSET: usize = 0xE9;

/// 一个主角进图时要下发的字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroPrivateContext {
    pub name: Vec<u8>,  // GBK 名字，最长 16 字节（字段本身 17 字节，留一个 NUL）。
    pub x: u16,
    pub y: u16,
    pub sex: u32,
    pub level: u32,  // 显示等级；下发时减 1（客户端显示时加回来）。
    pub profession: u32,
    pub hp: u32,
    pub hp_max: u32,
    pub mp: u32,
    pub mp_max: u32,
    pub movement_mode: u32,
    pub movement_speed_level: u32,
    pub user_id: u32,
    pub actor_id: u32,
    pub face: u32,
    pub hair_style: u32,
    /// 身上金钱（selector **1003**，落点 `MONEY_OFFSET` = 0xD9），来自 `lHoldMoney`。
    ///
    /// 历史上这字段叫「身上现金」但**从来没被 encode 过**，而且曾经占过 0x6D（敏捷槽）。
    /// 2026-11-23 从 `CHero::SetPropNum` 的 case 表坐实了真实落点。
    pub held_gold: u32,
    /// 仓库金钱（selector **1004**，落点 `DEPOT_MONEY_OFFSET` = 0xDD）。
    ///
    /// 数据库 `SActorUpdate_Set` 没有仓库钱这一列，先发 0；将来接仓库系统时补。
    pub depot_money: u32,
    /// 累计经验（selector **1005**，落点 `EXPERIENCE_OFFSET` = 0xE1），来自 `lExploitAll`。
    ///
    /// 面板第 25 格画的就是它；客户端学技能时也拿它判「经验够不够」。
    pub experience: u32,
    /// 24 个面板属性槽的值，下标 0 对应 selector 11（数据区 0x79）。
    ///
    /// 面板真正会显示的是其中 14 槽：0~3（物攻 min/max、法攻 min/max）、
    /// 12~13（物防 min/max）、16~23（伤害增减八项）；其余 10 槽客户端读了也不画。
    pub slots: [u32; ATTRIBUTE_SLOT_COUNT],
    /// 五维，顺序固定为 力 / 体 / 智 / 精 / 敏，落点见 `FIVE_ATTR_OFFSETS`。
    ///
    /// 这五个值以前**一个都没下发过**（数据区 0x65..0x79 全是 0），面板前五格永远是 0。
    pub five: [u32; 5],
    /// selector 1060（上下文 +0xED）= **装备栏容器的 dwID**，不是外观模型。
    ///
    /// 证据：ThingClient.dll `CHeroPart_Equip::Create` @0x1001D320 反汇编——
    /// `push 0x424` → `GetCrtPropNum` → 存进 `SContainerCreateContext.dwID` →
    /// `nMaxSize = 0x10`(16) → `ContainerMgr->CreateContainer` → 结果存 `[this+0x14]`。
    /// 客户端随后 `CContainer::Open()` 发 `(5,7)`，body = `[u16 5][u32 这个值]`。
    pub equip_container_id: u32,  // 所以值必须是**唯一且稳定的容器句柄**（发成 100/400 就会看到客户端请求 400）。
    pub bag_container_id: u32,  // selector 1061（上下文 +0xF1）= 背包容器的 dwID（`0x1001E90B` 同构，nMaxSize = 0x24 = 36）。
    /// 数据区 +0xF5 起 80 字节 = 角色级 UI 设置。
    ///
    /// 布局（WndMgr.dll `sub_1007BBC0` 解析）：
    /// `[0..3]` 10 个快捷栏槽位（每槽 2 bit）、`[4..6]` 另一组 11 槽、
    /// `[7..36]` 10×3 字节、`[37..69]` 11×3 字节、
    /// `[70]` 八个显示开关 bit：0 显示玩家名称 / 1 血条 / 2 附加快捷栏 / 3 魔光 /
    /// 4 宠物快捷栏 / 5 战斗提示 / 6 拒绝组队 / 7 拒绝交易；
    /// `[71]` bit0 = 锁定开火；`[72..79]` = 自动复活参数。
    ///
    pub ui_settings: [u8; UI_SETTINGS_LEN],
    /// 神魔道向（selector 1071 @ `+0x59`：0 未入道 / 1 魔道 / 2 神道）。
    pub shenmo_side: u32,
    /// 神魔修验等级（selector 1072 @ `+0x5D`：0..=100）。
    pub shenmo_level: u32,
    /// 当前修验经验（selector 1073 @ `+0x145`）。
    pub shenmo_exp: u32,
}

impl HeroPrivateContext {
    pub fn encode(&self, uid_low: u32, uid_high: u32) -> Vec<u8> {  // 组完整包体（含 16 字节头）。总长固定 333 字节。
        self.encode_with_main(uid_low, uid_high, THING_MAIN_PRIVATE_CONTEXT)
    }

    /// 同 `encode`，但可以指定 `m_wKeyMain`。
    ///
    /// 为什么要这个：实测（客户端 `Log/trace.txt` 2026-11-21 01:10:43 起，每按一次
    /// ctrl+z 就打一条）主角的 `CHero::OnSetPrivateContext` 期望 **329 字节**数据区 ——
    /// `ThingClient!sub_10012F60` 的 `if (a2 != 0 && n329 == 329)`，失败串是
    /// `CHero::OnSetPrivateContext Failed! [nLen != sizeof(SACTOR_PROPERTY_PRIVATE)]`。
    ///
    /// 而这个处理器挂在**公共上下文**（main=2）的接收路径上：发 73 字节的
    /// `SACTOR_PROP_PUBLIC_Client` 会直接失败，只有整块 329 字节私有上下文能进去。
    pub fn encode_with_main(&self, uid_low: u32, uid_high: u32, main: u16) -> Vec<u8> {
        let mut body = vec![0u8; PRIVATE_CONTEXT_HEADER_LEN + PRIVATE_CONTEXT_LEN];

        write_u16(&mut body, 0, CMD_ROOT_THING);
        write_u16(&mut body, 2, main);
        write_u32(&mut body, 4, uid_low);
        write_u32(&mut body, 8, uid_high);
        write_u16(&mut body, 12, THING_CLASS_HERO);
        // +14 保留位，伪服写 0。

        let base = PRIVATE_CONTEXT_HEADER_LEN;
        let name_length = self.name.len().min(16);
        body[base..base + name_length].copy_from_slice(&self.name[..name_length]);

        write_u16(&mut body, base + 0x11, self.x);
        write_u16(&mut body, base + 0x13, self.y);
        write_u32(&mut body, base + 0x15, self.sex);
        // 客户端显示时 +1；0 级不下溢。
        write_u32(&mut body, base + 0x19, self.level.saturating_sub(1));
        write_u32(&mut body, base + 0x1D, self.profession);
        write_u32(&mut body, base + 0x21, self.hp);
        write_u32(&mut body, base + 0x25, self.hp_max);
        write_u32(&mut body, base + 0x29, self.mp);
        write_u32(&mut body, base + 0x2D, self.mp_max);
        write_u32(&mut body, base + 0x31, self.movement_mode);
        write_u32(&mut body, base + 0x35, self.movement_speed_level);
        write_u32(&mut body, base + 0x39, self.user_id);
        write_u32(&mut body, base + 0x3D, self.actor_id);
        write_u32(&mut body, base + 0x45, self.face);
        write_u32(&mut body, base + 0x49, self.hair_style);
        // 名字颜色：不填就是黑字（COLORREF 0）。见 NAME_COLOR_OFFSET 的证据链。
        write_u32(&mut body, base + NAME_COLOR_OFFSET, NAME_COLOR_WHITE);
        write_u32(&mut body, base + SHENMO_SIDE_OFFSET, self.shenmo_side);
        write_u32(&mut body, base + SHENMO_LEVEL_OFFSET, self.shenmo_level);
        write_u32(&mut body, base + CAMP_OFFSET, HERO_CAMP_HUAXIA);
        // 五维（力 / 体 / 智 / 精 / 敏）。顺序见 FIVE_ATTR_OFFSETS —— 敏捷的落点是 0x6D，
        // 这里以前写的是身上现金，面板第 5 格就把金币数当敏捷画了出来。
        for (index, offset) in FIVE_ATTR_OFFSETS.iter().enumerate() {
            write_u32(&mut body, base + offset, self.five[index]);
        }

        // 属性区：先整片铺基线，再逐槽覆盖。
        //
        // 铺基线保留历史行为 —— 客户端有些内部计算会读这些槽，读到 0 不一定是安全值；
        // 面板实际绘画的 14 槽由调用方填真值，剩下 10 槽维持基线。
        for index in 0..ATTRIBUTE_SLOT_COUNT {
            write_u32(
                &mut body,
                base + ATTRIBUTE_SLOT_START + index * 4,
                HERO_BASE_STAT,
            );
        }
        for (index, value) in self.slots.iter().enumerate() {
            write_u32(&mut body, base + ATTRIBUTE_SLOT_START + index * 4, *value);
        }

        // 金钱 / 仓库钱 / 经验（selector 1003 / 1004 / 1005）。
        //
        // 这三格以前一直空着 —— 客户端从头到尾没见过自己的钱和经验，面板第 25 格
        // （经验）永远是 0，任何「钱够不够 / 经验够不够」的判断都过不去。
        write_u32(&mut body, base + MONEY_OFFSET, self.held_gold);
        write_u32(&mut body, base + DEPOT_MONEY_OFFSET, self.depot_money);
        write_u32(&mut body, base + EXPERIENCE_OFFSET, self.experience);
        // 1007 / 1008（0xE5 / 0xE9）语义未知，保持 0。
        // 以前这两格写的是容器 dwID —— 那段偏移抄自伪服的**另一版客户端**，是错的；
        // 真正的容器 selector 1060 / 1061 在下面 0xED / 0xF1。
        write_u32(&mut body, base + UNKNOWN_1007_OFFSET, 0);
        write_u32(&mut body, base + UNKNOWN_1008_OFFSET, 0);
        write_u32(&mut body, base + 0xED, self.equip_container_id);
        write_u32(&mut body, base + 0xF1, self.bag_container_id);
        // +0xF5 起 80 字节 UI 设置。全 0 时客户端 `sub_1007BBC0` 第一句就 return 0，
        // 表现为「设置重登就丢」，所以必须把玩家上次上报的原样填回去。
        body[base + UI_SETTINGS_OFFSET..base + UI_SETTINGS_OFFSET + UI_SETTINGS_LEN]
            .copy_from_slice(&self.ui_settings);
        write_u32(&mut body, base + SHENMO_EXP_OFFSET, self.shenmo_exp);
        body
    }
}

fn write_u16(out: &mut [u8], offset: usize, value: u16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn write_u32(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> HeroPrivateContext {
        HeroPrivateContext {
            name: vec![0xBD, 0xA3, 0xBF, 0xCD], // GBK "剑客"
            x: 150,
            y: 285,
            sex: 1,
            level: 21,
            profession: 2,
            hp: 100,
            hp_max: 100,
            mp: 50,
            mp_max: 50,
            movement_mode: 0,
            movement_speed_level: 1,
            user_id: 7,
            actor_id: 9,
            face: 29,
            hair_style: 1,
            held_gold: 321,
            depot_money: 654,
            experience: 987654,
            slots: [
                11, 22, 33, 44, 55, 66, 77, 88, 99, 111, 122, 133, 144, 155, 166, 177, 188, 199, 211,
                222, 233, 244, 255, 266,
            ],
            five: [101, 202, 303, 404, 505],
            equip_container_id: EQUIPMENT_CONTAINER_ID,
            bag_container_id: INVENTORY_CONTAINER_ID,
            ui_settings: [0u8; UI_SETTINGS_LEN],
            shenmo_side: 0,
            shenmo_level: 0,
            shenmo_exp: 0,
        }
    }

    fn read_u16(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }

    fn read_u32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn hero_context_is_329_bytes_with_known_header() {
        let body = sample().encode(0x0008_0001, 0x0001_75F4);
        // 客户端 ThingClient.dll sub_10012F60 硬校验数据区 nLen == 329，
        // 加上 16 字节头，整包 345。
        assert_eq!(body.len(), 345);
        assert_eq!(read_u16(&body, 0), 5);
        assert_eq!(read_u16(&body, 2), 1);
        assert_eq!(read_u32(&body, 4), 0x0008_0001);
        assert_eq!(read_u32(&body, 8), 0x0001_75F4);
        assert_eq!(read_u16(&body, 12), 1);
    }

    #[test]
    fn context_fields_land_on_pseudo_server_offsets() {
        let body = sample().encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        assert_eq!(&body[base..base + 4], &[0xBD, 0xA3, 0xBF, 0xCD]);
        assert_eq!(read_u16(&body, base + 0x11), 150);
        assert_eq!(read_u16(&body, base + 0x13), 285);
        assert_eq!(read_u32(&body, base + 0x15), 1);
        // 等级 21 存 20
        assert_eq!(read_u32(&body, base + 0x19), 20);
        assert_eq!(read_u32(&body, base + 0x1D), 2);
        assert_eq!(read_u32(&body, base + 0x21), 100);
        assert_eq!(read_u32(&body, base + 0x25), 100);
        assert_eq!(read_u32(&body, base + 0x29), 50);
        assert_eq!(read_u32(&body, base + 0x2D), 50);
        assert_eq!(read_u32(&body, base + 0x39), 7);
        assert_eq!(read_u32(&body, base + 0x3D), 9);
        assert_eq!(read_u32(&body, base + 0x45), 29);
        assert_eq!(read_u32(&body, base + 0x49), 1);
        // 名字颜色不能是 0（0 = 黑字，玩家名会渲染成黑色）。
        assert_eq!(read_u32(&body, base + NAME_COLOR_OFFSET), NAME_COLOR_WHITE);
        // 阵营必须是 1（华夏阵营），留 0 会落成怪物阵营导致所有怪变黄圈无法攻击。
        assert_eq!(read_u32(&body, base + CAMP_OFFSET), HERO_CAMP_HUAXIA);
        // 1007 / 1008 语义未知，不许占位（历史上这里错填过容器 dwID）。
        assert_eq!(read_u32(&body, base + UNKNOWN_1007_OFFSET), 0);
        assert_eq!(read_u32(&body, base + UNKNOWN_1008_OFFSET), 0);
        // selector 1060 / 1061 = 装备栏 / 背包容器的 dwID（客户端 CHeroPart_Equip::Create
        // 拿它建 CContainer，再在 Open() 里把同一个值发回服务端当容器句柄）。
        assert_eq!(read_u32(&body, base + 0xED), EQUIPMENT_CONTAINER_ID);
        assert_eq!(read_u32(&body, base + 0xF1), INVENTORY_CONTAINER_ID);
    }

    #[test]
    fn five_attr_land_on_client_offsets() {
        let body = sample().encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        // 五维落点由 WndMgr!sub_1002AE20 的 selector 顺序（1010/1012/1016/1018/1014）
        // 与 SetPropNum 的 case 偏移共同决定：力 0x65 / 体 0x69 / 智 0x71 / 精 0x75 / 敏 0x6D。
        assert_eq!(read_u32(&body, base + 0x65), 101);
        assert_eq!(read_u32(&body, base + 0x69), 202);
        assert_eq!(read_u32(&body, base + 0x71), 303);
        assert_eq!(read_u32(&body, base + 0x75), 404);
        // 0x6D 是敏捷，不是携带金钱 —— 面板第 5 格画的就是这个数。
        // 历史上这里写的是 held_gold，效果是把金币当敏捷显示。
        assert_eq!(read_u32(&body, base + 0x6D), 505);
    }

    #[test]
    fn attribute_slots_cover_0x79_to_0xd5() {
        let body = sample().encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        // selector 11 落 0x79，步长 4，24 槽刚好到 0xD5。
        assert_eq!(read_u32(&body, base + ATTRIBUTE_SLOT_START), 11);
        assert_eq!(read_u32(&body, base + 0x7D), 22);
        // 0xA9 = 0x79 + 12×4，正是物防 min 那一槽（selector 23）。
        assert_eq!(read_u32(&body, base + 0xA9), 144);
        assert_eq!(read_u32(&body, base + 0xD5), 266);
        // 属性区右边界 0xD9（0x79 + 24×4）紧接着就是 selector 1003 身上金钱，
        // 所以这里断言的是金钱而不是 0 —— 两区之间没有空隙。
        assert_eq!(read_u32(&body, base + MONEY_OFFSET), 321);
    }

    #[test]
    fn money_and_experience_land_on_client_selectors() {
        let body = sample().encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        // selector 1003 / 1004 / 1005 的落点由 CHero::SetPropNum 的
        // case 0x3EB(=1003，走单独一支) / 0x3EC / 0x3ED 决定，减 16 字节包头即下面三格。
        assert_eq!(read_u32(&body, base + 0xD9), 321); // 身上金钱
        assert_eq!(read_u32(&body, base + 0xDD), 654); // 仓库金钱
        assert_eq!(read_u32(&body, base + 0xE1), 987654); // 经验
        // 1007 / 1008 语义未知，必须是 0 —— 以前这里是容器 dwID，属于伪服的另一版偏移。
        assert_eq!(read_u32(&body, base + 0xE5), 0);
        assert_eq!(read_u32(&body, base + 0xE9), 0);
        // 容器仍然是 1060 / 1061。
        assert_eq!(read_u32(&body, base + 0xED), EQUIPMENT_CONTAINER_ID);
        assert_eq!(read_u32(&body, base + 0xF1), INVENTORY_CONTAINER_ID);
    }

    #[test]
    fn long_name_is_trimmed_to_sixteen_bytes() {
        let mut context = sample();
        context.name = vec![b'A'; 40];
        let body = context.encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        assert_eq!(&body[base..base + 16], &[b'A'; 16]);
        // 第 17 字节必须是 0（名字字段的 NUL 位），不能被写穿
        assert_eq!(body[base + 16], 0);
    }

    #[test]
    fn ui_settings_land_at_0xf5_and_fit_inside_329() {
        let mut context = sample();
        // 造一份能从客户端第一句判据活下来的数据：第 0 字节非 0。
        let mut settings = [0u8; UI_SETTINGS_LEN];
        settings[0] = 0x01;
        settings[70] = 0b0000_1111; // 四个显示开关打开
        settings[71] = 0x01;
        context.ui_settings = settings;

        let body = context.encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        assert_eq!(body.len(), PRIVATE_CONTEXT_HEADER_LEN + PRIVATE_CONTEXT_LEN);
        assert_eq!(
            &body[base + UI_SETTINGS_OFFSET..base + UI_SETTINGS_OFFSET + UI_SETTINGS_LEN],
            &settings
        );
        // 80 字节必须整段落在 329 字节数据区内。
        assert!(UI_SETTINGS_OFFSET + UI_SETTINGS_LEN <= PRIVATE_CONTEXT_LEN);
        // 尾巴 4 字节为 selector 1073（修验经验，默认 0）。
        assert_eq!(UI_SETTINGS_OFFSET + UI_SETTINGS_LEN, SHENMO_EXP_OFFSET);
        assert_eq!(read_u32(&body, base + SHENMO_EXP_OFFSET), 0);
    }

    #[test]
    fn shenmo_fields_and_task_point_match_client_layout() {
        let mut context = sample();
        context.shenmo_side = 2;
        context.shenmo_level = 55;
        context.shenmo_exp = 123_456;
        let body = context.encode(1, 0);
        let base = PRIVATE_CONTEXT_HEADER_LEN;
        assert_eq!(read_u32(&body, base + SHENMO_SIDE_OFFSET), 2);
        assert_eq!(read_u32(&body, base + SHENMO_LEVEL_OFFSET), 55);
        assert_eq!(read_u32(&body, base + SHENMO_EXP_OFFSET), 123_456);

        let pin = encode_task_point(42, MISC_MSG_ADD_TASK_POINT, 100100, 8, 174, 350, 10, b"NPC")
            .expect("task point");
        assert_eq!(pin.len(), 14 + TASK_POINT_LEN);
        assert_eq!(read_u16(&pin, 12), THING_ACTION_EVENT);
        assert_eq!(read_u32(&pin, 14), MISC_MSG_ADD_TASK_POINT);
        assert_eq!(read_u32(&pin, 18), 100100);
        assert_eq!(read_u32(&pin, 22), 8);
        assert_eq!(read_u32(&pin, 26), 174);
        assert_eq!(read_u32(&pin, 30), 350);
        assert_eq!(read_u32(&pin, 34), 10);
        assert_eq!(&pin[38..41], b"NPC");
        assert_eq!(pin[41], 0);
    }

    #[test]
    fn zero_level_does_not_underflow() {
        let mut context = sample();
        context.level = 0;
        let body = context.encode(1, 0);
        assert_eq!(read_u32(&body, PRIVATE_CONTEXT_HEADER_LEN + 0x19), 0);
    }
}
