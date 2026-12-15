//! 仓库：开窗、翻页、升级、存取物品、存取金钱。

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, THING_ACTION_HEAD_LEN, actor};
use crate::session::domain::item::{send_slots_after_drag, goods_uid_high, current_map_id, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use hx2_proto::wire::encode_thing_action;

mod goods;
mod upgrade;

pub(crate) use goods::{deposit_goods_to_depot, take_goods_from_depot};
pub(crate) use upgrade::unlock_depot;
use upgrade::{transfer_depot_money, upgrade_depot};
/// 打开个人仓库的动作号。
///
/// 证据链（TradeClient.dll，全部静态）：
/// 1. sub_1000B3A0 里 v2->vtable[32](v2, this, 4167, 3, 0, "CDepot_C::OnAction")
///    → 下行 (5,5) 0x1047 的接收器是 sub_1002F100。
/// 2. sub_1002F100(this, a2, n0xC)：uid = *(u64*)a2、count = *(u32*)(a2+8)、
///    每块 **123 字节**，逐块 slot3(431 或 432, 400, block, &uid)。
/// 3. 431 = 自己的仓库、432 = 对方的仓库；uid 与本机主角 uid 不匹配时**整包静默丢弃**。
///
/// 注意 0x1047 也是客户端上行的「地图载入完成」（THING_ACTION_MAP_LOADED），
/// 两者方向相反、互不冲突。
pub const DEPOT_ACTION_OPEN: u16 = 0x1047;

/// 上行 0x1047 的「地图载入完成」命令号。
///
/// 同一个动作号在进世界后是仓库命令（cmd 0~7），只有进图这一条是 cmd 6。
/// 分流在 `scene.rs`：body 4 字节且首 u32 == 6 → `MapLoaded`，其余 → `Depot`。
pub const DEPOT_CMD_MAP_LOADED: u32 = 6;

/// 上行 0x1047 的命令号：1 = 存钱（CMD_SAVE_MONEY）。
///
/// 语义铁证是客户端自己的提示文字：`TradeClient!sub_1000B640`（cmd 1 handler）
/// push `0x1005E38C`「您存入了」+ `0x1005E398`「您总共存入」。
/// 上行 body = `[u32 cmd][u32 金额]`（实测 `[01,00,00,00, 10,27,00,00]` = 存 10000）。
pub const DEPOT_CMD_SAVE_MONEY: u32 = 1;

/// 上行 0x1047 的命令号：2 = 取钱（CMD_GET_MONEY）。
///
/// `TradeClient!sub_1000B8A0`（cmd 2 handler）push `0x1005E3AC`「您取出了」
/// + `0x1005E3B8`「您的仓库还剩下」。
pub const DEPOT_CMD_GET_MONEY: u32 = 2;

/// 仓库升级（客户端窗口 168 的「仓库升级」按钮）。上行 body 只有 4 字节 `[u32 3]`。
pub const DEPOT_CMD_UPGRADE: u32 = 3;

/// 仓库翻页（上下行同号）：7 = 切到第 N 页。
///
/// **上行**（客户端 → 服务端）：`TradeClient!sub_100096D0`（下一页）/ `sub_10009800`
/// （上一页）在「目标页从未访问过」时走 `v2 = sub_1000B300(); (*(v2+20))(v2, v3)`，
/// 即通过 CDepot_C 的 vtable slot 5 把目标页号发上来。body = `[u32 7][u32 page]`。
/// 开窗后客户端自己也会先发一条 page=1（实测日志 `[07,00,00,00, 01,00,00,00]`）。
///
/// **下行**（服务端 → 客户端）：`TradeClient!sub_1000BB90` 把 body 第一个 u32 当页码
/// 交给窗口 168 的 401 分支（`slot3(CWndMgr, 168, 401, page, 0)`）。
/// 开窗后必须补发一条 page=1，否则窗口 168 的 400 分支首次打开时会把两个翻页按钮藏起来。
pub const DEPOT_CMD_PAGE: u32 = 7;

/// 仓库最高等级。客户端窗口 168 有 5 个容器控件（`sub_1000A750` 按页号显示第 N 个），
/// 所以页数上限就是 5。
pub const DEPOT_MAX_LEVEL: u32 = 5;

/// 仓库升级价格表，单位铜（1 金 = 10000 铜），下标 = 当前等级 - 1。
///
/// 用户 2026-12-03 定：20 金 / 200 金 / 2000 金 / 5000 金，四次升到 5 页。
/// 客户端 `sub_100095F0` 只有一个写死的门槛「身上钱 >= 200000（20 金）才发包」，
/// 那是第一级；后面的档位客户端不判断，全由服务端拦。
pub const DEPOT_UPGRADE_COSTS: [i64; 4] = [
    20 * 10_000,    // 1 → 2 页
    200 * 10_000,   // 2 → 3 页
    2_000 * 10_000, // 3 → 4 页
    5_000 * 10_000, // 4 → 5 页
];

/// 从当前等级查下一级的价格（铜）。等级越界时返回 `i64::MAX`，等于「永远买不起」。
pub fn depot_upgrade_cost(level_before: u32) -> i64 {
    let index = level_before.saturating_sub(1) as usize;
    DEPOT_UPGRADE_COSTS.get(index).copied().unwrap_or(i64::MAX)
}

/// 开通个人仓库（第 1 页）要求的人物等级与费用。
pub const DEPOT_OPEN_MIN_ACTOR_LEVEL: u32 = 20;
pub const DEPOT_OPEN_COST: i64 = 20 * 10_000;

/// 扩容第 2~5 页要求的人物等级，下标 = 当前等级 - 1。
pub const DEPOT_UPGRADE_MIN_LEVELS: [u32; 4] = [40, 60, 80, 100];

/// 查扩容到下一页要求的人物等级；越界返回 u32::MAX。
pub fn depot_upgrade_min_level(level_before: u32) -> u32 {
    let index = level_before.saturating_sub(1) as usize;
    DEPOT_UPGRADE_MIN_LEVELS.get(index).copied().unwrap_or(u32::MAX)
}

/// 仓库页码对应的中文数字（1..=5）。
pub fn depot_page_cn(page: u32) -> &'static str {
    match page {
        1 => "一",
        2 => "二",
        3 => "三",
        4 => "四",
        5 => "五",
        _ => "五",
    }
}

/// 渲染未开通仓库时的掌柜对话 HTML（外挂模板 `depot/gate`）。
pub(crate) fn build_depot_gate_html(
    state: &Arc<AppState>,
    npc_name: &str,
    actor_level: u32,
    npc_uid_low: u32,
    npc_uid_high: u32,
) -> Vec<u8> {
    let vars = crate::html::Vars::new()
        .text("npc_name", npc_name)
        .text("actor_level", actor_level.to_string())
        .flag("can_open", actor_level >= DEPOT_OPEN_MIN_ACTOR_LEVEL)
        .text("npc_uid_low", npc_uid_low.to_string())
        .text("npc_uid_high", npc_uid_high.to_string());
    match state.html.render("depot/gate", &vars) {
        Ok(html) => crate::session::infra::encode_gbk(&crate::html::kit::apply_layout(&html)),
        Err(error) => {
            println!("[html] 渲染 depot/gate 失败：{error}");
            crate::session::infra::encode_gbk(
                "<div width=\"350\" height=\"420\" left=\"652\" top=\"256\"><text size=\"14\" color=\"255,120,120\">面板加载失败</text><br></div>",
            )
        }
    }
}

/// 下行 0x1047 的命令号：0 = 打开仓库视图（CMD_VIEW）。
///
/// `TradeClient!sub_1000B130` 取 payload 第一个 u32 当命令号，只有 < 8 才分发。
pub const DEPOT_CMD_VIEW: u32 = 0;

/// CMD_VIEW 的参数长度（`sub_1000B510` 重排成 14 个 u32 交给窗口 168）。
pub const DEPOT_CMD_VIEW_LEN: usize = 56;

/// 下行 0x1047 的命令号：5 = 设置目标坐标（CMD_SET_TARGET）。
///
/// `TradeClient!sub_1000BBE0`（`sub_1000B130` 命令表第 5 项）全文只有三句：
/// ```c
/// if (len < 8) return;
/// *(u32 *)(this + 8) = *(u32 *)payload;      // CDepot_C[2]
/// *(u32 *)(this + 12) = *(u32 *)(payload+4); // CDepot_C[3]
/// ```
/// 而 `sub_1000B510`（CMD_VIEW）里 `v9[0]/v9[1]` 正是从这两个字段取的，
/// 再经 `sub_10009920`（窗口 168 OnShow）写进 `[窗口+0x178]/[+0x17C]`，
/// 定时器 `sub_1000A1B0` 每秒拿它们调 `sub_1002F700(x, y)` 按格子查对象，
/// 查不到或距离 >= 10 格就关窗。
///
/// 所以 **CMD_VIEW 之前必须先发 CMD_SET_TARGET**，否则 `CDepot_C+8/+12` 恒 0
/// （构造函数只写两个 vftable），窗口必然一秒后自动关闭。
pub const DEPOT_CMD_SET_TARGET: u32 = 5;

/// CMD_SET_TARGET 的参数长度：两个 u32，目标对象的格子坐标 (x, y)。
pub const DEPOT_CMD_SET_TARGET_LEN: usize = 8;

/// 仓库容器 id 的起点：1 = 装备栏、2 = 背包，所以仓库从 3 开始连着占 5 个。
///
/// 5 是客户端的上限：sub_10008E60 的 400 分支固定循环 5 次
/// （*(a3 + 4*j + 8) 取容器 id、*(a3 + 4*j + 28) 取容量）。
pub const DEPOT_CONTAINER_ID_BASE: u32 = 3;

/// 仓库页数上限，同时也是 sub_10008E60 里的循环次数。
pub const DEPOT_CONTAINER_COUNT: usize = 5;

/// 每页格子数。
///
/// 直接引用 `hx2_world` 的常量，避免「开窗包写的容量」和「物品账本实际容量」
/// 两处各写一个数、以后只改一处又对不上。
pub const DEPOT_PAGE_SIZE: u32 = hx2_world::WAREHOUSE_PAGE_SLOT_COUNT;
/// 仓库掌柜族的模板 id（monster.cse 实测）。
pub const DEPOT_NPC_TEMPLATES: [u32; 6] = [6000010, 6000011, 6000012, 6000013, 10044, 10242];



/// 告知仓库窗口这个 NPC 的 uid（`cmd 1`）。
pub fn build_depot_set_target_packet(actor_id: i32, npc_uid_low: u32, npc_uid_high: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + DEPOT_CMD_SET_TARGET_LEN);
    body.extend_from_slice(&DEPOT_CMD_SET_TARGET.to_le_bytes());
    body.extend_from_slice(&npc_uid_low.to_le_bytes());
    body.extend_from_slice(&npc_uid_high.to_le_bytes());
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let written = encode_thing_action(i64::from(actor_id), DEPOT_ACTION_OPEN, &body, &mut packet)
        .expect("仓库坐标包缓冲区按长度精确分配");
    packet.truncate(written);
    packet
}

/// 组一条 `(5,5) 0x1047` 个人仓库打开包。
///
/// **2026-11-30 深夜定案（推翻之前的 123 字节块方案）**：
/// 下行 0x1047 的接收器是 `TradeClient!sub_1000B130`（CDepot_C 第二个 vtable 的 slot 0），
/// 它先取 payload 的第一个 u32 当**命令号**，再分发给 8 个 handler：
///
/// ```c
/// n8 = *v6;                       // 第一个 u32 = 命令号 0..7
/// if (n8 < 8) handler(this, v6 + 1, n4);
/// ```
///
/// 命令 0 = CMD_VIEW（`sub_1000B510`），它把参数重排成 14 个 u32（56 字节）后
/// 发给**窗口 168** 的动作 400，窗口侧 `TradeClient!sub_10008E60` 读：
/// ```text
/// +8+4j   u32 容器 id[j]      (j = 0..4)
/// +28+4j  u32 容器容量[j]     (j = 0..4)
/// +48     u32 总页数
/// +52     u32 仓库金钱
/// ```
///
/// 所以 body = `[u32 cmd=0][56 字节参数]`，整包 = 14 头 + 60 = **74 字节**。
///
/// 之前发的 `[u64 uid][u32 count][123 字节块]`，第一个 u32 是 uid 低 32 位（15），
/// 15 >= 8，`sub_1000B130` 直接不分发 —— 这才是「窗口一直不弹、trace 零线索」的根因。
pub fn build_depot_open_packet(
    actor_id: i32,
    npc_uid_low: u32,
    npc_uid_high: u32,
    page_count: u32,
    money: u32,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + DEPOT_CMD_VIEW_LEN);
    body.extend_from_slice(&DEPOT_CMD_VIEW.to_le_bytes());
    let mut param = [0u8; DEPOT_CMD_VIEW_LEN];
    // param[0..8] 原版客户端读进栈后**丢弃不用**（sub_1000B510 的 -0x5C/-0x58），
    // 真正决定窗口存活的是 cmd 5 写进 CDepot_C+8/+12 的那 8 字节。
    // 这 8 字节是 **NPC 的 8 字节 uid**（低 32 位在前），不是格子坐标。
    param[0..4].copy_from_slice(&npc_uid_low.to_le_bytes());
    param[4..8].copy_from_slice(&npc_uid_high.to_le_bytes());
    param[8..12].copy_from_slice(&money.to_le_bytes());
    for index in 0..DEPOT_CONTAINER_COUNT {
        let id_offset = 12 + 8 * index;
        let size_offset = 16 + 8 * index;
        param[id_offset..id_offset + 4]
            .copy_from_slice(&(DEPOT_CONTAINER_ID_BASE + index as u32).to_le_bytes());
        param[size_offset..size_offset + 4].copy_from_slice(&DEPOT_PAGE_SIZE.to_le_bytes());
    }
    param[52..56].copy_from_slice(&page_count.to_le_bytes());
    body.extend_from_slice(&param);

    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let written = encode_thing_action(i64::from(actor_id), DEPOT_ACTION_OPEN, &body, &mut packet)
        .expect("仓库窗口包缓冲区按长度精确分配");
    packet.truncate(written);
    packet
}

/// 组一条「通知客户端翻到第 page 页」的 0x1047 cmd 7 包。
///
/// 客户端 handler `TradeClient!sub_1000BB90`：`if (n4 >= 4) slot3(168, 401, *a1, 0)`，
/// 即把 body 的第一个 u32 当页码发给窗口 168 的 401 分支。
///
/// **开窗后必须补发这条**：窗口 168 的 400 分支里，首次打开（`this+392` 即「已访问
/// 最大页」还是 0）会走 else 路径，末尾把「上一页」「下一页」两个按钮 `SetVisible(0)`
/// 掉。401 分支才会按「当前页 / 总页数」重新显隐 —— 这就是 2026-12-02 用户升到
/// 2 页却「翻页按钮点不动」的原因（按钮被藏起来了，不是没连回调）。
pub fn build_depot_page_packet(actor_id: i32, page: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&DEPOT_CMD_PAGE.to_le_bytes());
    body.extend_from_slice(&page.to_le_bytes());
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let written = encode_thing_action(i64::from(actor_id), DEPOT_ACTION_OPEN, &body, &mut packet)
        .expect("仓库翻页包缓冲区按长度精确分配");
    packet.truncate(written);
    packet
}


/// 把个人仓库窗口推给某个连接。
pub(crate) fn send_depot_open(
    peer: &str,
    actor_id: i32,
    npc_uid_low: u32,
    npc_uid_high: u32,
    page_count: u32,
    money: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    // 两条动作包必须分成两次写：客户端按「一次 recv 一条消息」切包，
    // 拼进同一个 Vec 会被当成一条（动作号取第一条、payload 取后面全部），
    // cmd 0 读到的参数整体错位 —— 这正是「窗口弹出但一秒就关」的另一半原因。
    let set_target = build_depot_set_target_packet(actor_id, npc_uid_low, npc_uid_high);
    crate::session::infra::send_via(writer, &set_target)?;
    // 本地回环上两次 write 仍可能被 Nagle 合并成一次 recv，隔一小会儿最稳。
    std::thread::sleep(std::time::Duration::from_millis(30));
    let packet = build_depot_open_packet(actor_id, npc_uid_low, npc_uid_high, page_count, money);
    crate::session::infra::send_via(writer, &packet)?;
    // 开窗后补一条 cmd 7 page=1：窗口 168 的 400 分支首次打开时（「已访问最大页」还是 0）
    // 走 else 路径，末尾 SetVisible(上一页, 0) + SetVisible(下一页, 0) 把两个翻页按钮
    // 都藏起来；401 分支才会按「当前页 / 总页数」重新显隐。见 DEPOT_CMD_PAGE 的注释。
    if page_count >= 2 {
        std::thread::sleep(std::time::Duration::from_millis(30));
        let page_packet = build_depot_page_packet(actor_id, 1);
        crate::session::infra::send_via(writer, &page_packet)?;
    }
    println!(
        "[{peer}] 场景服 → (5,5) 0x1047 仓库窗口 目标包={} 字节 开窗包={} 字节 uid={actor_id:08X} 目标uid={npc_uid_low:08X}/{npc_uid_high:08X} 页数={page_count} 金钱={money}",
        set_target.len(),
        packet.len()
    );
    Ok(())
}
/// 组一条 `(5,5) 0x1047` 的存/取钱应答包。
///
/// body 必须 **12 字节**：`[u32 cmd][u32 金额][u32 剩余]`。
///
/// 客户端分发器 `TradeClient!sub_1000B2B7` 先剥掉 cmd（`payload += 4`、`len += 4`），
/// handler（`sub_1000B640` 存 / `sub_1000B8A0` 取）再用 `len < 8` 判断后读两个 u32。
/// 只发 8 字节的话 handler 会把第三个 u32 读越界，所以这里固定 12。
///
/// 第三个字段的含义由客户端 handler 自己的提示文字决定：
/// - cmd 1：`0x1005E398`「您总共存入」→ 存入后的**仓库总额**
/// - cmd 2：`0x1005E3B8`「您的仓库还剩下」→ 取出后的**仓库剩余**
///
/// 两者都是「操作后的仓库余额」，所以传参统一叫 `ware_after`。
pub fn build_depot_money_reply(actor_id: i32, command: u32, amount: u32, ware_after: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(12);
    body.extend_from_slice(&command.to_le_bytes());
    body.extend_from_slice(&amount.to_le_bytes());
    body.extend_from_slice(&ware_after.to_le_bytes());
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let written = encode_thing_action(i64::from(actor_id), DEPOT_ACTION_OPEN, &body, &mut packet)
        .expect("仓库存取钱包缓冲区按长度精确分配");
    packet.truncate(written);
    packet
}

/// 从已持有的数据库连接读仓库等级；None 表示尚未开通。
pub(crate) fn depot_level_opt_from(database: &hx2_db::Database, actor_id: i32) -> Option<u32> {
    hx2_db::session_tables::load_depot_level(database.connection(), actor_id as i64)
        .map(|level| level.clamp(1, i64::from(DEPOT_MAX_LEVEL)) as u32)
}

/// 从已持有的数据库连接读仓库等级。没记录过时按 1 级兜底（给已开窗后的操作用）。
///
/// 单独抽出来是为了让「已经持锁」的调用方复用 —— `load_depot_level` 自己会
/// 再 lock 一次，std 的 `Mutex` 不可重入，混用就死锁（建号卡死那次的老坑）。
pub(crate) fn depot_level_from(database: &hx2_db::Database, actor_id: i32) -> u32 {
    depot_level_opt_from(database, actor_id).unwrap_or(1)
}

/// 处理客户端在仓库窗口里点的「存」「取」（上行 0x1047）。
///
/// 上行 body = `[u32 cmd][u32 金额]`，实测：
/// `[01,00,00,00, 10,27,00,00]` = 存 10000、`[02,00,00,00, 20,4E,00,00]` = 取 20000。
///
/// cmd 3 = 仓库升级，cmd 7 = 翻页（`[u32 7][u32 页码]`），语义见 `DEPOT_CMD_PAGE`。
pub(crate) fn handle_depot_request(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    if body.len() < 4 {
        println!("[{peer}]   仓库命令太短（{} 字节），丢弃", body.len());
        return Ok(false);
    }
    let command = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    match command {
        DEPOT_CMD_SAVE_MONEY | DEPOT_CMD_GET_MONEY => {
            if body.len() < 8 {
                println!("[{peer}]   仓库存/取钱参数不足（{} 字节），丢弃", body.len());
                return Ok(false);
            }
            let amount = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            transfer_depot_money(state, peer, actor_id, command, amount, writer)
        }
        DEPOT_CMD_UPGRADE => upgrade_depot(state, peer, actor_id, writer),
        DEPOT_CMD_PAGE => {
            if body.len() < 8 {
                println!("[{peer}]   仓库翻页参数不足（{} 字节），丢弃", body.len());
                return Ok(false);
            }
            let max_page = state
                .database
                .lock()
                .map(|database| depot_level_from(&database, actor_id))
                .unwrap_or(1);
            let page = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            let page = page.clamp(1, max_page);
            let container_id = DEPOT_CONTAINER_ID_BASE + page - 1;
            crate::session::domain::item::send_container_contents(state, peer, actor_id, container_id, writer)?;
            // 补发 cmd 7 翻页回包：客户端 TradeClient!sub_100096D0 首次翻新页后会先把
            // 下一页按钮置灰，等 cmd 7 触发窗口 168 的 401 分支按 page/总页数重新点亮。
            let page_packet = build_depot_page_packet(actor_id, page);
            crate::session::infra::send_via(writer, &page_packet)?;
            println!("[{peer}]   仓库翻页到第 {page}/{max_page} 页（容器 {container_id}）");
            Ok(false)
        }
        DEPOT_CMD_MAP_LOADED => {
            // 分流之后不该走到这里；真到了说明进图那条被重复投递，忽略即可。
            println!("[{peer}]   仓库命令收到 cmd 6（地图载入），忽略");
            Ok(false)
        }
        other => {
            println!(
                "[{peer}]   仓库命令 cmd {other}（{} 字节）暂未实现: {:02X?}",
                body.len(),
                body
            );
            Ok(false)
        }
    }
}

