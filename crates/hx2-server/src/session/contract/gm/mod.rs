//! 调试 API 的能力实现（完整命令清单见 `DebugHandler::help`）。
//!
//! 协议与监听那一层在 `hx2-gm`（不认识游戏），这里只负责「拿到命令之后
//! 真去改库、真去推包」。新增能力 = 在这里加一个 `match` 分支，
//! 协议层和工具侧都不用跟着改。
//!
//! # 为什么要在服务端进程里跑
//!
//! 发包依赖 `registry` 里那些会话专属的写通道，那是纯内存状态；外部进程
//! 拿不到。所以「改库」外面可以做，「立刻让客户端看见」必须在进程内做。

use crate::session::domain::notice::{money_message, NOTICE_TYPE_FLOAT};
use crate::session::domain::item::{
    fill_probe_mask, fill_probe_values, goods_uid_high, send_clean_show, send_container_contents,
    set_fill_probe_mask, set_fill_probe_values, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY,
};
use crate::session::infra::store::load_goods_book;
use std::sync::{Arc, MutexGuard};

use hx2_db::goods as goods_dao;
use hx2_db::Database;
use hx2_gm::{GmHandler, Reply, Request};
use hx2_proto::contracts_db::SGoodsGet_GetSet;

use crate::session::{AppState, ClientCommand, DebugOverride};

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

mod actor;
mod item;
mod world;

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
            "raw" => self.raw(&request),
            "depot" => self.depot(&request),
            "shop" => self.shop(&request),
            "dup" => self.dup(&request),
            "potion" => self.potion(&request),
        "hpcap" => self.hpcap(&request),
            "mp" => self.mp(&request),
            "money" => self.money(&request),
            "exp" => self.exp(&request),
            "unlockskill" => self.unlockskill(&request),
            "learnall" => self.learnall(&request),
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