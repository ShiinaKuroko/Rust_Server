//! 调试 API 的能力实现：`list` / `bag` / `add` / `del`。
//!
//! 协议与监听那一层在 `hx2-gm`（不认识游戏），这里只负责「拿到命令之后
//! 真去改库、真去推包」。新增能力 = 在这里加一个 `match` 分支，
//! 协议层和工具侧都不用跟着改。
//!
//! # 为什么要在服务端进程里跑
//!
//! 发包依赖 `registry` 里那些会话专属的写通道，那是纯内存状态；外部进程
//! 拿不到。所以「改库」外面可以做，「立刻让客户端看见」必须在进程内做。

use std::sync::{Arc, MutexGuard};

use hx2_db::goods as goods_dao;
use hx2_db::Database;
use hx2_gm::{GmHandler, Reply, Request};
use hx2_proto::contracts_db::SGoodsGet_GetSet;

use crate::session::{
    fill_probe_mask, goods_uid_high, load_goods_book, send_clean_show, send_container_contents,
    fill_probe_values, money_message, send_sync_prop, set_fill_probe_mask, set_fill_probe_values,
    AppState, ClientCommand, DebugOverride, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY,
    NOTICE_TYPE_FLOAT,
};

/// 装备栏容量：客户端 `CHeroPart_Equip::Create` 的 `nMaxSize = 0x10`（16 格）。
const EQUIPMENT_SLOTS: u8 = 16;
/// 背包容量：客户端 `CHeroPart_Bag::Create` 的 `nMaxSize = 0x24`（36 格）。
const INVENTORY_SLOTS: u8 = 36;

/// 第一批调试物品每格叠多少个。
///
/// 20 个够把一瓶药喝到「同档被拒 → 升级 → 降级被拒」整条规则走完，
/// 又不至于把 36 格塞成一眼看不出数量变化的一大坨。
/// 调试账本每格发多少个。用户 2026-11-28 要求按堆叠上限发，这批 36 件的
/// `Medicament.cse` 第 9 列（叠放数量）全是 999。
const LEDGER_BATCH_STACK: i16 = 999;
/// 调试命令在服务端日志里的署名，跟真实连接区分开。
const PEER_LABEL: &str = "调试API";

/// 词条验证模板 A（防具）：物理防御 +10% / 力量 +14 / 生命上限 +5% /
/// 法术防御 +10% / 敏捷 +14 / 受到伤害 -1% / 生命上限 +99 x3。
///
/// 防御百分比按档次逐档 +1%（1 档 3% → 8 档 10%），满档就是 2523 / 2723；
/// 攻击与生命百分比仍是 1~3 档 1%、4~6 档 3%、7~8 档 5%（4319）。
/// 两级上限表见 `hx2-actor/src/affix.rs` 的 DEFENSE_PERCENT_CAP / ATTACK_PERCENT_CAP。
///
/// 这九条对应玩家实测的异兽盔（`docs/HX2/数值体系-V1.md` 第 3 节 + 30.10 节截图），
/// 效果 ID 全部从客户端效果表反查。宝石那条实物是 +95，我们这张 2024 版表没有 95，
/// 取最近的 99（效果 ID 4210）。
const DEMO_ARMOUR_EFFECTS: [u16; 9] = [2523, 123, 4319, 2723, 523, 4745, 4210, 4210, 4210];
/// 词条验证模板 B（武器 / 首饰）：物攻 +5% / 最大物攻 +36 / 物攻 +32 /
/// 敏捷 +14 / 力量 +14 / 致命 +1% / 物攻 +24 x3。对应乌木指环实测那九条。
///
/// 物攻百分比取 921（+5%）：玩家 2026-11-25 明确「物理攻击百分比、法术攻击百分比
/// 最大 5%」，效果表里 922/923 是 +6%，超出上限。
const DEMO_OFFENSE_EFFECTS: [u16; 9] = [921, 821, 623, 523, 123, 4901, 619, 619, 619];
/// 模板用的九个效果槽：制造 0~2、升级 3~4、**精炼只认 6**、宝石 7~9。
///
/// 玩家 2026-11-25 定的规则：槽 5 是空槽，精炼 +7 的词条只画在槽 6；
/// 客户端 i=5 画蓝紫、i=6 画橙（暗金），所以放 5 会显示错颜色。
const DEMO_EFFECT_SLOTS: [usize; 9] = [0, 1, 2, 3, 4, 6, 7, 8, 9];

pub struct DebugHandler {
    state: Arc<AppState>,
}

impl DebugHandler {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    fn lock_database(&self) -> Result<MutexGuard<'_, Database>, String> {
        self.state
            .database
            .lock()
            .map_err(|_| "数据库锁被毒化".to_string())
    }

    /// 把「actor_id 或角色名」解析成 actor_id。
    ///
    /// 名字只支持 ASCII：库里 `name` 存的是 GBK 字节，Rust 标准库没有 GBK 编码器，
    /// 拿 UTF-8 输入去比中文名永远不相等。要支持中文名得等 hx2-config 把
    /// GBK 码表带进来（或者干脆在 actors 表里加一列 UTF-8 名）。
    fn resolve_actor(&self, text: &str) -> Result<i32, String> {
        // 先按名字精确匹配，再退回 actor_id。顺序不能反：角色名允许是纯数字
        // （用户就有一个名叫 "5" 的角色），先解析数字会把「名叫 5 的角色」和
        // 「actor_id=5 的角色」搞混 —— 2026-11-23 实际踩过，把一套装备发给了测试号。
        {
            let database = self.lock_database()?;
            let mut statement = database
                .connection()
                .prepare("SELECT actor_id, name FROM actors ORDER BY actor_id")
                .map_err(|error| format!("查角色失败: {error}"))?;
            let rows = statement
                .query_map([], |row| {
                    Ok((row.get::<_, i64>(0)? as i32, row.get::<_, Vec<u8>>(1)?))
                })
                .map_err(|error| format!("查角色失败: {error}"))?;
            for row in rows.flatten() {
                let (actor_id, name) = row;
                if trim_nul(&name).eq_ignore_ascii_case(text.as_bytes()) {
                    return Ok(actor_id);
                }
            }
        }

        if let Ok(actor_id) = text.parse::<i32>() {
            let database = self.lock_database()?;
            return match hx2_db::actor::load(&database, actor_id) {
                Ok(Some(_)) => Ok(actor_id),
                Ok(None) => Err(format!("actor_id={actor_id} 在库里不存在")),
                Err(error) => Err(format!("查角色失败: {error}")),
            };
        }
        Err(format!(
            "找不到叫 {text} 的角色（中文名暂不支持，用 actor_id 或 ASCII 名）"
        ))
    }

    /// 改完库之后把新内容推给在线客户端。
    ///
    /// 调用前必须已经放开数据库锁：`send_container_contents` 内部要再锁一次库。
    fn push_container(&self, actor_id: i32, container_id: u8) {
        // 主角的 ThingId 就是 actor_id（session.rs 进图时 ThingId(actor_id as i64)）。
        let Some(sender) = self.state.registry.sender_of(actor_id as i64) else {
            return;
        };
        let container = container_id as u32;
        if let Err(error) = send_container_contents(
            &self.state,
            PEER_LABEL,
            actor_id,
            container,
            &sender,
        ) {
            println!("[{PEER_LABEL}] 推容器 {container} 失败: {error}");
        }
        // 装备栏变了要重发外观快照，否则人物模型还穿着旧装备。
        if container == CONTAINER_EQUIPMENT {
            if let Err(error) =
                send_clean_show(&self.state, PEER_LABEL, actor_id, actor_id as i64, &sender)
            {
                println!("[{PEER_LABEL}] 推外观失败: {error}");
            }
        }
    }

    /// 改完调试覆盖之后收尾：投递 `RefreshHero`，让世界循环重发 `(5,2)`。
    ///
    /// 为什么不直接自己发包：`send_hero_context` 要 `&mut WorldState`，而那是世界循环
    /// 独占的。GM 命令跑在独立监听线程，只能把「重发」这件事投进去。
    fn refresh_hero(&self, actor_id: i32, what: &str) -> Reply {
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands.send(ClientCommand::RefreshHero { actor_id }).is_err() {
                    return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("{what} -> actor {actor_id}（已投递主角上下文刷新）"))
    }

    /// 改一条调试覆盖，然后刷新。
    ///
    /// 覆盖只影响下发，不写库、不参与战斗判定；`reset` 命令清空，重启也清空。
    fn edit_override<F>(&self, actor_id: i32, what: &str, edit: F) -> Reply
    where
        F: FnOnce(&mut DebugOverride),
    {
        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.edit(actor_id, edit),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }
        self.refresh_hero(actor_id, what)
    }

    /// 解析「角色 + 非负整数」这一对参数，失败直接返回错误 Reply。
    fn actor_and_nonneg(&self, request: &Request, usage: &str) -> Result<(i32, u32), Reply> {
        let (Some(actor_text), Some(value_text)) = (request.arg(0), request.arg(1)) else {
            return Err(Reply::error("bad_args", usage));
        };
        let actor_id = self
            .resolve_actor(actor_text)
            .map_err(|message| Reply::error("no_actor", message))?;
        let value = value_text.parse::<u32>().map_err(|_| {
            Reply::error("bad_args", format!("值必须是非负整数，收到 {value_text}"))
        })?;
        Ok((actor_id, value))
    }

    fn help(&self) -> Reply {
        Reply::Ok(vec![
            "list                            列出所有角色与在线状态".to_string(),
            "bag <角色>                       看某角色的装备栏 + 背包".to_string(),
            "add <角色> <物品ID> [数量] [容器] [格位] [精炼 0..7]  塞物品（格位省略则自动找空位）"
                .to_string(),
            "drop <角色> <模板ID> [数量]          在该角色脚下凭空生成一只掉落盒（联调掉落/拾取）"
                .to_string(),
            "interact <角色> <HTML 或文件路径>     推一段 HTML 到交互窗口(5,9)，联调 NPC 对话"
                .to_string(),
            "del <角色> <容器> <格位>          删掉某格的物品".to_string(),
            "prop <角色> <selector> <值>     下发一条 (0x0F) 属性同步，用于验证通道"
                .to_string(),
            "brush <角色> <属性> <值>        下发 (0x1035) 属性刷新动作，会重算动画帧"
                .to_string(),
            "hurt <角色> <伤害>              真实扣血（验药前先用它把血打下去）".to_string(),
            "notice <角色> <类型> <文本>     推一条系统消息（0 浮动 / 3 下方黄字 / 4 聊天频道；7、12 客户端不认）".to_string(),
            "buffrush <角色> <秒>            把身上所有 BUFF 剩余时间压到 N 秒（验 5 分钟预警）".to_string(),
            "drain <角色> [百分比]           扣掉上限的百分比血和蓝（默认 50%，验回复药）".to_string(),
            "fillbag <角色>                  把第一批 36 件调试物品铺满背包格 0~35".to_string(),
            "potion <角色> [每瓶数量]          塞 25 瓶 BUFF 药（物攻/法攻/物防/法防/生命上限各 5 档）".to_string(),
            "level <角色> <等级 1..120>       改等级并重发主角上下文（血蓝按新面板满值）"
                .to_string(),
            "tp <角色> <x> <y>                瞬间搬到指定地形格（客户端当校正摆位，不切图）"
                .to_string(),
            "speed <角色> <0..8>              覆盖移速等级（属性 40，数据区 +0x35，0 最慢 8 最快）"
                .to_string(),
            "gap <角色> <on|off>             开关屏幕上方公告位的「移动 gap 面板」（跑一段量偏移）"
                .to_string(),
            "wear <角色> <背包格位>          把背包该格的装备穿上（右键装备客户端不发包，用这个）"
                .to_string(),
            "--- 人物调试（只改下发值，不写库，reset 或重启即恢复）---".to_string(),
            "panel <角色>                    打印真实值 / 真实五维 / 当前生效的覆盖".to_string(),
            "attr <角色> <力> <体> <智> <精> <敏>  覆盖五维".to_string(),
            "slot <角色> <槽 0..23> <值>      覆盖单个属性槽（0~3 物攻/法攻，12~13 物防，16~23 火冰电暗防）"
                .to_string(),
            "hp <角色> <当前> [上限]          覆盖生命值".to_string(),
            "hpcap <角色> <上限>             血量上限改大、当前血 10%（测自动补血）".to_string(),
            "mp <角色> <当前> [上限]          覆盖法术值".to_string(),
            "money <角色> <铜板数>            覆盖身上金钱（1 金=10000 铜，1 银=100 铜）".to_string(),
            "exp <角色> <累计经验>            覆盖经验显示（不触发升级）".to_string(),
            "reset <角色>                    清空该角色的全部覆盖".to_string(),
            "affix <角色> <容器> <格位> list|clear|<槽 0..12> <效果ID>  读写装备 13 个效果槽（制造0~2/升级3~4/精炼5~6/宝石7~9/卡片10~12）".to_string(),
            "affixdemo <角色> [格位...]       给已穿戴装备套词条验证模板（防具 A 套 / 武器首饰 B 套，含 +7 与已绑定字样）".to_string(),
            "affixshow <角色>                 打印每件装备的效果槽 + 词条合计 + 面板（不写库）".to_string(),
            "fillprobe [set 2C=7,30=3 | clear | 掩码]  物品私有区 0x2C~0x68 探针（不带参数只打印当前值）".to_string(),
            "itemctx <角色>                   重发装备栏+背包的 (5,1) 物品上下文（验证二次解析效果）".to_string(),
            "depot <角色>                    直接弹个人仓库窗口（(5,5) 0x1047）".to_string(),
            "shop <角色> [npc_uid] [f0] [f1] [A] [B]   弹商人商店窗口（(5,5) 0x1045）；f0/f1 是开窗 1 秒后 OnTimer 的查表键".to_string(),
            "--- 人物调试（写库，真改）---".to_string(),
            "job <角色> <1..4>               改职业：1 战士 2 法师 3 幻师 4 暗巫".to_string(),
            "sex <角色> <0|1>                改性别：0 女 1 男".to_string(),
            "角色可以写 actor_id 或 ASCII 名字；容器 1=装备 2=背包".to_string(),
        ])
    }

    fn list(&self) -> Reply {
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut statement = match database.connection().prepare(
            "SELECT actor_id, name, exploit_level, cur_map_id, cur_map_loc_x, cur_map_loc_y
               FROM actors ORDER BY actor_id",
        ) {
            Ok(statement) => statement,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let rows = match statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)? as i32,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, i64>(2)? as i32,
                row.get::<_, i64>(3)? as i32,
                row.get::<_, i64>(4)? as i32,
                row.get::<_, i64>(5)? as i32,
            ))
        }) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows.flatten() {
            let (actor_id, name, level, map_id, x, y) = row;
            let online = if self.state.registry.sender_of(actor_id as i64).is_some() {
                "在线"
            } else {
                "离线"
            };
            lines.push(format!(
                "{actor_id}\t{}\t等级{level}\t地图{map_id}\t({x},{y})\t{online}",
                display_name(&name)
            ));
        }
        if lines.is_empty() {
            lines.push("（库里还没有角色）".to_string());
        }
        Reply::Ok(lines)
    }

    /// GM：把身上某格里的东西再复制一份塞进背包。
    ///
    /// 用法：`dup <角色> <容器> <格位> [数量]`，容器 1=装备栏、2=背包。
    /// 为什么需要它：`add` 得先知道物品模板 ID，而背包里那件东西的 ID 玩家看不见；
    /// 有了 `dup` 就能在交互窗口里对着列表点一下再要一份。
    fn dup(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(container_text), Some(place_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：dup <角色> <容器1|2> <格位> [数量]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let Ok(container) = container_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("容器不是数字：{container_text}"));
        };
        let Ok(source_place) = place_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("格位不是数字：{place_text}"));
        };
        let (goods_id, source_count) = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            let rows = match goods_dao::load_all(&database, actor_id) {
                Ok(rows) => rows,
                Err(error) => return Reply::error("db", error.to_string()),
            };
            match rows.iter().find(|row| {
                let (container_id, place) = (row.lContainerID, row.lPlace);
                i32::from(container_id) == container && i32::from(place) == source_place
            }) {
                Some(row) => (row.lGoodsID, i32::from(row.lNum)),
                None => {
                    return Reply::error(
                        "no_goods",
                        format!("容器 {container} 格位 {source_place} 里没有东西"),
                    )
                }
            }
        };
        let count = request
            .arg(3)
            .and_then(|text| text.parse::<i32>().ok())
            .unwrap_or_else(|| source_count.max(1))
            .max(1);
        let add_request = Request {
            verb: "add".to_string(),
            args: vec![
                actor_text.to_string(),
                goods_id.to_string(),
                count.to_string(),
                CONTAINER_INVENTORY.to_string(),
            ],
        };
        match self.add(&add_request) {
            Reply::Ok(lines) => Reply::Ok(
                std::iter::once(format!(
                    "复制 物品{goods_id}x{count}（来自容器 {container} 格位 {source_place}）"
                ))
                .chain(lines)
                .collect(),
            ),
            other => other,
        }
    }

    fn bag(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：bag <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows {
            // SGoodsGet_GetSet 是 #[repr(packed)]，直接引用字段会触发 E0793，
            // 先整体拷到局部变量再格式化。
            let (container_id, place, goods_id, num, cur_endure, max_endure) = (
                row.lContainerID,
                row.lPlace,
                row.lGoodsID,
                row.lNum,
                row.lCurEndure,
                row.lCurMaxEndure,
            );
            lines.push(format!(
                "容器{container_id}\t格位{place}\t物品{goods_id}\t数量{num}\t耐久{cur_endure}/{max_endure}"
            ));
        }
        if lines.is_empty() {
            lines.push(format!("actor {actor_id} 身上没有物品"));
        }
        Reply::Ok(lines)
    }

    /// GM：在该角色脚下凭空生成一只掉落盒（不经过背包、不靠客户端右键丢）。
    ///
    /// 用法：`drop <角色> <模板ID> [数量]`。盒子里只装这一件，点开就是 4×6 拾取窗。
    /// 联调用途：验掉落/拾取链路时不用每次先 `add` 一件再右键丢到地上。
    fn drop_goods(&self, request: &Request) -> Reply {
        let usage = "用法：drop <角色> <模板ID> [数量]";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", usage);
        };
        let Some(goods_text) = request.arg(1) else {
            return Reply::error("bad_args", usage);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let goods_id: i32 = match goods_text.parse() {
            Ok(goods_id) => goods_id,
            Err(_) => return Reply::error("bad_args", format!("物品 ID 不是数字：{goods_text}")),
        };
        if self.state.config.goods.get(goods_id).is_none() {
            return Reply::error("bad_goods", format!("模板 {goods_id} 不在物品表里"));
        }
        let number: i32 = request
            .arg(2)
            .and_then(|text| text.parse().ok())
            .unwrap_or(1)
            .max(1);
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmDropGoods {
                        actor_id,
                        goods_id,
                        number,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法生成掉落物");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "已投递掉落物生成：角色 {actor_id} 脚下 物品{goods_id}x{number}"
        ))
    }

    /// GM：把一段 HTML 推到该角色的交互窗口（root 5 / main 9 / 子类型 0）。
    ///
    /// 用法：`interact <角色> <HTML 或文件路径>`。参数指向的文件存在时按**原始字节**
    /// 读进来，否则直接把参数当正文。
    ///
    /// 为什么留文件这条路：① 客户端按 GBK 解析正文，Rust 标准库没有 GBK 编码器，
    /// 中文只能用外部工具先编好；② GM 行解析把双引号当引号开关，带属性的 HTML
    /// 根本没法直接塞在命令行里。
    fn interact(&self, request: &Request) -> Reply {
        let usage = "用法：interact <角色> [HTML 或文件路径]（省略正文 = 发 GM 面板）";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", usage);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        // 不带正文时发内置的 GM 面板：这是「屏幕右侧入口」还没做出来之前的
        // 联调入口，一条 `interact GM3` 就能把可点的面板推上去。
        let html = match request.arg(1) {
            None => crate::session::build_gm_panel_html(""),
            Some(body_text) => {
                let path = std::path::Path::new(body_text);
                if path.is_file() {
                    match std::fs::read(path) {
                        Ok(bytes) => bytes,
                        Err(error) => {
                            return Reply::error("io", format!("读不了 {body_text}：{error}"));
                        }
                    }
                } else {
                    body_text.as_bytes().to_vec()
                }
            }
        };
        if html.is_empty() {
            return Reply::error("bad_args", "交互正文是空的");
        }
        let length = html.len();
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmInteract { actor_id, html })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法推交互窗口");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "已投递交互窗口：角色 {actor_id} 正文 {length} 字节"
        ))
    }

    /// potion <角色> [每瓶数量]：一次把 25 瓶 BUFF 药塞进背包。
    ///
    /// 状态组 804~808 五条线各 5 档：物攻（龙象丸）、法攻（归元露）、物防（护龙丸）、
    /// 法防（御魔露）、生命上限（紫府丹）。物品模板与作用链全在 Medicament.cse /
    /// medicament_react.res 里，服务端不需要新表；效果链见 session/item_effect.rs 文件头。
    fn potion(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：potion <角色> [每瓶数量，默认 5]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let count: i32 = request
            .arg(1)
            .and_then(|text| text.parse().ok())
            .unwrap_or(5)
            .max(1)
            .min(i16::MAX as i32);

        // 五条线 x 五档，顺序与状态组 804..808 一一对应。
        const POTIONS: [i32; 25] = [
            2020, 2021, 2022, 2023, 2024, // 804 物攻增加
            2025, 2026, 2027, 2028, 2029, // 805 法术攻击增加
            2030, 2031, 2032, 2033, 2034, // 806 物理防御增加
            2035, 2036, 2037, 2038, 2039, // 807 法术防御增加
            2040, 2041, 2042, 2043, 2044, // 808 生命上限增加
        ];

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let container = CONTAINER_INVENTORY as u8;
        let used = match goods_dao::used_places(&database, actor_id, container) {
            Ok(used) => used,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let free: Vec<u8> = (0..INVENTORY_SLOTS)
            .filter(|place| !used.contains(place))
            .take(POTIONS.len())
            .collect();
        if free.len() < POTIONS.len() {
            return Reply::error(
                "no_slot",
                format!(
                    "背包只剩 {} 个空格，要发 {} 瓶药",
                    free.len(),
                    POTIONS.len()
                ),
            );
        }
        for (goods_id, place) in POTIONS.iter().zip(free) {
            let mut row = SGoodsGet_GetSet::default();
            row.lContainerID = container;
            row.lPlace = place;
            row.lGoodsID = *goods_id;
            row.lNum = count as i16;
            if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
                return Reply::error("db", format!("写库失败: {error}"));
            }
        }
        drop(database);
        self.push_container(actor_id, container);
        Reply::ok_line(format!(
            "已把 {} 瓶 BUFF 药（各 {count} 个）塞进容器 {container}",
            POTIONS.len()
        ))
    }

    fn add(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error(
                "bad_args",
                "用法：add <角色> <物品ID> [数量] [容器] [格位] [精炼 0..7]",
            );
        };
        let Some(goods_text) = request.arg(1) else {
            return Reply::error(
                "bad_args",
                "用法：add <角色> <物品ID> [数量] [容器] [格位] [精炼 0..7]",
            );
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let goods_id: i32 = match goods_text.parse() {
            Ok(goods_id) => goods_id,
            Err(_) => return Reply::error("bad_args", format!("物品 ID 不是数字：{goods_text}")),
        };
        let count: i32 = request
            .arg(2)
            .and_then(|text| text.parse().ok())
            .unwrap_or(1)
            .max(1);
        let container: u8 = request
            .arg(3)
            .and_then(|text| text.parse().ok())
            .unwrap_or(CONTAINER_INVENTORY as u8);
        let capacity = match container {
            1 => EQUIPMENT_SLOTS,
            2 => INVENTORY_SLOTS,
            other => {
                return Reply::error(
                    "bad_container",
                    format!("容器只能是 1（装备）或 2（背包），收到 {other}"),
                )
            }
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };

        let requested_place = match request.arg(4) {
            Some(text) => match text.parse::<u8>() {
                Ok(place) => Some(place),
                Err(_) => {
                    return Reply::error("bad_args", format!("格位不是数字：{text}"))
                }
            },
            None => None,
        };
        let place = match requested_place {
            Some(place) if place >= capacity => {
                return Reply::error(
                    "bad_args",
                    format!("格位 {place} 超出容器 {container} 的范围（0..{capacity}）"),
                )
            }
            Some(place) => place,
            None => {
                let used = match goods_dao::used_places(&database, actor_id, container) {
                    Ok(used) => used,
                    Err(error) => return Reply::error("db", error.to_string()),
                };
                match (0..capacity).find(|place| !used.contains(place)) {
                    Some(place) => place,
                    None => {
                        return Reply::error(
                            "no_slot",
                            format!("容器 {container} 满了（{capacity} 格都占着）"),
                        )
                    }
                }
            }
        };

        // 第 6 个参数：精炼等级 0..=7（可省，默认 0）。
        // 为什么需要它：外观包（0x1067）第 5 字节给的就是精炼等级，客户端拿它去查装备表
        // 「精炼1~7 颜色」列刷模型调色。要把同一件装备发成 +0 / +4 / +7 三份做对比，
        // 就得让 add 能指定这个值，否则发出来全是 +0。
        let upgrade: u8 = match request.arg(5) {
            Some(text) => match text.parse::<u8>() {
                Ok(level) if level <= 7 => level,
                _ => {
                    return Reply::error("bad_args", format!("精炼等级必须 0..7，收到 {text}"))
                }
            },
            None => 0,
        };

        let mut row = SGoodsGet_GetSet::default();
        row.lContainerID = container;
        row.lPlace = place;
        row.lGoodsID = goods_id;
        row.lNum = count.min(i16::MAX as i32) as i16;
        // 装备必须带耐久。服务端算面板时「耐久 0 的件跳过」
        // （`gear_panel_bonus`，依据原厂 `CEquipment::OnEquip` 在 `nWareCur <= 0` 时直接 return），
        // 所以不发耐久等于发了一件没有属性的空壳。
        if let Some(prop) = self
            .state
            .config
            .goods
            .get(goods_id)
            .filter(|prop| prop.class == 1)
        {
            // 耐久取装备模板的「最大耐久上限」列：表里存的是已经 ×256 的值
            // （45 点写 11520）。客户端详情页第 11 段（`WndMgr!0x1002D120`）按
            // `值 / 256` 显示，硬编码 1000 会画成「耐久 3 / 3」。
            // 模板缺列时兜底 2560（=10 点），宁可显示保守值也不显示 3。
            let endurance = prop
                .equip
                .as_ref()
                .map_or(0, |equip| equip.durability_max);
            let endurance = if endurance > 0 { endurance } else { 2560 };
            // 存档字段是 i16：表里最大的 12800（=50 点）放得下，超了才截。
            let endurance = i16::try_from(endurance).unwrap_or(i16::MAX);
            row.lCurEndure = endurance;
            row.lCurMaxEndure = endurance;
            // lSmeltLevel 高 6 位 = 升级次数、低 2 位 = 凹槽数（goods.rs 的 update_count/slot_count）。
            // 凹槽固定给 3，跟 affixdemo 造的 +7 件保持一致。
            row.lSmeltLevel = (upgrade << 2) | 3;
            // +7 必须自带那一条精炼词条（玩家 2026-11-25：「+7 那个没有自己生成一个精炼词条」）。
            // 位置是槽 6（客户端画成暗金）：武器与首饰给「致命一击 +1%」（4901），
            // 防具与盾牌给「受到伤害 -1%」（4745）。
            if upgrade == 7 {
                use hx2_proto::goods::{
                    equip_kind_purpose, EQUIP_PURPOSE_ADORN, EQUIP_PURPOSE_WEAPON,
                    EFFECT_SLOT_REFINE_DISPLAY,
                };
                // 复用上面已取到的模板，别再查一次表。
                let offensive = prop.equip.as_ref().is_some_and(|equip| {
                    matches!(
                        equip_kind_purpose(equip.kind),
                        Some(EQUIP_PURPOSE_WEAPON) | Some(EQUIP_PURPOSE_ADORN)
                    )
                });
                let effect: u16 = if offensive { 4901 } else { 4745 };
                let bytes = effect.to_le_bytes();
                row.EffectBuf[EFFECT_SLOT_REFINE_DISPLAY * 2] = bytes[0];
                row.EffectBuf[EFFECT_SLOT_REFINE_DISPLAY * 2 + 1] = bytes[1];
            }
        }
        // ponytail: 唯一 ID / 制造者 / 附加属性先留空。客户端显示物品不依赖它们，
        // 等需要「带属性的装备」时再按 SGoodsGet_GetSet 的 ItemName 规则生成。
        if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        self.push_container(actor_id, container);

        let map_id = self
            .lock_database()
            .ok()
            .and_then(|database| hx2_db::actor::load(&database, actor_id).ok().flatten())
            .map(|record| record.lCurMapID as i32)
            .unwrap_or(0);
        // uid 由服务端进程级分配（GoodsUidAllocator），不能按格位算；从账本取该格的实际 uid。
        let uid_low = {
            let book = load_goods_book(&self.state, actor_id);
            book.container(container as u32)
                .and_then(|slot| slot.get(place as i32))
                .map(|goods| goods.uid.max(1) as u32)
                .unwrap_or(0)
        };
        let uid_high = goods_uid_high(map_id);
        // packed 结构体的字段同样不能直接引用。
        let stack = row.lNum;
        Reply::ok_line(format!(
            "container={container} place={place} goods={goods_id} count={stack} uid={uid_high:08X}{uid_low:08X}"
        ))
    }

    /// 改等级并让世界循环重发主角上下文。
    ///
    /// 为什么不能只发一条属性同步：客户端面板的血蓝上限、四攻防全部来自
    /// 329 字节私有上下文里的 24 个属性槽（`scene_enter.rs` 按 `hx2_actor::build_panel` 算），
    /// 单发 selector 4 只改等级数字，血蓝上限还是旧的。所以这里改库，
    /// 再把「重发 `(5,2)`」投给世界循环 —— 只有它独占 `&mut WorldState`。
    fn level(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(level_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：level <角色> <等级 1..120>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let level: u32 = match level_text.parse() {
            Ok(level) if (1..=120).contains(&level) => level,
            _ => {
                return Reply::error("bad_args", format!("等级必须是 1..120，收到 {level_text}"))
            }
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        record.lExploitLevel = level as u8;
        // 当前血蓝归零 = 让 `send_hero_context(reset_runtime = true)` 按新面板满血满蓝重建
        // （`scene_enter.rs`：`saved_hp == 0` 时直接取 `hp_max`，并顺手写回库）。
        record.lCurHP = 0;
        record.lCurPW = 0;
        if let Err(error) = hx2_db::actor::save(&mut database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        let sent = match self.state.commands.lock() {
            Ok(commands) => commands.send(ClientCommand::RefreshHero { actor_id }),
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
        }
        Reply::ok_line(format!("level={level} -> actor {actor_id}（已投递主角上下文刷新）"))
    }

    /// `tp <角色> <x> <y>`：把角色瞬间搬到指定地形格。
    ///
    /// 只改服务端 tile 并广播**一个点**——客户端解 0x1003 时 1 点走动作 11
    /// （校正摆位，直接把模型摆过去），2 点以上才是走路动画。所以真传送必须发 1 点。
    /// 不切地图：目标图必须和当前图一致。
    fn teleport(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(x_text), Some(y_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：tp <角色> <地形格 x> <地形格 y>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let (Ok(x), Ok(y)) = (x_text.parse::<i16>(), y_text.parse::<i16>()) else {
            return Reply::error(
                "bad_args",
                format!("坐标必须是整数地形格，收到 {x_text},{y_text}"),
            );
        };
        let sent = match self.state.commands.lock() {
            Ok(commands) => commands.send(ClientCommand::Teleport { actor_id, x, y }),
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法传送");
        }
        Reply::ok_line(format!("teleport actor {actor_id} -> ({x},{y})"))
    }

    /// `speed <角色> <0..8>`：覆盖移速等级（客户端属性 40，数据区 +0x35）。
    ///
    /// 为什么只有这一格能调：玩家移动是客户端本地算的，服务端不参与位移节奏，
    /// 唯一能影响它的下发值就是 329 字节私有上下文里的这一格。
    /// 客户端侧证据：`CHero::SetPropNum`（ThingClient!0x10013270）case 40 写
    /// `this+69`（= 数据区 +0x35）并 clamp 0..8；`CHero::OnSetPrivateContext`
    /// （sub_10012F60）memcpy 完也 clamp 同一格。
    ///
    /// 只改下发值，不写库；`reset` 或重启恢复成行走模式对应的真实值（走 3 / 跑 6）。
    fn speed(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(level_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：speed <角色> <0..8>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let level: u32 = match level_text.parse() {
            Ok(level) if level <= 8 => level,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("移速等级必须是 0..8，收到 {level_text}"),
                )
            }
        };
        // 走世界循环：改实体状态 + 销毁重建模型 + 重发私有上下文，三件事必须
        // 在同一个地方做（只有世界循环持有 `&mut WorldState`）。
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::SetSpeedLevel {
                        actor_id,
                        level: level as u8,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法改移速");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("speed_level={level} -> actor {actor_id}（已投递，不重建模型）"))
    }

    /// `gap <角色> <on|off>`：开/关屏幕上方固定公告位的「移动 gap 面板」。
    ///
    /// 面板每 200ms 刷一条「跑了多久 / 应走几格 / 服务端插值位置 / 目的地」，
    /// 用来量客户端动画和服务端插值差多少格——服务端看不见客户端画面，
    /// 只能把自己的推算摆到屏幕上让用户对照。
    ///
    /// 走的是 THING 根 (5,5) 的 0x103E 系统消息，通道 4 = SMT_HELP，
    /// 落在 `CPromptWnd`（UI 资源 455，屏幕上方 rect 400,25,250,30）。
    fn gap(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(mode_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：gap <角色> <on|off>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let on = match mode_text.to_ascii_lowercase().as_str() {
            "on" | "1" | "true" => true,
            "off" | "0" | "false" => false,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("第二个参数只认 on / off，收到 {mode_text}"),
                )
            }
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::ToggleGapPanel { actor_id, on })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法开关面板");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "gap panel {} -> actor {actor_id}",
            if on { "on" } else { "off" }
        ))
    }

    /// `wear <角色> <背包格位>`：把背包该格的装备穿到对应装备栏格位。
    ///
    /// 为什么要这个命令：客户端右键**装备**不发 0x1042（`MedicineClient!sub_10002EF0`
    /// 查不到使用效果就直接 return），服务端收不到事件，右键穿戴这条路走不通。
    /// 这里绕开客户端，直接调同一段穿装备逻辑（背包格与装备栏格都会刷新、外观也会重发）。
    fn wear(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(place_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：wear <角色> <背包格位 0..35> [force]");
        };
        // 第三个参数 force：跳过职业/等级限制，只有 GM 调试时才该出现。
        let force = matches!(request.arg(2), Some(text) if text == "force");
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let bag_place: i32 = match place_text.parse() {
            Ok(place) if (0..36).contains(&place) => place,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("背包格位必须是 0..35，收到 {place_text}"),
                )
            }
        };

        let sent = match self.state.commands.lock() {
            Ok(commands) => commands.send(ClientCommand::WearFromBag {
                actor_id,
                bag_place,
                force,
            }),
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法穿装备");
        }
        let note = if force { "（强制，跳过限制）" } else { "" };
        Reply::ok_line(format!(
            "wear 背包格{bag_place} -> actor {actor_id}（已投递穿戴）{note}"
        ))
    }
    /// 直接下发一条 `CMD_ROOT_SYNC_PROP`（root 0x0F）单属性同步。
    ///
    /// 存在的意义是**验证通道**：客户端收到后走 `CActor::SetCrtPropNum`，
    /// 末尾会发内部事件 4149，主界面据此重读属性并刷 UI（按钮图标、血条）。
    /// 只要 `prop <角色> 7 1` 能让血条掉下去，就说明 0x0F 这条路是通的。
    fn prop(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(selector_text), Some(value_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：prop <角色> <selector> <值>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let selector: u8 = match selector_text.parse() {
            Ok(selector) => selector,
            Err(_) => return Reply::error("bad_args", format!("selector 不是数字：{selector_text}")),
        };
        let value: i32 = match value_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("值不是数字：{value_text}")),
        };
        let Some(sender) = self.state.registry.sender_of(actor_id as i64) else {
            return Reply::error("no_actor", format!("actor {actor_id} 不在线，没法推送"));
        };
        if let Err(error) = send_sync_prop(&sender, actor_id, selector, value) {
            return Reply::error("db", format!("下发失败: {error}"));
        }
        Reply::ok_line(format!("prop={selector} value={value} -> actor {actor_id}"))
    }

    /// 下发一条「属性刷新」动作（THING 动作 0x1035，body `[u32 1][u32 prop][u32 value]`）。
    ///
    /// 与 `prop` 的区别：`prop` 走 root 0x0F 的 `SC_SyncProp`，只把值写进实体属性；
    /// 这条走客户端 `CCreatureAction_Creature_OpenBox_CSC`（`ThingClient!0x10017720`），
    /// 写完属性后末尾会 `GetPropNum(40)` 按新等级重算动画帧、重切走跑动画组。
    /// 2026-12-03 实测：0x0F 改属性 40 画面完全不动，所以移速/减速只能走这条。
    fn brush(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(prop_text), Some(value_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：brush <角色> <属性> <值>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let prop_id: u32 = match prop_text.parse() {
            Ok(prop_id) => prop_id,
            Err(_) => return Reply::error("bad_args", format!("属性不是数字：{prop_text}")),
        };
        let value: i32 = match value_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("值不是数字：{value_text}")),
        };
        // 走世界循环：同时改服务端实体 + 发 0x1035 动作包。
        // 如果只在这里直接发包，客户端会重算动画、服务端仍按旧节奏插值，
        // 结果就是「客户端 4 秒到、服务端 15 秒才到」（2026-12-03 实测）。
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::BrushProp {
                        actor_id,
                        prop_id,
                        value: value as u32,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法刷属性");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁中毒"),
        }
        Reply::ok_line(format!("brush prop={prop_id} value={value} -> actor {actor_id}"))
    }

    fn delete(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(container_text), Some(place_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：del <角色> <容器> <格位>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let container: u8 = match container_text.parse() {
            Ok(container) => container,
            Err(_) => return Reply::error("bad_args", format!("容器不是数字：{container_text}")),
        };
        let place: u8 = match place_text.parse() {
            Ok(place) => place,
            Err(_) => return Reply::error("bad_args", format!("格位不是数字：{place_text}")),
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let removed = match goods_dao::delete_slot(&mut database, actor_id, container, place) {
            Ok(removed) => removed,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        drop(database);

        if removed == 0 {
            return Reply::error(
                "no_slot",
                format!("actor {actor_id} 的容器 {container} 格位 {place} 本来就是空的"),
            );
        }
        self.push_container(actor_id, container);
        Reply::ok_line(format!("deleted container={container} place={place}"))
    }

    /// `attr <角色> <力> <体> <智> <精> <敏>`：覆盖五维下发值。
    fn attr(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：attr <角色> <力> <体> <智> <精> <敏>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        const NAMES: [&str; 5] = ["力量", "体质", "智力", "精神", "敏捷"];
        let mut five = [0i32; 5];
        for (index, slot) in five.iter_mut().enumerate() {
            let Some(text) = request.arg(index + 1) else {
                return Reply::error("bad_args", "要五个值：力 体 智 精 敏");
            };
            match text.parse::<i32>() {
                Ok(value) if value >= 0 => *slot = value,
                _ => {
                    return Reply::error(
                        "bad_args",
                        format!("{}必须是非负整数，收到 {text}", NAMES[index]),
                    )
                }
            }
        }
        let what = format!(
            "五维 力{} 体{} 智{} 精{} 敏{}",
            five[0], five[1], five[2], five[3], five[4]
        );
        self.edit_override(actor_id, &what, move |entry| entry.five = Some(five))
    }

    /// `slot <角色> <槽 0..23> <值>`：覆盖单个属性槽的下发值。
    fn slot(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(slot_text), Some(value_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：slot <角色> <槽 0..23> <值>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let slot_limit = hx2_proto::thing::ATTRIBUTE_SLOT_COUNT as u8;
        let slot: u8 = match slot_text.parse::<u8>() {
            Ok(slot) if slot < slot_limit => slot,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("槽号必须是 0..{}，收到 {slot_text}", slot_limit - 1),
                )
            }
        };
        let value: u32 = match value_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("值不是非负整数：{value_text}")),
        };
        self.edit_override(actor_id, &format!("槽{slot}={value}"), move |entry| {
            entry.slots.insert(slot, value);
        })
    }

    /// `affix <角色> <容器> <格位> list`
    /// `affix <角色> <容器> <格位> <槽 0..12> <效果ID>`
    /// `affix <角色> <容器> <格位> clear`
    ///
    /// 13 个效果槽就是装备 `EffectBuf` 的 26 字节：制造 0~2、升级 3~4、精炼隐藏 5~6、
    /// 宝石 7~9、卡片 10~12（常量在 `hx2_proto::goods`）。写库之后推容器 + 重发主角
    /// 上下文，服务端 `gear_affix_sum` 下一帧就把词条算进面板。
    fn affix(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_MAX};

        const USAGE: &str =
            "用法：affix <角色> <容器 1|2> <格位> list | <槽 0..12> <效果ID> | clear";
        let (Some(actor_text), Some(container_text), Some(place_text), Some(verb)) = (
            request.arg(0),
            request.arg(1),
            request.arg(2),
            request.arg(3),
        ) else {
            return Reply::error("bad_args", USAGE);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let container_id: u32 = match container_text.parse::<u32>() {
            Ok(value) if value == CONTAINER_EQUIPMENT || value == CONTAINER_INVENTORY => value,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!(
                        "容器只能是 {CONTAINER_EQUIPMENT}（装备）或 {CONTAINER_INVENTORY}（背包），收到 {container_text}"
                    ),
                )
            }
        };
        let place: u8 = match place_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("格位不是数字：{place_text}")),
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(index) = rows
            .iter()
            .position(|row| u32::from(row.lContainerID) == container_id && row.lPlace == place)
        else {
            return Reply::error(
                "no_goods",
                format!("容器 {container_id} 格 {place} 没有物品"),
            );
        };
        let goods_id = rows[index].lGoodsID;
        let mut buffer = rows[index].EffectBuf;

        if verb == "list" {
            let mut lines = vec![format!("容器 {container_id} 格 {place} 物品 {goods_id}")];
            for slot in 0..EFFECT_SLOT_MAX {
                let effect_id = u16::from_le_bytes([buffer[slot * 2], buffer[slot * 2 + 1]]);
                if effect_id == EFFECT_ID_NONE {
                    continue;
                }
                let detail = if effect_id == EFFECT_ID_UNPUNCHED {
                    "（未打孔）".to_string()
                } else {
                    match self.state.config.effects.get(i32::from(effect_id)) {
                        Some(entry) => format!(
                            "  TypeID {}  {:+}  {}",
                            entry.type_id, entry.params, entry.description
                        ),
                        None => "  （效果表里没有这条）".to_string(),
                    }
                };
                lines.push(format!("  槽 {slot} = 效果 {effect_id}{detail}"));
            }
            if lines.len() == 1 {
                lines.push("  13 个效果槽全空".to_string());
            }
            return Reply::Ok(lines);
        }

        if verb == "clear" {
            buffer = [0u8; 26];
        } else {
            let Some(effect_text) = request.arg(4) else {
                return Reply::error("bad_args", USAGE);
            };
            let slot: usize = match verb.parse() {
                Ok(slot) if slot < EFFECT_SLOT_MAX => slot,
                _ => {
                    return Reply::error(
                        "bad_args",
                        format!("槽号必须是 0..{}，收到 {verb}", EFFECT_SLOT_MAX - 1),
                    )
                }
            };
            let effect_id: u16 = match effect_text.parse() {
                Ok(effect_id) => effect_id,
                Err(_) => {
                    return Reply::error("bad_args", format!("效果 ID 不是非负整数：{effect_text}"))
                }
            };
            let bytes = effect_id.to_le_bytes();
            buffer[slot * 2] = bytes[0];
            buffer[slot * 2 + 1] = bytes[1];
        }

        rows[index].EffectBuf = buffer;
        if let Err(error) = goods_dao::replace_all(&mut database, actor_id, &rows) {
            return Reply::error("db", error.to_string());
        }
        drop(database);
        self.push_container(actor_id, container_id as u8);
        self.refresh_hero(actor_id, "affix")
    }

    /// `affixdemo <角色> [格位 ...]`
    ///
    /// 给**已穿戴**的装备套上词条验证模板：防具走 A 套（防御 + 生命类），
    /// 武器与首饰走 B 套（攻击类）。每件同时写 +7 与「已绑定」字样，让精炼槽
    /// 那两条隐藏词条也参与计算。
    ///
    /// **只改效果槽、精炼等级与鉴定位**，不动位置、不新增物品。
    fn affixdemo(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{
            equip_kind_purpose, EQUIP_PURPOSE_ADORN, EQUIP_PURPOSE_WEAPON, OSS_FLAG_IDENTIFY,
        };

        const USAGE: &str = "用法：affixdemo <角色> [格位 ...]（省略格位 = 装备栏全部）";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", USAGE);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let mut wanted: Vec<u8> = Vec::new();
        for index in 1..8 {
            let Some(text) = request.arg(index) else {
                break;
            };
            match text.parse::<u8>() {
                Ok(place) => wanted.push(place),
                Err(_) => return Reply::error("bad_args", format!("格位不是数字：{text}")),
            }
        }

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows.iter_mut() {
            if u32::from(row.lContainerID) != CONTAINER_EQUIPMENT {
                continue;
            }
            let goods_id = row.lGoodsID;
            if goods_id <= 0 {
                continue;
            }
            if !wanted.is_empty() && !wanted.contains(&row.lPlace) {
                continue;
            }
            let Some(prop) = self.state.config.goods.get(goods_id) else {
                continue;
            };
            let Some(equip) = prop.equip.as_ref() else {
                continue;
            };
            let offensive = matches!(
                equip_kind_purpose(equip.kind),
                Some(EQUIP_PURPOSE_WEAPON) | Some(EQUIP_PURPOSE_ADORN)
            );
            let template = if offensive {
                &DEMO_OFFENSE_EFFECTS
            } else {
                &DEMO_ARMOUR_EFFECTS
            };
            let mut buffer = row.EffectBuf;
            for (index, slot) in DEMO_EFFECT_SLOTS.iter().enumerate() {
                let bytes = template[index].to_le_bytes();
                buffer[slot * 2] = bytes[0];
                buffer[slot * 2 + 1] = bytes[1];
            }
            row.EffectBuf = buffer;
            row.lSmeltLevel = (7 << 2) | 3;
            row.lFlag |= OSS_FLAG_IDENTIFY;
            lines.push(format!(
                "格{} {}（{}）→ {} 套 +7 已绑定",
                row.lPlace,
                prop.name,
                goods_id,
                if offensive { "B 攻击" } else { "A 防御" }
            ));
        }
        if lines.is_empty() {
            return Reply::error("no_goods", "装备栏里没有可套模板的装备");
        }
        if let Err(error) = goods_dao::replace_all(&mut database, actor_id, &rows) {
            return Reply::error("db", error.to_string());
        }
        drop(database);
        self.push_container(actor_id, CONTAINER_EQUIPMENT as u8);
        let count = lines.len();
        lines.push(format!("共 {count} 件已写入，下面重发主角上下文"));
        match self.refresh_hero(actor_id, "affixdemo") {
            Reply::Ok(mut extra) => {
                lines.append(&mut extra);
                Reply::Ok(lines)
            }
            other => other,
        }
    }

    /// `affixshow <角色>`：列出每件装备的效果槽、词条合计与面板，**不写库**。
    fn affixshow(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_MAX};

        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：affixshow <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let rows = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            match goods_dao::load_all(&database, actor_id) {
                Ok(rows) => rows,
                Err(error) => return Reply::error("db", error.to_string()),
            }
        };

        let mut lines = Vec::new();
        for row in &rows {
            if u32::from(row.lContainerID) != CONTAINER_EQUIPMENT {
                continue;
            }
            let goods_id = row.lGoodsID;
            if goods_id <= 0 {
                continue;
            }
            let name = self
                .state
                .config
                .goods
                .get(goods_id)
                .map(|prop| prop.name.as_str())
                .unwrap_or("?");
            let plus = row.lSmeltLevel >> 2;
            let bound_display = row.lFlag & hx2_proto::goods::OSS_FLAG_IDENTIFY != 0;
            lines.push(format!(
                "格{} {name}（{}）+{plus}{}",
                row.lPlace,
                goods_id,
                if bound_display { "" } else { " 无绑定字样" }
            ));
            let buffer = row.EffectBuf;
            for slot in 0..EFFECT_SLOT_MAX {
                let effect_id = u16::from_le_bytes([buffer[slot * 2], buffer[slot * 2 + 1]]);
                if effect_id == EFFECT_ID_NONE {
                    continue;
                }
                if effect_id == EFFECT_ID_UNPUNCHED {
                    lines.push(format!("    槽 {slot} = 未打孔"));
                    continue;
                }
                match self.state.config.effects.get(i32::from(effect_id)) {
                    Some(entry) => lines.push(format!(
                        "    槽 {slot} = {}  TypeID {}  {:+}  {}",
                        effect_id, entry.type_id, entry.params, entry.description
                    )),
                    None => lines.push(format!("    槽 {slot} = {effect_id}（效果表里没有）")),
                }
            }
        }
        if lines.is_empty() {
            lines.push("装备栏是空的".to_string());
        }
        let sum = crate::session::gear_affix_sum(&self.state, actor_id);
        lines.push(format!("词条合计 {}", sum.describe()));
        match crate::session::describe_panel(&self.state, i64::from(actor_id)) {
            Some(panel) => lines.push(format!("面板 {panel}")),
            None => lines.push("面板：（查不到角色记录）".to_string()),
        }
        Reply::Ok(lines)
    }

    /// `hurt <角色> <伤害>`：真实扣血（走战斗同一套 `take_damage`）。
    ///
    /// 验药必须有「血不满」这个前提。`hp` 命令只改下发值，服务端 `ActorRuntime.hp`
    /// 还是满的，喝药会被 `heal` 的上限钳住，血条纹丝不动，看起来像药没用。
    /// 这条命令把真实血量打下去，之后喝药才能看到血条一格格涨回来。
    fn hurt(&self, request: &Request) -> Reply {
        let (actor_id, amount) = match self.actor_and_nonneg(request, "用法：hurt <角色> <伤害>") {
            Ok(pair) => (pair.0, pair.1 as i32),
            Err(reply) => return reply,
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Damage { actor_id, amount })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法扣血");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "hurt {amount} -> actor {actor_id}（已投递扣血，血条会先掉下去）"
        ))
    }

    /// `hpcap <角色> <上限>`：把血量上限改大、当前血设成上限的 10%。
    ///
    /// 存在意义是测客户端自带的自动补血设置（用户 2026-11-26 要求）：
    /// 血上限拉大、血量压到 10%，挂机看血条能不能自己补回去。
    /// notice <角色> <文本>：往客户端推一条屏幕浮动提示（SMT_FLOAT）。
    ///
    /// 验提示通道专用：不必先制造「血满」「已有更强的 BUFF」这些前置条件。
    /// 文本里的空格要整段保留，所以第 2 个参数之后的全部拼回去。
    /// 往客户端右侧推一条公告（ChatClient 的 CBulletin 图标链）。
    ///
    /// 和 `notice` 不同：`notice` 是屏幕中部的浮动提示（走 (5,5) 0x103E），
    /// 这个是右侧从上往下落、带光圈、点一下弹对话框的那个公告图标。
    /// 通道还没定案，`interact::send_sys_notice` 会同时试 (1,13) 和 (2,13) 两条。
    fn bulletin(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：bulletin <角色> <文本>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        if request.args.len() < 2 {
            return Reply::error("usage", "用法：bulletin <角色> <文本>");
        }
        let text = request.args[1..].join(" ");
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmNotice {
                        actor_id,
                        text: text.clone(),
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法推公告");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("bulletin -> actor {actor_id}：{text}"))
    }


    /// 直接给角色弹个人仓库窗口（`(5,5) 0x1047`）。
    ///
    /// 正常入口是右键点仓库掌柜，但那个要人跑到 NPC 旁边；这条旁路只验窗口格式。
    /// 用法：`depot <角色>`
    fn depot(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：depot <角色>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands.send(ClientCommand::OpenDepot { actor_id }).is_err() {
                    return Reply::error("no_actor", "世界循环已退出，没法开仓库");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("depot -> actor {actor_id}（1 页、0 文钱）"))
    }

    /// 直接给角色弹 NPC 商店窗口（`(5,5) 0x1045`，subcmd 0）。
    ///
    /// 用法：`shop <角色> [npc_uid] [f0] [f1] [arg_a] [arg_b]`
    ///
    /// - 不传 `npc_uid`：世界循环挑「当前地图第一个商人 NPC」。
    /// - `f0` / `f1`：body 前两个 u32。客户端 `CNpcTrade::OnAction` 存进 CNpcTrade+12/+16，
    ///   既是 `sub_1001E150` 的查找/创建键，也是**开窗 1 秒后 OnTimer 的查表键**
    ///   （`sub_1002F700(shop, f0, f1)`：查不到就立刻关窗，查到则按与 NPC 的距离 >= 10 关窗）。
    ///   默认 f0 = NPC uid_low、f1 = 0。
    /// - `arg_a` / `arg_b`：子体里的两个 u32（`sub_1001B280` 读成 `a2[0]`/`a2[1]`）。
    ///   默认 A = NPC uid_low、B = 0。
    fn shop(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("usage", "用法：shop <角色> [npc_uid] [f0] [f1] [A] [B]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(id) => id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let npc_uid = match request.arg(1) {
            Some(text) => match parse_u32_arg(text) {
                Some(uid) => Some(uid),
                None => return Reply::error("bad_args", format!("npc_uid 要数字：{text}")),
            },
            None => None,
        };
        let body_f0 = match request.arg(2) {
            Some(text) => match parse_u32_or_self(text) {
                Some(value) => Some(value),
                None => return Reply::error("bad_args", format!("f0 要数字或 self：{text}")),
            },
            None => None,
        };
        let body_f1 = match request.arg(3) {
            Some(text) => match parse_u32_or_self(text) {
                Some(value) => Some(value),
                None => return Reply::error("bad_args", format!("f1 要数字或 self：{text}")),
            },
            None => None,
        };
        let arg_a = match request.arg(4) {
            Some(text) => match parse_u32_arg(text) {
                Some(value) => Some(value),
                None => return Reply::error("bad_args", format!("arg_a 要数字：{text}")),
            },
            None => None,
        };
        let arg_b = match request.arg(5) {
            Some(text) => match parse_u32_arg(text) {
                Some(value) => Some(value),
                None => return Reply::error("bad_args", format!("arg_b 要数字：{text}")),
            },
            None => None,
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::OpenShop {
                        actor_id,
                        npc_uid,
                        body_f0,
                        body_f1,
                        arg_a,
                        arg_b,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法开商店");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "shop -> actor {actor_id}（npc_uid={}，f0={}，f1={}，A={}，B={}）",
            npc_uid.map_or("当前图第一个商人".to_string(), |uid| format!("{uid}")),
            body_f0.map_or("NPC uid_low".to_string(), |value| value.to_string()),
            body_f1.map_or("0".to_string(), |value| value.to_string()),
            arg_a.map_or("NPC uid_low".to_string(), |value| value.to_string()),
            arg_b.map_or("0".to_string(), |value| value.to_string())
        ))
    }
    fn notice(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：notice <角色> <文本>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        if request.args.len() < 2 {
            return Reply::error("usage", "用法：notice <角色> <文本>");
        }
        // 第二个参数是系统消息类型。.1 客户端 ShowMessage 只认 0/1/2/3/4：
        // 0 = 浮动、3 = 下方黄字、4 = 聊天频道；7 和 12 走 default 直接丢弃。
        // 剩下的全部是文本 —— 文本里带空格也能整段保留。
        let Some(raw_type) = request.arg(1) else {
            return Reply::error("usage", "用法：notice <角色> <类型> <文本>");
        };
        let Ok(message_type) = raw_type.parse::<i32>() else {
            return Reply::error("usage", "第二个参数要是数字类型：0 浮动 / 3 下方黄字 / 4 聊天频道");
        };
        if request.args.len() < 3 {
            return Reply::error("usage", "用法：notice <角色> <类型> <文本>");
        }
        let text = request.args[2..].join(" ");
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Notice {
                        actor_id,
                        text: text.clone(),
                        message_type,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法发提示");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("notice -> actor {actor_id}：{text}"))
    }

    /// 把角色身上所有状态的剩余时间压到 N 秒。
    ///
    /// BUFF 规则里「剩余 5 分钟提醒一次」正常要等 25 分钟才看得到，压到 5 秒就能立刻验证。
    fn buffrush(&self, request: &Request) -> Reply {
        let Some(raw_actor) = request.arg(0) else {
            return Reply::error("usage", "用法：buffrush <角色> <剩余秒数>");
        };
        let Ok(actor_id) = raw_actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        let Some(raw_seconds) = request.arg(1) else {
            return Reply::error("usage", "用法：buffrush <角色> <剩余秒数>");
        };
        let Ok(seconds) = raw_seconds.parse::<u32>() else {
            return Reply::error("usage", "剩余秒数要是非负整数");
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::BuffRush { actor_id, seconds })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法压缩状态");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("buffrush -> actor {actor_id}：状态剩余压到 {seconds} 秒"))
    }

    /// 扣掉「上限 × 百分比」的血和蓝。
    ///
    /// 验回复药必须先让血蓝都不满：hp 命令只改下发值、服务端真血量还是满的，
    /// 喝药会被上限钳住；hurt 只能扣血、扣不了蓝。这条一次把两样都打下去，
    /// 而且按上限算，所以血满时也是稳定掉一半。
    fn drain(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("usage", "用法：drain <角色> [百分比 1..100，默认 50]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let percent: u32 = match request.arg(1) {
            Some(text) => match text.parse::<u32>() {
                Ok(value) if value >= 1 && value <= 100 => value,
                _ => {
                    return Reply::error("bad_args", format!("百分比必须是 1..100，收到 {text}"))
                }
            },
            None => 50,
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Drain { actor_id, percent })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法扣血蓝");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "drain {percent}% -> actor {actor_id}（已投递，血蓝各掉 {percent}% 上限）"
        ))
    }

    /// 把第一批 36 件调试物品直接写进背包（容器 2）格 0~35。
    ///
    /// 为什么不做成 36 次 add：用户要求「直接把物品写进库」并按格位逐个调试，
    /// 一条命令铺满整版才能保证「格 N = 清单第 N 个」这个对应关系不会错位。
    /// 清单来自 Medicament/Warrant/Valuables 三张表按 ID 升序去掉装备后的前 36 个：
    /// 1912 锄头、1913 药铲，其余 2000..=2033 连续 34 件。
    fn fillbag(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("usage", "用法：fillbag <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        // 1912、1913 是 Warrant 表里 id 最小的两件，2000~2033 是 Medicament 的前 34 件。
        let batch: Vec<i32> = std::iter::once(1912)
            .chain(std::iter::once(1913))
            .chain(2000..=2033)
            .collect();
        if batch.len() > INVENTORY_SLOTS as usize {
            return Reply::error(
                "internal",
                format!("清单 {} 件，超过背包 {} 格", batch.len(), INVENTORY_SLOTS),
            );
        }
        let container = CONTAINER_INVENTORY as u8;
        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let used = match goods_dao::used_places(&database, actor_id, container) {
            Ok(used) => used,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        for place in &used {
            if let Err(error) = goods_dao::delete_slot(&mut database, actor_id, container, *place) {
                return Reply::error("db", format!("清空格 {place} 失败: {error}"));
            }
        }
        for (place, goods_id) in batch.iter().enumerate() {
            let mut row = SGoodsGet_GetSet::default();
            row.lContainerID = container;
            row.lPlace = place as u8;
            row.lGoodsID = *goods_id;
            row.lNum = LEDGER_BATCH_STACK;
            if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
                return Reply::error("db", format!("写入格 {place} 失败: {error}"));
            }
        }
        drop(database);
        self.push_container(actor_id, container);
        Reply::ok_line(format!(
            "fillbag -> actor {actor_id}：清掉 {} 格，写入 {} 件（每件 {} 个）",
            used.len(),
            batch.len(),
            LEDGER_BATCH_STACK
        ))
    }

    fn hpcap(&self, request: &Request) -> Reply {
        let (actor_id, hp_max) =
            match self.actor_and_nonneg(request, "用法：hpcap <角色> <血量上限>") {
                Ok(pair) => (pair.0, pair.1 as i32),
                Err(reply) => return reply,
            };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::SetHpCap { actor_id, hp_max })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法改血量上限");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "hpcap {hp_max} -> actor {actor_id}（已投递，当前血 = 上限 10%）"
        ))
    }

    /// `hp <角色> <当前血> [上限]`：覆盖生命值下发值。
    fn hp(&self, request: &Request) -> Reply {
        self.vital_override(request, "hp", "血")
    }

    /// `mp <角色> <当前法术值> [上限]`：覆盖法术值下发值。
    fn mp(&self, request: &Request) -> Reply {
        self.vital_override(request, "mp", "法术值")
    }

    fn vital_override(&self, request: &Request, verb: &str, label: &str) -> Reply {
        let (Some(actor_text), Some(current_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", format!("用法：{verb} <角色> <当前值> [上限]"));
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let current: u32 = match current_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("当前值不是非负整数：{current_text}")),
        };
        let maximum: Option<u32> = match request.arg(2) {
            Some(text) => match text.parse() {
                Ok(value) => Some(value),
                Err(_) => return Reply::error("bad_args", format!("上限不是非负整数：{text}")),
            },
            None => None,
        };
        let what = match maximum {
            Some(maximum) => format!("{label}={current}/{maximum}"),
            None => format!("{label}={current}"),
        };
        let is_hp = verb == "hp";
        self.edit_override(actor_id, &what, move |entry| {
            if is_hp {
                entry.hp = Some(current);
                if let Some(maximum) = maximum {
                    entry.hp_max = Some(maximum);
                }
            } else {
                entry.mp = Some(current);
                if let Some(maximum) = maximum {
                    entry.mp_max = Some(maximum);
                }
            }
        })
    }

    /// `money <角色> <铜板数>`：把身上金钱写进库（1 金 = 10000 铜，1 银 = 100 铜）。
    ///
    /// 以前只改下发值，重登就归零；现在先改库里的 `lHoldMoney` 再刷新主角上下文，
    /// 小退大退都留着。上限按官方 `HoldMoneyLimit`（1~120 级都是 99,999,999 铜）。
    fn money(&self, request: &Request) -> Reply {
        let (actor_id, copper) = match self.actor_and_nonneg(
            request,
            "用法：money <角色> <铜板数>（1 金 = 10000 铜）",
        ) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        let copper = copper.min(99_999_999);

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        record.lHoldMoney = copper as i32;
        if let Err(error) = hx2_db::actor::save(&mut database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        // 清掉旧的调试覆盖：不清的话下发仍旧走覆盖值，库里的新钱在界面上看不见。
        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.edit(actor_id, |entry| entry.gold = None),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }

        let sent = match self.state.commands.lock() {
            Ok(commands) => {
                let refreshed = commands.send(ClientCommand::RefreshHero { actor_id });
                // 顺带推一条「获得金钱」浮动提示：这既是 GM 加钱的反馈，
                // 也是 SMT_FLOAT 通道的第一次真机验证（文案与实际掉落/买卖共用 money_message）。
                let _ = commands.send(ClientCommand::Notice {
                    actor_id,
                    text: money_message("GM", copper, true),
                    message_type: NOTICE_TYPE_FLOAT,
                });
                refreshed
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
        }
        Reply::ok_line(format!(
            "金钱 {copper} 铜 = {}金{}银{}铜 -> actor {actor_id}（已写库并投递主角上下文刷新）",
            copper / 10000,
            copper % 10000 / 100,
            copper % 100
        ))
    }

    /// `exp <角色> <累计经验>`：覆盖经验下发值（只改显示，不触发升级）。
    fn exp(&self, request: &Request) -> Reply {
        let (actor_id, value) = match self.actor_and_nonneg(request, "用法：exp <角色> <累计经验>") {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        self.edit_override(actor_id, &format!("经验={value}"), move |entry| {
            entry.experience = Some(value);
        })
    }

    /// `reset <角色>`：清空该角色的全部调试覆盖，回到真实值。
    fn reset(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：reset <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.clear(actor_id),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }
        self.refresh_hero(actor_id, "已清空调试覆盖")
    }

    /// `panel <角色>`：打印库里的真实值、真实五维、以及当前生效的覆盖。只读。
    fn panel(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：panel <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let record = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            match hx2_db::actor::load(&database, actor_id) {
                Ok(Some(record)) => record,
                Ok(None) => return Reply::error("no_actor", format!("actor {actor_id} 在库里没有")),
                Err(error) => return Reply::error("db", error.to_string()),
            }
        };
        let job = (record.lCampID as u32).max(1);
        let level = (record.lExploitLevel as u32).max(1);
        let five = hx2_actor::five_attr_at(job, level);
        let over = self
            .state
            .debug_overrides
            .lock()
            .ok()
            .and_then(|table| table.get(actor_id));

        let mut lines = vec![
            format!("名字={} 职业={job} 等级={level}", display_name(&record.szName)),
            {
                // packed 结构体的字段不能直接取引用（E0793），先拷到局部变量。
                let exploit_all = record.lExploitAll;
                let hold_money = record.lHoldMoney;
                format!("库里 累计经验={exploit_all} 身上金钱={hold_money}")
            },
            format!("真实五维 力{} 体{} 智{} 精{} 敏{}", five.strength, five.constitution, five.wisdom, five.spirit, five.dexterity),
        ];
        match over {
            None => lines.push("调试覆盖：无（下发用真实值）".to_string()),
            Some(over) => {
                lines.push(format!(
                    "覆盖 level={:?} five={:?} 血={:?}/{:?} 法术值={:?}/{:?} 金钱={:?} 经验={:?}",
                    over.level, over.five, over.hp, over.hp_max, over.mp, over.mp_max, over.gold, over.experience
                ));
                if !over.slots.is_empty() {
                    let mut slots: Vec<String> = over
                        .slots
                        .iter()
                        .map(|(slot, value)| format!("{slot}={value}"))
                        .collect();
                    slots.sort();
                    lines.push(format!("覆盖槽 ({}) {}", over.slots.len(), slots.join(" ")));
                }
            }
        }
        Reply::Ok(lines)
    }

    /// `job <角色> <1..4>`：改职业（写库，`lCampID` 就是职业槽）。
    fn job(&self, request: &Request) -> Reply {
        let (actor_id, value) = match self.actor_and_nonneg(
            request,
            "用法：job <角色> <1 战士 / 2 法师 / 3 幻师 / 4 暗巫>",
        ) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        if !(1..=4).contains(&value) {
            return Reply::error("bad_args", format!("职业必须是 1..4，收到 {value}"));
        }
        self.write_actor_field(actor_id, format!("job={value}"), move |record| {
            record.lCampID = value as u8;
        })
    }

    /// `sex <角色> <0|1>`：改性别（写库，影响外观与脸型）。
    fn sex(&self, request: &Request) -> Reply {
        let (actor_id, value) = match self.actor_and_nonneg(request, "用法：sex <角色> <0 女 / 1 男>") {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        if value > 1 {
            return Reply::error("bad_args", format!("性别只能是 0 或 1，收到 {value}"));
        }
        self.write_actor_field(actor_id, format!("sex={value}"), move |record| {
            record.lSex = value as u8;
        })
    }

    /// 改一个 `SActorUpdate_Set` 字段、写库、刷新主角上下文。
    fn write_actor_field<F>(&self, actor_id: i32, what: String, edit: F) -> Reply
    where
        F: FnOnce(&mut hx2_proto::contracts_db::SActorUpdate_Set),
    {
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        edit(&mut record);
        if let Err(error) = hx2_db::actor::save(&database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);
        self.refresh_hero(actor_id, &what)
    }

    /// 重发装备栏与背包里每件物品的 `(5,1)` 私有上下文 + 容器记录。
    ///
    /// 用途：验证「客户端第二次收到同一件物品的上下文会走另一条解析效果的路」。
    /// 第一次收到时它只 memcpy 108 字节、不建效果对象，所以装备详情页的词条行一直空着。
    fn itemctx(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法 itemctx <角色id>");
        };
        let Ok(actor_id) = actor_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("角色 id 要整数：{actor_text}"));
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands.send(ClientCommand::RefreshItems { actor_id }).is_err() {
                    return Reply::error("no_actor", "世界循环已退出，没法重发物品上下文");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("已投递物品上下文重发（actor {actor_id}，装备栏 + 背包）"))
    }

    /// 联调探针：控制物品私有上下文 0x2C~0x6B 那 16 格填什么。
    ///
    /// 三种用法：
    ///   fillprobe                         只打印当前覆盖表与掩码
    ///   fillprobe set 2C=7,30=3           按「body 偏移 = 值」写真实语义值（十六进制偏移与值）
    ///   fillprobe clear                   清空覆盖表与掩码
    ///   fillprobe 1                       旧接口：十六进制位掩码，第 n 位填 0x1000+0x2C+4n 标记值
    ///
    /// 改完必须让客户端重建物品对象才会生效：小退重进。
    fn fillprobe(&self, request: &Request) -> Reply {
        let current_lines = || {
            let values = fill_probe_values();
            let mut lines = vec![format!("探针掩码 = {:#06X}", fill_probe_mask())];
            if values.is_empty() {
                lines.push("探针覆盖表 = 空".to_string());
            } else {
                let rendered: Vec<String> = values
                    .iter()
                    .map(|(offset, value)| format!("0x{offset:02X}={value}"))
                    .collect();
                lines.push(format!("探针覆盖表 = {}", rendered.join(" ")));
            }
            lines
        };
        let Some(raw) = request.args.first() else {
            return Reply::Ok(current_lines());
        };
        let raw = raw.trim();
        if raw == "clear" {
            let old_values = set_fill_probe_values(Vec::new());
            let old_mask = set_fill_probe_mask(0);
            return Reply::Ok(vec![
                format!("已清空：覆盖表 {} 项、掩码 {:#06X}", old_values.len(), old_mask),
                "小退重进后生效".to_string(),
            ]);
        }
        if raw == "set" {
            let Some(spec) = request.args.get(1) else {
                return Reply::error("bad_arg", "用法 fillprobe set 2C=7,30=3（十六进制偏移=十进制或 0x 值）");
            };
            let mut values: Vec<(usize, u32)> = Vec::new();
            for pair in spec.split(',') {
                let Some((offset_text, value_text)) = pair.split_once('=') else {
                    return Reply::error("bad_arg", format!("缺等号：{pair}"));
                };
                let Ok(offset) = usize::from_str_radix(offset_text.trim().trim_start_matches("0x"), 16) else {
                    return Reply::error("bad_arg", format!("偏移要十六进制：{offset_text}"));
                };
                let value_trimmed = value_text.trim();
                let parsed = if let Some(hex) = value_trimmed.strip_prefix("0x") {
                    u32::from_str_radix(hex, 16)
                } else {
                    value_trimmed.parse::<u32>()
                };
                let Ok(value) = parsed else {
                    return Reply::error("bad_arg", format!("值要十进制或 0x：{value_text}"));
                };
                values.push((offset, value));
            }
            let old_values = set_fill_probe_values(values);
            let mut lines = vec![format!("覆盖表 {} 项 -> 新表：", old_values.len())];
            lines.extend(current_lines());
            lines.push("小退重进后生效".to_string());
            return Reply::Ok(lines);
        }
        let text = raw.trim_start_matches("0x").trim_start_matches("0X");
        let Ok(mask) = u32::from_str_radix(text, 16) else {
            return Reply::error("bad_arg", format!("掩码要十六进制，收到 {raw}"));
        };
        let previous = set_fill_probe_mask(mask);
        Reply::Ok(vec![
            format!("探针掩码 {previous:#06X} -> {mask:#06X}"),
            "已发出的物品上下文不会变，小退重进后才生效".to_string(),
        ])
    }
}

impl GmHandler for DebugHandler {
    fn handle(&self, request: Request) -> Reply {
        match request.verb.as_str() {
            "help" => self.help(),
            "list" => self.list(),
            "bag" => self.bag(&request),
            "add" => self.add(&request),
            "drop" => self.drop_goods(&request),
            "interact" => self.interact(&request),
            "del" => self.delete(&request),
            "prop" => self.prop(&request),
            "brush" => self.brush(&request),
            "level" => self.level(&request),
            "tp" => self.teleport(&request),
            "speed" => self.speed(&request),
            "gap" => self.gap(&request),
            "wear" => self.wear(&request),
            "panel" => self.panel(&request),
            "attr" => self.attr(&request),
            "slot" => self.slot(&request),
            "hp" => self.hp(&request),
            "hurt" => self.hurt(&request),
            "notice" => self.notice(&request),
            "buffrush" => self.buffrush(&request),
            "drain" => self.drain(&request),
            "fillbag" => self.fillbag(&request),
            "bulletin" => self.bulletin(&request),
            "depot" => self.depot(&request),
            "shop" => self.shop(&request),
            "dup" => self.dup(&request),
            "potion" => self.potion(&request),
        "hpcap" => self.hpcap(&request),
            "mp" => self.mp(&request),
            "money" => self.money(&request),
            "exp" => self.exp(&request),
            "reset" => self.reset(&request),
            "job" => self.job(&request),
            "sex" => self.sex(&request),
            "affix" => self.affix(&request),
            "affixdemo" => self.affixdemo(&request),
            "affixshow" => self.affixshow(&request),
            "itemctx" => self.itemctx(&request),
            "fillprobe" => self.fillprobe(&request),
            other => Reply::error(
                "unknown_verb",
                format!("不认识的命令 {other}，输入 help 看清单"),
            ),
        }
    }
}

/// 截到第一个 NUL（契约里的定长 char[] 是补零的）。
fn trim_nul(raw: &[u8]) -> &[u8] {
    let end = raw.iter().position(|&byte| byte == 0).unwrap_or(raw.len());
    &raw[..end]
}

/// 把库里的 GBK 名字转成能打印的文本。
///
/// GBK 不是 UTF-8，中文会变成替换字符——调试命令够用，别指望它显示对。
fn display_name(raw: &[u8]) -> String {
    String::from_utf8_lossy(trim_nul(raw)).into_owned()
}

/// 解析 GM 命令里的无符号整数参数，支持十进制和 `0x` 十六进制。
///
/// 单独抽出来是因为 `shop` 的 A/B 两个旋钮要按十六进制试（客户端里看到的是 0x…），
/// 而 `u32::from_str` 只认十进制。
fn parse_u32_arg(text: &str) -> Option<u32> {
    let trimmed = text.trim();
    match trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => trimmed.parse::<u32>().ok(),
    }
}

/// 额外认 self —— 商店的 f0/f1 要试「指向玩家自己」这一组。
///
/// u32::MAX 只是占位，世界循环拿到后替换成玩家的 actor id。
fn parse_u32_or_self(text: &str) -> Option<u32> {
    if text.trim().eq_ignore_ascii_case("self") {
        Some(u32::MAX)
    } else {
        parse_u32_arg(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn real_config() -> hx2_config::Config {
        let directory = Path::new("../../data/Scp");
        assert!(
            directory.is_dir(),
            "单测依赖真实配置表 server/data/Scp（相对 crate 目录的 ../../data/Scp）"
        );
        hx2_config::Config::load(directory).expect("配置表必须能读出来")
    }

    /// 两套词条模板里的 18 个效果 ID 都必须在效果表里，且都能映射到词条类型。
    ///
    /// 这条测试的价值：效果 ID 是手抄的（`TypeID*100+序号`），写错一位在游戏里
    /// 表现为「词条静默不生效」——不报错、面板不变，很难查。
    #[test]
    fn demo_effect_templates_all_map_to_affixes() {
        let config = real_config();
        for (label, template) in [
            ("A 防具", DEMO_ARMOUR_EFFECTS),
            ("B 武器首饰", DEMO_OFFENSE_EFFECTS),
        ] {
            for effect_id in template {
                let entry = config
                    .effects
                    .get(i32::from(effect_id))
                    .unwrap_or_else(|| panic!("{label} 模板里的效果 {effect_id} 不在效果表"));
                let type_id = u16::try_from(entry.type_id)
                    .unwrap_or_else(|_| panic!("效果 {effect_id} 的 TypeID 超出 u16"));
                assert!(
                    hx2_actor::AffixKind::from_type_id(type_id).is_some(),
                    "{label} 模板里的效果 {effect_id}（TypeID {type_id} {}）不映射到任何词条",
                    entry.name
                );
            }
        }
    }
}