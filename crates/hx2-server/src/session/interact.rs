//! NPC 交互窗口（root 5 / main 9）。
//!
//! 客户端这套是「服务端把 HTML 富文本推过去、客户端自己渲染成窗口」，和 2009 版
//! `SrcServer/InteractServer/InteractServer.cpp` 的「Lua 函数名 + 参数」完全不是一回事。
//! 整条链路的证据链在 `.planning/2026-11-26-npc-interact/findings.md`。
//!
//! # 上下行格式（全部实测）
//!
//! ```text
//! 服务端 → 客户端： [u16 root=5][u16 main=9][u16 子类型 0] + HTML
//! 客户端 → 服务端： [u16 root=5][u16 main=9][u16 子类型 0] + href 字符串 + 0x00
//! ```
//!
//! 上行那条是用户点 `<a href="cmd_a">` 后抓到的：body 8 字节 `00 00 63 6D 64 5F 61 00`。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_db::actor;
use hx2_proto::thing::{CMD_ROOT_THING, THING_MAIN_ACTION, THING_MAIN_INTERACT};
use hx2_proto::wire::{encode_thing_action, THING_ACTION_HEAD_LEN};

use hx2_world::ThingId;

use super::session_state::OpenInteraction;
use super::world_state::WorldState;
use super::AppState;

/// 子类型 0 = HTML 正文。
///
/// 依据 `InteractClient!sub_1000EC00` 的 `switch`：0 → `sub_10013010(v4)`（CInteractWindow
/// 的 HTML 渲染），1 → 任务窗口数据，2 → 任务窗口切页，5 → 技能学习窗口。
pub const INTERACT_SUBTYPE_HTML: u16 = 0;

/// 能和 NPC 对话的最大格距（切比雪夫距离，即 max(|dx|,|dy|)）。
///
/// 伪服 `authorize_npc_meet` 用的是 16 格，那是 `hx2_protocol_probe.py:2721` 抓包
/// 调出来的口径；但 16 格等于半个屏幕，2026-11-27 用户实测「从屏幕左下角都能和
/// 右上角的 NPC 对话」。
///
/// 用户要求**统一 4 格，不按 NPC 的 eyeshot 分档**（m18190 第 3 条），所以这里
/// 是固定值。`monster.cse` 的 eyeshot 列照常解析进 `MonsterTemplate`，留给以后
/// 怪物 AI 的索敌范围用，交互这里不用它。
pub const NPC_TALK_RANGE: i32 = 4;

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

/// 升级要求的人物等级。同样来自客户端 `sub_100095F0` 的 `n30 >= 30`。
pub const DEPOT_UPGRADE_MIN_ACTOR_LEVEL: u32 = 30;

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


/// 组一条 `(5,9,子类型 0) + HTML` 的交互窗口包。
///
/// 排布是 `[u16 root=5][u16 main=9][u16 子类型]` 直接接正文，**没有 uid 前缀**：
/// 客户端接收器 `sub_1000EC00(__int16 *a1, unsigned int n2)` 第一句就是
/// `v3 = *a1; v4 = a1 + 1; v5 = n2 - 2;`，把第一个 u16 当子类型、后面的当正文。
pub fn build_interact_html_packet(html: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(6 + html.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_INTERACT.to_le_bytes());
    packet.extend_from_slice(&INTERACT_SUBTYPE_HTML.to_le_bytes());
    packet.extend_from_slice(html);
    packet
}

/// 把交互窗口推给某个连接。
///
/// 客户端解析 HTML 失败是**静默**的（`sub_1000D620` 返回 0，trace 里一个字都不打），
/// 所以这里把包长和正文首字节打出来，联调时靠日志二分。
pub(crate) fn send_interact_html(
    peer: &str,
    html: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let packet = build_interact_html_packet(html);
    super::send_via(writer, &packet)?;
    let head = html.first().copied().unwrap_or(0);
    println!(
        "[{peer}] 场景服 → (5,9) 交互窗口 包长={} 正文={} 字节 首字节={:#04X}",
        packet.len(),
        html.len(),
        head
    );
    Ok(())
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
    super::send_via(writer, &set_target)?;
    // 本地回环上两次 write 仍可能被 Nagle 合并成一次 recv，隔一小会儿最稳。
    std::thread::sleep(std::time::Duration::from_millis(30));
    let packet = build_depot_open_packet(actor_id, npc_uid_low, npc_uid_high, page_count, money);
    super::send_via(writer, &packet)?;
    // 开窗后补一条 cmd 7 page=1：窗口 168 的 400 分支首次打开时（「已访问最大页」还是 0）
    // 走 else 路径，末尾 SetVisible(上一页, 0) + SetVisible(下一页, 0) 把两个翻页按钮
    // 都藏起来；401 分支才会按「当前页 / 总页数」重新显隐。见 DEPOT_CMD_PAGE 的注释。
    if page_count >= 2 {
        std::thread::sleep(std::time::Duration::from_millis(30));
        let page_packet = build_depot_page_packet(actor_id, 1);
        super::send_via(writer, &page_packet)?;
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

/// 从已持有的数据库连接读仓库等级。没记录过就是 1 级（只有第 1 页）。
///
/// 单独抽出来是为了让「已经持锁」的调用方复用 —— `load_depot_level` 自己会
/// 再 lock 一次，std 的 `Mutex` 不可重入，混用就死锁（建号卡死那次的老坑）。
pub(crate) fn depot_level_from(database: &hx2_db::Database, actor_id: i32) -> u32 {
    database
        .connection()
        .query_row(
            "SELECT depot_level FROM actor_depot_settings WHERE actor_id = ?1",
            [actor_id as i64],
            |row| row.get::<_, i64>(0),
        )
        .map(|level| level.clamp(1, i64::from(DEPOT_MAX_LEVEL)) as u32)
        .unwrap_or(1)
}

/// 处理「仓库升级」（0x1047 cmd 3）。
///
/// 客户端 `TradeClient!sub_100095F0` 在本地已经筛过一遍（人物 ≥30 级、身上 ≥20 万），
/// 但那是**客户端判断**，服务端必须自己再算：这套协议没有任何防重放，客户端也不校验。
///
/// 成功时**不回 cmd 3**。客户端 cmd 3 的 handler `sub_1000BB00` 拿到包就硬编码调
/// `sub_10009AD0(2)` 把总页数改成 2 —— 升到 3 页以上会被它改错。改成重发开窗包
/// （cmd 0），页数完全由服务端说了算。
///
/// 返回 true 表示「钱变了，调用方要重发 329」。
fn upgrade_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    // 校验和写入全在同一个数据库锁里；失败时把提示语带出来，锁外再发。
    let outcome: Result<(u32, i64, i64), String> = (|| {
        let database = state
            .database
            .lock()
            .map_err(|_| "数据库锁被毒化".to_string())?;
        let Some(record) = actor::load(&database, actor_id)
            .map_err(|error| format!("读角色失败: {error}"))?
        else {
            return Err(format!("actor {actor_id} 在库里没有"));
        };
        let mut data = hx2_actor::ActorData::from_record(record);
        let level_before = depot_level_from(&database, actor_id);
        if level_before >= DEPOT_MAX_LEVEL {
            return Err("您的仓库已经是最高等级".to_string());
        }
        if data.level() < DEPOT_UPGRADE_MIN_ACTOR_LEVEL {
            return Err(format!("{} 级后才能升级仓库", DEPOT_UPGRADE_MIN_ACTOR_LEVEL));
        }
        let cost = depot_upgrade_cost(level_before);
        if data.held_money() < cost {
            return Err(format!(
                "升级仓库需要 {} 金，您身上只有 {} 金",
                cost / 10_000,
                data.held_money() / 10_000
            ));
        }
        data.add_held_money(-cost, &state.levels);
        let level_after = level_before + 1;
        database
            .connection()
            .execute(
                "INSERT INTO actor_depot_settings (actor_id, depot_level) VALUES (?1, ?2)
                 ON CONFLICT(actor_id) DO UPDATE SET depot_level = excluded.depot_level",
                (actor_id as i64, i64::from(level_after)),
            )
            .map_err(|error| format!("写仓库等级失败: {error}"))?;
        actor::save(&database, data.record())
            .map_err(|error| format!("写角色失败: {error}"))?;
        Ok((level_after, data.ware_money(), cost))
    })();
    match outcome {
        Err(message) => {
            println!("[{peer}]   仓库升级失败：{message}");
            super::item_effect::push_notice(writer, actor_id, &message)?;
            Ok(false)
        }
        Ok((level_after, ware_money, cost)) => {
            // npc uid 传 0：cmd 0 的 param[0..8] 客户端读进栈后直接丢弃
            // （sub_1000B510 的 -0x5C/-0x58 只被后面 cmd 5 写的 CDepot_C+8/+12 取代），
            // 真正决定窗口存活的是之前 cmd 5 存进 CDepot_C 的那 8 字节，这里不重发 cmd 5。
            let packet = build_depot_open_packet(actor_id, 0, 0, level_after, ware_money as u32);
            super::send_via(writer, &packet)?;
            println!(
                "[{peer}]   仓库升级到 {level_after}/{DEPOT_MAX_LEVEL} 级（{} 页），扣 {} 金 {} 银 {} 铜，重发开窗包 {} 字节",
                level_after,
                cost / 10_000,
                cost % 10_000 / 100,
                cost % 100,
                packet.len()
            );
            Ok(true)
        }
    }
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
            let page = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            let page = page.clamp(1, DEPOT_MAX_LEVEL);
            let container_id = DEPOT_CONTAINER_ID_BASE + page - 1;
            super::container::send_container_contents(state, peer, actor_id, container_id, writer)?;
            println!("[{peer}]   仓库翻页到第 {page} 页（容器 {container_id}）");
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

/// 在「身上」和「仓库」之间搬钱，成功后回 cmd 1/2 应答包。
///
/// 整个「读 → 改 → 写」在同一个数据库锁里完成，**锁外才发包**：
/// std 的 `Mutex` 不可重入，持锁期间调任何会再 lock 的函数都会死锁
/// （建号卡死那次就是这么来的，见 `.planning/` 记录）。
fn transfer_depot_money(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    command: u32,
    amount: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    if amount == 0 {
        println!("[{peer}]   仓库存/取金额 0，忽略");
        return Ok(false);
    }
    let amount = i64::from(amount);
    let (held_after, ware_after) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(record) = actor::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        else {
            println!("[{peer}]   仓库转账：actor {actor_id} 在库里没有");
            return Ok(false);
        };
        let mut data = hx2_actor::ActorData::from_record(record);
        let held_before = data.held_money();
        let ware_before = data.ware_money();
        // 目标侧必须装得下：`add_held_money` / `add_ware_money` 会把结果 clamp 到
        // 等级上限，装不下的那部分**直接蒸发**（返回值小于请求量，钱就没了）。
        // 2026-12-02 用户实测：身上顶到 99999999 再取钱，客户端照样说「取出了」，
        // 但到账的只有一点点。所以搬之前先算剩余空间，装不下就整笔拒绝。
        let (hold_limit, ware_limit) = state.levels.money_limits(data.level());
        if command == DEPOT_CMD_SAVE_MONEY {
            if held_before < amount {
                println!("[{peer}]   存钱 {amount} 但身上只有 {held_before}，拒绝");
                return Ok(false);
            }
            let room = ware_limit.saturating_sub(ware_before);
            if room < amount {
                println!("[{peer}]   存钱 {amount} 但仓库最多还能放 {room}，拒绝");
                return Ok(false);
            }
            data.add_held_money(-amount, &state.levels);
            data.add_ware_money(amount, &state.levels);
        } else {
            if ware_before < amount {
                println!("[{peer}]   取钱 {amount} 但仓库只有 {ware_before}，拒绝");
                return Ok(false);
            }
            let room = hold_limit.saturating_sub(held_before);
            if room < amount {
                println!("[{peer}]   取钱 {amount} 但身上最多还能装 {room}，拒绝");
                return Ok(false);
            }
            data.add_ware_money(-amount, &state.levels);
            data.add_held_money(amount, &state.levels);
        }
        let held_after = data.held_money();
        let ware_after = data.ware_money();
        actor::save(&database, data.record())
            .map_err(|error| io::Error::other(format!("写角色失败: {error}")))?;
        (held_after, ware_after)
    };
    // 锁已释放，发包安全。
    let packet = build_depot_money_reply(actor_id, command, amount as u32, ware_after as u32);
    super::send_via(writer, &packet)?;
    let verb = if command == DEPOT_CMD_SAVE_MONEY {
        "存入"
    } else {
        "取出"
    };
    println!(
        "[{peer}]   仓库{verb} {amount} 文：身上 {held_after}、仓库 {ware_after}（回包 {} 字节）",
        packet.len()
    );
    Ok(true)
}

/// 上行 `(5,9)` 的 body 拆成「子类型 + 剩余字节」。
pub struct ClientReply<'a> {
    pub subtype: u16,
    pub payload: &'a [u8],
}

pub fn parse_client_reply(body: &[u8]) -> Option<ClientReply<'_>> {
    if body.len() < 2 {
        return None;
    }
    Some(ClientReply {
        subtype: u16::from_le_bytes([body[0], body[1]]),
        payload: &body[2..],
    })
}

/// 上行 payload 是 C 字符串，截到第一个 NUL 之前。
pub fn trim_c_string(payload: &[u8]) -> &[u8] {
    let end = payload
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(payload.len());
    &payload[..end]
}

/// 把上行 payload 变成一个命令串。
///
/// 客户端把 href **按 GBK 原样回传**（面板 HTML 是我们用 encode_gbk 编的），
/// 所以这里必须先按 GBK 解。按 UTF-8 解会有两个连锁后果：
/// 中文全变成 U+FFFD → 命令文本成乱码 → 再 encode_gbk 时 U+FFFD 不可映射，
/// encoding_rs 会写出字面量 "&#65533;"，最后在游戏画面上显示成一串 &#65533;。
/// [2026-11-28] 用户点「试下方黄字」看到的就是这个。
pub fn payload_to_command(payload: &[u8]) -> String {
    let bytes = trim_c_string(payload);
    if bytes.is_ascii() {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let (text, _, had_errors) = encoding_rs::GBK.decode(bytes);
    if had_errors {
        String::from_utf8_lossy(bytes).into_owned()
    } else {
        text.into_owned()
    }
}

/// UTF-8 → GBK。客户端只认 GBK，这是全项目唯一一处编码转换的出口。
pub fn encode_gbk(text: &str) -> Vec<u8> {
    let (bytes, _, had_errors) = encoding_rs::GBK.encode(text);
    if had_errors {
        println!("[interact] 警告：GBK 编码丢字符，原文 {text:?}");
    }
    bytes.into_owned()
}

/// HTML 文本转义（`<text>` 里可能带用户输入的报错信息）。
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(character),
        }
    }
    out
}

/// 需要「角色」作为第一个参数的 GM 动词。
///
/// 交互窗口里点链接的人就是角色本人，所以面板上的 href 只写 `gm:add 1900 5`，
/// 角色 id 由这里补进去 —— 不把角色名（可能是中文 GBK）写进 href。
const VERBS_NEEDING_ACTOR: [&str; 15] = [
    "add",
    "del",
    "drop",
    "level",
    "prop",
    "brush",
    "notice",
    "bulletin",
    "wear",
    "bag",
    "shop",
    "depot",
    "money",
    "speed",
    "gap",
];

/// 生成 GM 面板的 HTML（已转成 GBK 字节）。
///
/// `last_result` 是上一次点击的执行结果，空串表示刚打开。
pub fn build_gm_panel_html(last_result: &str) -> Vec<u8> {
    let mut html = String::new();
    // 外层用 <div> 而不是 <window>：`sub_1000DE00` 把 window/img/br 当无子节点标签
    // 处理（只解析属性就返回），用它包内容会导致正文全丢。属性按名字查，不看标签名。
    // 尺寸：`sub_10013DD0` 里 width/height 直接算 `this+14 = width + this+12`、
    // `this+15 = height + this+13`，**没有任何上限裁剪**，所以能给多大给多大。
    // 560x460 是 1280x960 分辨率下既不挡人物又放得下十来行的尺寸。
    html.push_str("<div width=\"720\" height=\"680\" left=\"80\" top=\"40\">");
    html.push_str("<text color=\"255,255,0\">GM 控制台</text><br>");
    if last_result.is_empty() {
        html.push_str("<text>点下面的黄字执行命令，结果会显示在这行</text><br>");
    } else {
        html.push_str("<text color=\"128,255,128\">上次：");
        html.push_str(&escape_html(last_result));
        html.push_str("</text><br>");
    }
    // 货币：1 金 = 100 银 = 10000 铜，金上限 9999。
    // 100金99银99铜 = 100×10000 + 99×100 + 99 = 1,009,999 铜。
    // 现在 money 是「只改下发值、不写库」的调试覆盖；真钱体系（读写 lHoldMoney）另做。
    html.push_str("<br>");
    html.push_str("<text color=\"200,200,255\">【货币】</text><br>");
    html.push_str("<a href=\"gm:money 1009999\">加满 100金99银99铜</a><br>");
    html.push_str("<a href=\"gm:money 99990000\">拉到上限 9999 金</a><br>");
    html.push_str("<a href=\"gm:money 0\">清空金钱</a><br>");

    // 坐骑珠子：四职业 × 普通/高级。
    //
    // 用「脚下掉落」而不是直接塞背包，是因为珠子在 Medicament.cse 里
    // 「叠放数量 = 1」—— 一格一颗，塞背包会把格子占满，掉落盒更接近原厂。
    //
    //   普通 = 神灵珠 14031..14050（骑灵等级 1，20 级可用，寿命 50 那档）
    //   高级 = 骑灵珠 14051..14150 的第 5 档（骑灵等级 5 = 神骏，70 级可用）
    //          四职业的起点是 14071 / 14096 / 14121 / 14146（职业段 25、档段 5）
    html.push_str("<br>");
    html.push_str("<text color=\"200,200,255\">【坐骑·普通】</text><text>（神灵珠，20 级可用）</text><br>");
    for (id, name) in [(14031u32, "逐日"), (14036, "水云"), (14041, "灵犀"), (14046, "遁血")] {
        html.push_str(&format!(
            "<a href=\"gm:drop {id} 1\">{name}神灵珠</a>　"
        ));
    }
    html.push_str("<br>");
    html.push_str("<text color=\"200,200,255\">【坐骑·高级】</text><text>（骑灵珠·神骏，70 级可用）</text><br>");
    for (id, name) in [(14071u32, "逐日"), (14096, "水云"), (14121, "灵犀"), (14146, "遁血")] {
        html.push_str(&format!(
            "<a href=\"gm:drop {id} 1\">{name}骑灵珠</a>　"
        ));
    }
    html.push_str("<br>");


    // 移动 gap 面板：屏幕上方固定公告位（通道 4，CPromptWnd）每 200ms 刷一条
    // 「跑了多久 / 应走几格 / 服务端插值位置 / 目的地」。
    // 用途是量客户端动画和服务端插值差多少格：跑一段停下，看最后一行数字。
    html.push_str("<text color=\"200,200,255\">【移动 gap 面板】</text><br>");
    html.push_str("<text>跑一段停下，看屏幕上方最后一行：应走几格 vs 实际到哪</text><br>");
    html.push_str("<a href=\"gm:gap on\">打开面板</a>　<a href=\"gm:gap off\">关闭面板</a><br>");
    html.push_str("<br>");
    // 坐骑面板入口：.1 客户端没有独立的坐骑窗口模块（既没有 VehicalClient.dll，
    // 全部 DLL/EXE 也搜不到 Vehical 字符串，只有 ThingClient 的 CActorPart_Ride 负责画模型），
    // 所以用已经跑通的交互 HTML 窗口承载，不改客户端。
    html.push_str("<text color=\"200,200,255\">【坐骑】</text><br>");
    html.push_str("<a href=\"gm:ride\">打开骑乘灵兽面板</a><br>");
    html.push_str("<br>");
    html.push_str("<a href=\"gm:close\" closewindow=\"1\">关闭</a>");
    html.push_str("</div>");
    encode_gbk(&html)
}

/// 生成坐骑面板的 HTML（已转成 GBK 字节）。
///
/// 为什么不用客户端自带的坐骑窗口：.1 客户端里没有载具模块。
/// 证据（2026-12-09 实测）：
/// - 客户端根目录 40 个 DLL/EXE 里没有 VehicalClient.dll；
/// - 逐个文件搜 Vehical / VEHICAL 字符串，全部 0 命中；
/// - 只有 ThingClient.dll 有 CActorPart_Ride / CHeroPart_Ride / CHorse，
///   负责把坐骑模型挂到人物身上，没有任何管理界面。
///
/// 2009 版源码里 WND_VEHICAL_MAIN = 811 那套（K 键 / 载具道具子类 31~40）
/// 在 .1 客户端里不存在，按 K 没反应就是这么来的 —— 源码只是 2009 那一代的参考，
/// 不是 .1 客户端的权威。用户要的面板改由服务端下发 HTML 承载，不改客户端。
pub(crate) fn build_ride_panel_html(
    state: &Arc<AppState>,
    actor_id: i32,
    last_result: &str,
) -> Vec<u8> {
    let mut html = String::new();
    html.push_str("<div width=\"600\" height=\"560\" left=\"120\" top=\"60\">");
    html.push_str("<text color=\"255,255,0\">骑乘灵兽</text><br>");
    if !last_result.is_empty() {
        html.push_str("<text color=\"128,255,128\">");
        html.push_str(&escape_html(last_result));
        html.push_str("</text><br>");
    } else {
        html.push_str("<text>服务端算好全部数值，这里只负责显示</text><br>");
    }
    html.push_str("<br>");

    // 读库里的坐骑记录。读不到就当没有 —— 和 ride_up 的判据保持一致。
    let mount = state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount::load(&database, actor_id).ok().flatten());

    let Some(record) = mount else {
        html.push_str("<text color=\"255,180,120\">你还没有骑乘灵兽。</text><br>");
        html.push_str("<text>先用一颗职业对应的灵珠解封一只，再用灵笛召唤。</text><br>");
        html.push_str("<br>");
        html.push_str("<text color=\"200,200,255\">【神灵珠·20 级】</text><br>");
        for (id, name) in [(14031u32, "逐日"), (14036, "水云"), (14041, "灵犀"), (14046, "遁血")] {
            html.push_str(&format!("<a href=\"gm:drop {id} 1\">{name}神灵珠</a>　"));
        }
        html.push_str("<br>");
        html.push_str("<text color=\"200,200,255\">【骑灵珠·神骏·70 级】</text><br>");
        for (id, name) in [(14071u32, "逐日"), (14096, "水云"), (14121, "灵犀"), (14146, "遁血")] {
            html.push_str(&format!("<a href=\"gm:drop {id} 1\">{name}骑灵珠</a>　"));
        }
        html.push_str("<br><br>");
        html.push_str("<a href=\"gm:ride\">刷新</a>　");
        html.push_str("<a href=\"gm:panel\">返回 GM 面板</a>　");
        html.push_str("<a href=\"gm:close\" closewindow=\"1\">关闭</a>");
        html.push_str("</div>");
        return encode_gbk(&html);
    };

    // 有坐骑：把记录里的每一项都摆出来。面板上有、服务端就算过 ——
    // 这是项目铁律（AGENTS.md 0.1 第 4 条）。
    let occupation = super::ride::occupation_name(record.occupation);
    let beast = super::ride::beast_name(record.occupation);
    let level_name = super::ride::ride_level_name(record.ride_level);

    html.push_str(&format!(
        "<text color=\"255,215,0\">{}{}兽之灵</text><br>",
        level_name, beast
    ));
    html.push_str(&format!(
        "<text>职业归属：{occupation}　骑灵等级：{level_name}（{}）</text><br>",
        record.ride_level
    ));
    html.push_str(&format!("<text>剩余寿命：{}</text><br>", record.lifespan));
    html.push_str(&format!("<text>饱食度：{}/100</text><br>", record.hunger));
    html.push_str(&format!("<text>经验：{}</text><br>", record.exp));
    html.push_str(&format!("<text>亲密度：{}</text><br>", record.intimacy));
    if record.skills.is_empty() {
        html.push_str("<text>已领悟技能：暂无</text><br>");
    } else {
        let skills = String::from_utf8_lossy(&record.skills).into_owned();
        html.push_str(&format!("<text>已领悟技能：{}</text><br>", escape_html(&skills)));
    }
    if let Some(spec) = super::ride::parse_orb(record.orb_template) {
        html.push_str(&format!(
            "<text>解封用的灵珠：{}{}灵珠（模板 {}）</text><br>",
            super::ride::ride_level_name(spec.ride_level),
            super::ride::beast_name(spec.occupation),
            record.orb_template
        ));
    }
    html.push_str("<br>");
    html.push_str("<text color=\"200,200,255\">【操作】</text><br>");
    html.push_str("<a href=\"gm:rideup\">骑上灵兽</a>　");
    html.push_str("<a href=\"gm:ridedown\">下坐骑</a><br>");
    html.push_str("<br>");
    html.push_str("<a href=\"gm:ride\">刷新</a>　");
    html.push_str("<a href=\"gm:panel\">返回 GM 面板</a>　");
    html.push_str("<a href=\"gm:close\" closewindow=\"1\">关闭</a>");
    html.push_str("</div>");
    encode_gbk(&html)
}

/// 处理客户端在交互窗口里点的一条链接。
///
/// 返回值只用于日志；窗口刷新靠 `send_interact_html`。
/// 从 0x1038 上行 body 解出 (uid_low, uid_high)。
///
/// 伪服 `hx2server/interaction.py:31` 的判据：`len(body) != 14` 直接拒 ——
/// 整包 14 = 6 头 + 8 body，所以到这一层 body 正好 8 字节。
pub(crate) fn parse_meet_uids(payload: &[u8]) -> Option<(u32, u32)> {
    if payload.len() < 8 {
        return None;
    }
    Some((
        u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]),
        u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]),
    ))
}

/// 客户端右键点了 NPC：校验距离后把 GM 面板推过去。
///
/// 为什么不自己造「NPC 专属对话」：用户 m17306 要的是「先做一个 NPC 提供 GM 功能，
/// 这样就能在游戏里操作各种东西」——面板本身就是那个功能窗口，NPC 只是入口。
///
/// 距离上限 16 格取自伪服 `authorize_npc_meet`（真机验证过的口径）。
/// `uid_high != 0` 直接拒也是伪服的判据（`hx2_protocol_probe.py:2714`）。
pub(crate) fn handle_npc_meet(
    world: &hx2_world::World,
    config: &hx2_config::Config,
    peer: &str,
    actor_id: i32,
    // 仓库窗口右下角「文钱 xxx 文」显示的金额。客户端只认 cmd 0 里这一个数，
    // 传 0 就是「钱没了」—— 2026-12-02 用户重开仓库看到的正是这个。
    ware_money: u32,
    // 仓库等级 = 窗口总页数（客户端 5 个容器控件，第 N 页显示第 N 个容器）。
    depot_level: u32,
    payload: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<Option<OpenInteraction>> {
    let Some((uid_low, uid_high)) = parse_meet_uids(payload) else {
        println!("[{peer}]   点 NPC 包体不足 8 字节 {}，忽略", payload.len());
        return Ok(None);
    };
    if uid_high != 0 {
        println!("[{peer}]   点 NPC uid_high={uid_high:08X} 非 0，忽略（伪服口径）");
        return Ok(None);
    }
    let target = hx2_world::ThingId(uid_low as i64);
    let npc = world
        .all_things()
        .find(|thing| thing.id == target && thing.monster.as_ref().is_some_and(|m| m.is_npc));
    let Some(npc) = npc else {
        println!("[{peer}]   点 NPC uid={uid_low:08X} 世界里没有这个 NPC，忽略");
        return Ok(None);
    };
    // 用「画面上」的位置，不用 Thing::tile（那是移动目的地）。
    // 服务端收到移动包会立刻挪到终点，客户端要一格格走过去；
    // 用终点判断距离会「数据里到了、画面没到」—— 用户 2026-11-28 实测。
    let actor_tile = world.current_tile(hx2_world::ThingId(actor_id as i64));
    // 找不到玩家实体时必须拒绝，不能「查不到就放行」—— 2026-11-27 用户实测
    // 「我离得很远，左键点 NPC 周围就弹窗了」，就是这条静默放行造成的。
    let Some(tile) = actor_tile else {
        println!("[{peer}]   点 NPC uid={uid_low:08X} 但世界里找不到角色 {actor_id}，拒绝");
        return Ok(None);
    };
    let dx = (tile.x as i32 - npc.tile.x as i32).abs();
    let dy = (tile.y as i32 - npc.tile.y as i32).abs();
    // 圆形范围：用户 2026-11-28 明确要求「以 NPC 为中心的四格圆」，不是方形。
    // 用平方比较，避免开方。
    if dx * dx + dy * dy > NPC_TALK_RANGE * NPC_TALK_RANGE {
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} 超过 {NPC_TALK_RANGE} 格，忽略"
        );
        return Ok(None);
    }
    // 商人 NPC 和 GM 面板解耦：先在商店表里查这个 NPC 是不是商人。
    // 是 ⇒ 发商店包（客户端原生窗口）；不是 ⇒ 仍然发 GM 面板。
    // 用户 2026-11-28：「先把 GM 窗口和商人 NPC 解耦」。
    //
    // 两级匹配（NpcID 与刷怪表 template_id 不是一套编号，见 hx2-config/src/shop.rs）：
    // 先 (同图 + NpcID == template_id)，再 (同图 + 名字相同)。
    let template_id = npc
        .monster
        .as_ref()
        .map(|monster| monster.template_id)
        .unwrap_or(0);
    let npc_name = super::shop::decode_thing_name(&npc.name);
    if let Some(entry) = config.shop.find(npc.map_id, template_id, &npc_name) {
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 商人「{}」（NpcID={}，{} 件货），打开商店",
            entry.name,
            entry.npc_id,
            entry.goods.len()
        );
        // A/B = 容器 ID / 容器容量（2026-12-02 定案，证据见 session/shop.rs 模块头）。
        // 之前发 (NPC uid, 0) 是错的：客户端用 B 当容量建容器，0 格时
        // CContainer::OnUpdate 会把所有记录按「slot 越界」整批丢弃，格子永远空。
        super::shop::send_shop_open(
            peer,
            actor_id,
            entry,
            uid_low,
            uid_high,
            super::shop::SHOP_CONTAINER_ID,
            super::shop::SHOP_GRID_CAPACITY,
            writer,
        )?;
        // 开窗包之后立刻铺货：物品上下文先到、容器记录后到，客户端才建得出物件。
        let goods_uid_high = super::container::goods_uid_high(npc.map_id);
        super::shop::send_shop_goods(
            config,
            peer,
            writer,
            entry,
            goods_uid_high,
            super::shop::SHOP_CONTAINER_ID,
            super::shop::SHOP_GRID_CAPACITY,
        )?;
        return Ok(Some(OpenInteraction::Shop));
    }

    // 仓库 NPC：模板 id 命中，或名字里带「仓库」。
    //
    // 模板表（monster.cse）：6000010/6000011/6000012/6000013 是「仓库掌柜」（18 个刷点），
    // 10044 是「仓库掌柜巨酣」、10242 是「仓库建造师」。名字兜底是因为刷怪表按 GBK 名字
    // 查表，模板 id 万一被改过也不会掉回 GM 面板。
    if DEPOT_NPC_TEMPLATES.contains(&template_id) || npc_name.contains("仓库") {
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 仓库「{npc_name}」（模板 {template_id}），打开个人仓库"
        );
        // 页数 = 仓库等级（actor_depot_settings 表，默认 1，升级按钮走 cmd 3）。
        //
        // 目标坐标必须是【NPC 自己的格子坐标】：
        //   定时器 sub_1000A1B0 每秒调 sub_1002F700(x, y) 去 world+0x260（场景对象管理器）
        //   按格子查对象，只接受 type 1/2；玩家自己不在那张表里，传玩家坐标同样查不到。
        //   查到 NPC 之后它才用 dx²+dy² >= 100 判断玩家有没有走远 —— 这正是原厂设计。
        // 【二分实验】目标坐标先发玩家自己的格子：
        //   cmd 5 若真的被执行，定时器就能按这组坐标查到玩家（type 1）→ 距离 0 → 窗口不关；
        //   若窗口照样一秒关，说明 cmd 5 根本没进 CDepot_C+8/+12，得回头查分发器。
send_depot_open(
            peer,
            actor_id,
            uid_low,
            uid_high,
            depot_level.clamp(1, DEPOT_MAX_LEVEL),
            ware_money,
            writer,
        )?;
        return Ok(Some(OpenInteraction::Depot));
    }
    println!("[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy}，打开 GM 面板");
    let html = build_gm_panel_html("");
    send_interact_html(peer, &html, writer)?;
    Ok(None)
}

pub(crate) fn handle_client_reply(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    thing_id: Option<ThingId>,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(reply) = parse_client_reply(body) else {
        println!("[{peer}]   交互窗口上行太短（{} 字节），丢弃", body.len());
        return Ok(());
    };
    if reply.subtype != INTERACT_SUBTYPE_HTML {
        println!(
            "[{peer}]   交互窗口上行子类型 {} 暂不处理（payload {} 字节）",
            reply.subtype,
            reply.payload.len()
        );
        return Ok(());
    }

    let command = payload_to_command(reply.payload);
    println!("[{peer}]   交互窗口点击 → {command:?}");

    let verb_and_args = command.strip_prefix("gm:").unwrap_or(&command).trim();
    if verb_and_args == "close" {
        // 客户端 `<a closewindow="1">` 自己关窗，这里什么都不用发。
        println!("[{peer}]   交互窗口：客户端自己关闭");
        return Ok(());
    }

    // 坐骑面板：打开 / 刷新 / 上骑 / 下骑，全部复用这一个 HTML 窗口。
    if matches!(verb_and_args, "ride" | "rideup" | "ridedown") {
        let result_text = match (verb_and_args, thing_id) {
            ("rideup", Some(thing)) => {
                match super::ride::ride_up(
                    state,
                    world_state,
                    peer,
                    thing,
                    actor_id as u32,
                    writer,
                ) {
                    Ok(riding) => format!(
                        "已骑上灵兽（外观组 {}，移速档 {}）",
                        riding.appearance_group,
                        super::ride::RIDE_SPEED_LEVEL
                    ),
                    Err(error) => format!("上骑失败：{error}"),
                }
            }
            ("ridedown", Some(thing)) => {
                match super::ride::ride_down(
                    state,
                    world_state,
                    peer,
                    thing,
                    actor_id as u32,
                    writer,
                ) {
                    Ok(()) => "已下坐骑".to_string(),
                    Err(error) => format!("下骑失败：{error}"),
                }
            }
            ("rideup", None) | ("ridedown", None) => "角色还没进世界，稍后再试".to_string(),
            _ => String::new(),
        };
        let html = build_ride_panel_html(state, actor_id, &result_text);
        return send_interact_html(peer, &html, writer);
    }

    // 空命令（或者 gm:panel）就是「刷新一下」。
    let result_text = if verb_and_args.is_empty() || verb_and_args == "panel" {
        String::new()
    } else {
        run_gm_command(state, actor_id, verb_and_args)
    };

    let html = build_gm_panel_html(&result_text);
    send_interact_html(peer, &html, writer)
}

/// 把一条交互窗口命令交给 GM 能力层执行，返回给人看的一句话。
fn run_gm_command(state: &Arc<AppState>, actor_id: i32, text: &str) -> String {
    let parsed = match hx2_gm::parse_request(text, 4096) {
        Ok(Some(request)) => request,
        Ok(None) => return "（空命令）".to_string(),
        Err(error) => return format!("命令解析失败: {error}"),
    };
    let mut args = parsed.args;
    if VERBS_NEEDING_ACTOR.contains(&parsed.verb.as_str()) {
        args.insert(0, actor_id.to_string());
    }
    let request = hx2_gm::Request {
        verb: parsed.verb,
        args,
    };
    let handler = crate::gm_handler::DebugHandler::new(state.clone());
    match hx2_gm::GmHandler::handle(&handler, request) {
        hx2_gm::Reply::Ok(lines) => {
            if lines.is_empty() {
                "完成".to_string()
            } else {
                lines.join(" / ")
            }
        }
        hx2_gm::Reply::Err { code, message } => format!("失败 {code}: {message}"),
    }
}

/// 系统公告 / 活动信息：客户端里那个「右侧从上往下落的图标」。
///
/// 它是 ChatClient 的 `CBulletinContainer` / `CBulletinItem` / `CBulletinWnd` 家族
/// （不在 WndMgr 那 71 个编号窗口里）。`CSysMsgReceiver::OnReceived` 读
/// `[u32 类型][u32 文本长度][GBK 文本]`，类型 4 就是「送进 CBulletinWnd」。
///
/// ChatClient 注册了三个入口：`(4158, 3)`、`(1, 13)`、`(2, 13)`。Controller 分发时
/// 只认 `root < 0x10`（见 `Controller!0x10013AD0`），所以 4158 到不了客户端，
/// 只剩 `(1,13)` / `(2,13)` 两条候选。这里两条都发一次 —— 实测哪条能出图标，
/// 定下来之后删掉另一条。
pub(crate) fn send_sys_notice(
    peer: &str,
    text: &str,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let body = encode_gbk(text);
    // 三条都发：客户端 ChatClient 注册了三个入口（`sub_100046F0` 里三次
    // `vtable[32](sink, root, main, 0, name)`）：`(4158, 3)` 挂的是 CSysMsgReceiver
    // （伪 C `sub_1001CB10`，格式 `[u32 类型][u32 文本长度][GBK 文本]`，类型 4 转 CBulletinWnd），
    // `(1,13)` / `(2,13)` 是另一套。三条一起发，哪条通就哪条通。
    for (root, main) in [(4158u16, 3u16), (1u16, 13u16), (2u16, 13u16)] {
        let mut packet = Vec::with_capacity(12 + body.len());
        packet.extend_from_slice(&root.to_le_bytes());
        packet.extend_from_slice(&main.to_le_bytes());
        // 类型 4 = 转发给 CBulletinWnd（sub_1001C9D0 的 case 4）。
        packet.extend_from_slice(&4u32.to_le_bytes());
        packet.extend_from_slice(&(body.len() as u32).to_le_bytes());
        packet.extend_from_slice(&body);
        super::send_via(writer, &packet)?;
        println!(
            "[{peer}] 场景服 → 系统公告 root={root} main={main} 包长={} 文本={text:?}",
            packet.len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn depot_packet_layout_matches_client_reader() {
        // 两条独立动作包（必须分两次写，客户端按「一次 recv 一条消息」切包）：
        //   包 1 = 14 头 + [u32 cmd=5][u32 x][u32 y]        （先设目标坐标）
        //   包 2 = 14 头 + [u32 cmd=0][56 字节参数]          （再开窗口）
        // 顺序反了就是「OnShow 拿到 0 → 定时器第一 tick 关窗」。
        let set_target = build_depot_set_target_packet(15, 0x0203_000D, 0);
        assert_eq!(
            set_target.len(),
            THING_ACTION_HEAD_LEN + 4 + DEPOT_CMD_SET_TARGET_LEN
        );

        // --- 包 1：CMD_SET_TARGET ---
        assert_eq!(&set_target[..4], &[5, 0, 5, 0], "包 1 root/main");
        assert_eq!(
            u64::from_le_bytes(set_target[4..12].try_into().unwrap()),
            15u64,
            "包 1 uid"
        );
        assert_eq!(
            u16::from_le_bytes(set_target[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "包 1 动作号"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[14..18].try_into().unwrap()),
            DEPOT_CMD_SET_TARGET,
            "包 1 命令号必须是 5"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[18..22].try_into().unwrap()),
            0x0203_000D,
            "包 1 目标 uid 低 32 位"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[22..26].try_into().unwrap()),
            0,
            "包 1 目标 uid 高 32 位"
        );

        // --- 包 2：CMD_VIEW ---
        let packet = build_depot_open_packet(15, 0x0203_000D, 0, 1, 0);
        assert_eq!(
            packet.len(),
            THING_ACTION_HEAD_LEN + 4 + DEPOT_CMD_VIEW_LEN
        );
        assert_eq!(&packet[..4], &[5, 0, 5, 0], "包 2 root/main");
        assert_eq!(
            u64::from_le_bytes(packet[4..12].try_into().unwrap()),
            15u64,
            "包 2 uid"
        );
        assert_eq!(
            u16::from_le_bytes(packet[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "包 2 动作号"
        );
        // 命令号必须是 0（CMD_VIEW），>= 8 客户端直接不分发。
        assert_eq!(
            u32::from_le_bytes(packet[14..18].try_into().unwrap()),
            DEPOT_CMD_VIEW,
            "包 2 命令号"
        );
        let param = &packet[18..];
        assert_eq!(param.len(), DEPOT_CMD_VIEW_LEN);
        // payload[0]/[1] = NPC 的 8 字节 uid（低 32 位在前）
        assert_eq!(
            u32::from_le_bytes(param[0..4].try_into().unwrap()),
            0x0203_000D,
            "NPC uid 低 32 位"
        );
        assert_eq!(
            u32::from_le_bytes(param[4..8].try_into().unwrap()),
            0,
            "NPC uid 高 32 位"
        );
        for index in 0..DEPOT_CONTAINER_COUNT {
            let id_offset = 12 + 8 * index;
            let size_offset = 16 + 8 * index;
            let id = u32::from_le_bytes(param[id_offset..id_offset + 4].try_into().unwrap());
            assert_eq!(id, DEPOT_CONTAINER_ID_BASE + index as u32, "容器 id[{index}]");
            let size =
                u32::from_le_bytes(param[size_offset..size_offset + 4].try_into().unwrap());
            assert_eq!(size, DEPOT_PAGE_SIZE, "容器容量[{index}]");
        }
        assert_eq!(
            u32::from_le_bytes(param[52..56].try_into().unwrap()),
            1,
            "总页数"
        );
        assert_eq!(
            u32::from_le_bytes(param[8..12].try_into().unwrap()),
            0,
            "仓库金钱"
        );
    }

    #[test]
    fn depot_money_reply_layout_matches_client_handler() {
        // 客户端分发器剥掉 cmd 后把长度 +4 再交给 handler，handler 判 len < 8。
        // 所以 body 必须 12 字节（cmd + amount + ware_after），发 8 字节会读越界。
        let reply = build_depot_money_reply(15, DEPOT_CMD_SAVE_MONEY, 10000, 30000);
        assert_eq!(reply.len(), THING_ACTION_HEAD_LEN + 12);
        assert_eq!(&reply[..4], &[5, 0, 5, 0], "root/main");
        assert_eq!(
            u64::from_le_bytes(reply[4..12].try_into().unwrap()),
            15u64,
            "uid"
        );
        assert_eq!(
            u16::from_le_bytes(reply[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "动作号 0x1047"
        );
        assert_eq!(
            u32::from_le_bytes(reply[14..18].try_into().unwrap()),
            DEPOT_CMD_SAVE_MONEY,
            "命令号"
        );
        assert_eq!(
            u32::from_le_bytes(reply[18..22].try_into().unwrap()),
            10000,
            "本次金额"
        );
        assert_eq!(
            u32::from_le_bytes(reply[22..26].try_into().unwrap()),
            30000,
            "仓库剩余"
        );
    }

    #[test]
    fn meet_payload_is_two_dwords() {
        // 伪服 interaction.py:20 的 pack("<HHHII", 5, 5, 0x1038, UID, 0) 去掉 6 字节头就是这 8 字节。
        let payload = [0x01, 0x00, 0x03, 0x02, 0, 0, 0, 0];
        assert_eq!(parse_meet_uids(&payload), Some((0x0203_0001, 0)));
        assert_eq!(parse_meet_uids(&payload[..4]), None);
    }

    #[test]
    fn packet_is_head_then_html_without_uid() {
        let packet = build_interact_html_packet(b"<window/>");
        // 6 字节头 + 正文，头是 root=5 / main=9 / 子类型=0。
        assert_eq!(&packet[..6], &[5, 0, 9, 0, 0, 0]);
        assert_eq!(&packet[6..], b"<window/>");
        assert_eq!(packet.len(), 6 + 9);
    }

    #[test]
    fn parses_reply_head_and_c_string() {
        // 实测原文：00 00 63 6D 64 5F 61 00 = 子类型 0 + "cmd_a" + NUL。
        let body = [0x00, 0x00, b'c', b'm', b'd', b'_', b'a', 0x00];
        let reply = parse_client_reply(&body).expect("8 字节 body 必然能解析");
        assert_eq!(reply.subtype, 0);
        assert_eq!(reply.payload, &[b'c', b'm', b'd', b'_', b'a', 0x00]);
        assert_eq!(payload_to_command(reply.payload), "cmd_a");
    }

    #[test]
    fn payload_to_command_decodes_gbk_href() {
        // 客户端把 href 按 GBK 原样回传：「下方黄字」= CF C2 B7 BD BB C6 D7 D6。
        let body = [
            0x00, 0x00, b'g', b'm', b':', b'n', b'o', b't', b'i', b'c', b'e', b' ', b'3', b' ',
            0xCF, 0xC2, 0xB7, 0xBD, 0xBB, 0xC6, 0xD7, 0xD6, 0x00,
        ];
        let reply = parse_client_reply(&body).expect("body 够长");
        assert_eq!(payload_to_command(reply.payload), "gm:notice 3 下方黄字");
    }

    #[test]
    fn depot_upgrade_prices_follow_the_four_tier_table() {
        // 用户 2026-12-03 定的档位：20 / 200 / 2000 / 5000 金，1 金 = 10000 铜。
        assert_eq!(depot_upgrade_cost(1), 200_000, "1→2 页 20 金");
        assert_eq!(depot_upgrade_cost(2), 2_000_000, "2→3 页 200 金");
        assert_eq!(depot_upgrade_cost(3), 20_000_000, "3→4 页 2000 金");
        assert_eq!(depot_upgrade_cost(4), 50_000_000, "4→5 页 5000 金");
        assert_eq!(depot_upgrade_cost(5), i64::MAX, "满级后没有下一档");
        assert_eq!(
            depot_upgrade_cost(0),
            depot_upgrade_cost(1),
            "等级 0 不该出现，按 1 级算"
        );
    }

    #[test]
    fn depot_page_size_matches_the_world_container() {
        // 开窗包里的容量必须和物品账本里的容器容量一致，否则客户端能放、
        // 服务端装不下（或者反过来）。
        assert_eq!(DEPOT_PAGE_SIZE, hx2_world::WAREHOUSE_PAGE_SLOT_COUNT);
        assert_eq!(DEPOT_PAGE_SIZE, 36, "用户实看一页 6x6 = 36 格");
    }

    #[test]
    fn depot_level_defaults_to_one_and_clamps_to_max() {
        let database = hx2_db::Database::open_in_memory().expect("内存库");
        // 这张表平时由 AppState::new 建，单测不走那条路径，手动补一份。
        database
            .connection()
            .execute_batch(
                "CREATE TABLE actor_depot_settings (
                     actor_id    INTEGER PRIMARY KEY,
                     depot_level INTEGER NOT NULL DEFAULT 1
                 );",
            )
            .expect("建表");
        assert_eq!(depot_level_from(&database, 15), 1, "没记录过就是 1 级");
        database
            .connection()
            .execute(
                "INSERT INTO actor_depot_settings (actor_id, depot_level) VALUES (?1, ?2)",
                (15i64, 3i64),
            )
            .expect("写等级");
        assert_eq!(depot_level_from(&database, 15), 3);
        // 库里被写进越界值（手工改库 / 老数据）时要夹回 1..=DEPOT_MAX_LEVEL，
        // 否则开窗包 param[48] 会发一个客户端容器数对不上的页数。
        database
            .connection()
            .execute("UPDATE actor_depot_settings SET depot_level = 99 WHERE actor_id = 15", [])
            .expect("写越界");
        assert_eq!(depot_level_from(&database, 15), DEPOT_MAX_LEVEL);
        database
            .connection()
            .execute("UPDATE actor_depot_settings SET depot_level = -3 WHERE actor_id = 15", [])
            .expect("写下界");
        assert_eq!(depot_level_from(&database, 15), 1);
    }

    #[test]
    fn panel_html_is_gbk_and_uses_div_container() {
        let html = build_gm_panel_html("");
        // GBK 里 `<` `<` 这些 ASCII 不变，首字节必须是 '<'（客户端硬校验）。
        assert_eq!(html.first().copied(), Some(b'<'));
        let text = String::from_utf8_lossy(&html);
        assert!(text.starts_with("<div "), "外层必须是 div，window 不递归子节点");
        // 中文必须真的变成 GBK 双字节，不能漏成 UTF-8 三字节。
        assert!(!html.windows(3).any(|w| w == [0xE6, 0x8E, 0xA7]));
    }
}