use super::*;
use crate::session::domain::notice::text::format_money;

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
pub(crate) fn upgrade_depot(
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
        let min_level = depot_upgrade_min_level(level_before);
        if data.level() < min_level {
            return Err(format!("需要达到{min_level}级才能升级仓库"));
        }
        let cost = depot_upgrade_cost(level_before);
        if data.held_money() < cost {
            let cost_text = format_money(cost as u32);
            return Err(format!("升级仓库需要{cost_text}，当前金钱不足"));
        }
        data.add_held_money(-cost, &state.levels);
        let level_after = level_before + 1;
        hx2_db::session_tables::save_depot_level(
            database.connection(),
            actor_id as i64,
            i64::from(level_after),
        )
        .map_err(|error| format!("写仓库等级失败: {error}"))?;
        actor::save(&database, data.record())
            .map_err(|error| format!("写角色失败: {error}"))?;
        Ok((level_after, data.ware_money(), cost))
    })();
    match outcome {
        Err(message) => {
            println!("[{peer}]   仓库升级失败：{message}");
            crate::session::domain::notice::push_notice(writer, actor_id, &message)?;
            Ok(false)
        }
        Ok((level_after, ware_money, cost)) => {
            // npc uid 传 0：cmd 0 的 param[0..8] 客户端读进栈后直接丢弃
            // （sub_1000B510 的 -0x5C/-0x58 只被后面 cmd 5 写的 CDepot_C+8/+12 取代），
            // 真正决定窗口存活的是之前 cmd 5 存进 CDepot_C 的那 8 字节，这里不重发 cmd 5。
            let packet = build_depot_open_packet(actor_id, 0, 0, level_after, ware_money as u32);
            crate::session::infra::send_via(writer, &packet)?;
            let cost_text = format_money(cost as u32);
            let page_cn = depot_page_cn(level_after);
            crate::session::domain::notice::push_notice(
                writer,
                actor_id,
                &format!("仓库已经扩容到第{page_cn}页，消耗：{cost_text}"),
            )?;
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

/// 首次开通个人仓库（第 1 页）：20 级且支付 20 金。
///
/// 返回 `(opened, money_changed)`：
/// - `opened == true` 表示仓库已打开（含已开通的老号），调用方应挂上 `OpenInteraction::Depot`；
/// - `money_changed == true` 表示扣了 20 金，调用方应重发 329 刷新身上金钱。
pub(crate) fn unlock_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    npc_uid_low: u32,
    npc_uid_high: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<(bool, bool)> {
    enum UnlockOutcome {
        AlreadyOpen { level: u32, ware_money: u32 },
        Unlocked { ware_money: u32 },
        Rejected(String),
    }

    let outcome = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(record) = actor::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        else {
            return Ok((false, false));
        };
        let mut data = hx2_actor::ActorData::from_record(record);
        if let Some(level) = depot_level_opt_from(&database, actor_id) {
            UnlockOutcome::AlreadyOpen {
                level,
                ware_money: data.ware_money().max(0) as u32,
            }
        } else if data.level() < DEPOT_OPEN_MIN_ACTOR_LEVEL {
            UnlockOutcome::Rejected(format!(
                "需要达到{DEPOT_OPEN_MIN_ACTOR_LEVEL}级才能开通仓库"
            ))
        } else if data.held_money() < DEPOT_OPEN_COST {
            let cost_text = format_money(DEPOT_OPEN_COST as u32);
            UnlockOutcome::Rejected(format!("开通仓库需要{cost_text}，当前金钱不足"))
        } else {
            data.add_held_money(-DEPOT_OPEN_COST, &state.levels);
            hx2_db::session_tables::save_depot_level(database.connection(), actor_id as i64, 1)
                .map_err(|error| io::Error::other(format!("写仓库开通状态失败: {error}")))?;
            actor::save(&database, data.record())
                .map_err(|error| io::Error::other(format!("写角色失败: {error}")))?;
            UnlockOutcome::Unlocked {
                ware_money: data.ware_money().max(0) as u32,
            }
        }
    };

    match outcome {
        UnlockOutcome::Rejected(message) => {
            println!("[{peer}]   开通仓库被拒：{message}");
            crate::session::domain::notice::push_notice(writer, actor_id, &message)?;
            Ok((false, false))
        }
        UnlockOutcome::AlreadyOpen { level, ware_money } => {
            send_depot_open(peer, actor_id, npc_uid_low, npc_uid_high, level, ware_money, writer)?;
            Ok((true, false))
        }
        UnlockOutcome::Unlocked { ware_money } => {
            let cost_text = format_money(DEPOT_OPEN_COST as u32);
            crate::session::domain::notice::push_notice(
                writer,
                actor_id,
                &format!("仓库已开通，消耗：{cost_text}"),
            )?;
            send_depot_open(peer, actor_id, npc_uid_low, npc_uid_high, 1, ware_money, writer)?;
            println!("[{peer}]   首次开通个人仓库成功，扣除 {cost_text}");
            Ok((true, true))
        }
    }
}

/// 在「身上」和「仓库」之间搬钱，成功后回 cmd 1/2 应答包。
///
/// 整个「读 → 改 → 写」在同一个数据库锁里完成，**锁外才发包**：
/// std 的 `Mutex` 不可重入，持锁期间调任何会再 lock 的函数都会死锁
/// （建号卡死那次就是这么来的，见 `.planning/` 记录）。
pub(crate) fn transfer_depot_money(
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
    crate::session::infra::send_via(writer, &packet)?;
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

