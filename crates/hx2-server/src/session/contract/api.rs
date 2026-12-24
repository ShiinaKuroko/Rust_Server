//! 跨域编排：交互窗口与右键物品的入口，把上行分派到对应的功能域。
//!
//! 域之间不互相调用；需要组合多个域的动作集中在本模块。

use crate::session::infra::payload_to_command;
use crate::session::domain::item::depot::{
    build_depot_gate_html, send_depot_open, DEPOT_MAX_LEVEL, DEPOT_NPC_TEMPLATES,
};
use crate::session::contract::interact::{
    build_gm_panel_html, parse_client_reply, parse_meet_uids, run_gm_command, send_interact_html,
    send_skill_learn_window, INTERACT_SUBTYPE_HTML, INTERACT_SUBTYPE_SKILL_LEARN, NPC_TALK_RANGE,
};
use crate::session::session_state::{OpenInteraction, OpenShop};
use crate::session::world_state::WorldState;
use crate::session::AppState;
use hx2_world::ThingId;
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

/// 处理客户端点 NPC（`(5,6) MEET_MONSTER`）上行：距离校验 + 开窗口。
///
/// 距离上限用 `contract::interact::NPC_TALK_RANGE`（4 格）：伪服曾是 16 格（半个屏幕），
/// 用户明确要求统一成 4，口径与理由见那里的文档。
/// `uid_high != 0` 直接拒的判据来自伪服 `hx2_protocol_probe.py:2714`。
pub(crate) fn npc_meet(
    state: &Arc<AppState>,
    world: &hx2_world::World,
    config: &hx2_config::Config,
    peer: &str,
    actor_id: i32,
    actor_level: u32,
    // 仓库窗口右下角「文钱 xxx 文」显示的金额。客户端只认 cmd 0 里这一个数，
    // 传 0 就是「钱没了」—— 2026-12-02 用户重开仓库看到的正是这个。
    ware_money: u32,
    // 仓库等级 = 窗口总页数（None 表示尚未开通，需先走掌柜对话窗）。
    depot_level: Option<u32>,
    payload: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<(Option<OpenInteraction>, Option<OpenShop>)> {
    let Some((uid_low, uid_high)) = parse_meet_uids(payload) else {
        println!("[{peer}]   点 NPC 包体不足 8 字节 {}，忽略", payload.len());
        return Ok((None, None));
    };
    if uid_high != 0 {
        println!("[{peer}]   点 NPC uid_high={uid_high:08X} 非 0，忽略（伪服口径）");
        return Ok((None, None));
    }
    let target = hx2_world::ThingId(uid_low as i64);
    let npc = world
        .all_things()
        .find(|thing| thing.id == target && thing.monster.as_ref().is_some_and(|m| m.is_npc));
    let Some(npc) = npc else {
        println!("[{peer}]   点 NPC uid={uid_low:08X} 世界里没有这个 NPC，忽略");
        return Ok((None, None));
    };
    // 用「画面上」的位置，不用 Thing::tile（那是移动目的地）。
    // 服务端收到移动包会立刻挪到终点，客户端要一格格走过去；
    // 用终点判断距离会「数据里到了、画面没到」—— 用户 2026-11-28 实测。
    let actor_tile = world.current_tile(hx2_world::ThingId(actor_id as i64));
    // 找不到玩家实体时必须拒绝，不能「查不到就放行」—— 2026-11-27 用户实测
    // 「我离得很远，左键点 NPC 周围就弹窗了」，就是这条静默放行造成的。
    let Some(tile) = actor_tile else {
        println!("[{peer}]   点 NPC uid={uid_low:08X} 但世界里找不到角色 {actor_id}，拒绝");
        return Ok((None, None));
    };
    let dx = (tile.x as i32 - npc.tile.x as i32).abs();
    let dy = (tile.y as i32 - npc.tile.y as i32).abs();
    // 圆形范围：用户 2026-11-28 明确要求「以 NPC 为中心的四格圆」，不是方形。
    // 用平方比较，避免开方。
    if dx * dx + dy * dy > NPC_TALK_RANGE * NPC_TALK_RANGE {
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} 超过 {NPC_TALK_RANGE} 格，忽略"
        );
        return Ok((None, None));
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
    let npc_name = crate::session::infra::codec::payload_to_command(&npc.name);
    if let Some(entry) = config.shop.find(npc.map_id, template_id, &npc_name) {
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 商人「{}」（NpcID={}，{} 件货），打开商店",
            entry.name,
            entry.npc_id,
            entry.goods.len()
        );
        // A/B = 容器 ID / 容器容量（2026-12-02 定案，证据见 domain/item/shop/mod.rs 模块头）。
        // 之前发 (NPC uid, 0) 是错的：客户端用 B 当容量建容器，0 格时
        // CContainer::OnUpdate 会把所有记录按「slot 越界」整批丢弃，格子永远空。
        crate::session::domain::item::shop::send_shop_open(
            peer,
            actor_id,
            entry,
            uid_low,
            uid_high,
            crate::session::domain::item::shop::SHOP_CONTAINER_ID,
            crate::session::domain::item::shop::SHOP_GRID_CAPACITY,
            writer,
        )?;
        // 开窗包之后立刻铺货：物品上下文先到、容器记录后到，客户端才建得出物件。
        let goods_uid_high = crate::session::domain::item::goods_uid_high(npc.map_id);
        crate::session::domain::item::shop::send_shop_goods(
            config,
            peer,
            writer,
            entry,
            goods_uid_high,
            crate::session::domain::item::shop::SHOP_CONTAINER_ID,
            crate::session::domain::item::shop::SHOP_GRID_CAPACITY,
        )?;
        let open_shop = OpenShop {
            npc_uid_low: uid_low,
            npc_uid_high: uid_high,
            map_id: npc.map_id,
            entry: entry.clone(),
        };
        return Ok((Some(OpenInteraction::Shop), Some(open_shop)));
    }

    // 仓库 NPC：模板 id 命中，或名字里带「仓库」。
    //
    // 模板表（monster.cse）：6000010/6000011/6000012/6000013 是「仓库掌柜」（18 个刷点），
    // 10044 是「仓库掌柜巨酣」、10242 是「仓库建造师」。名字兜底是因为刷怪表按 GBK 名字
    // 查表，模板 id 万一被改过也不会掉回 GM 面板。
    if DEPOT_NPC_TEMPLATES.contains(&template_id) || npc_name.contains("仓库") {
        let Some(level) = depot_level else {
            println!(
                "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 仓库「{npc_name}」（未开通，角色 {actor_level} 级），弹出掌柜对话窗"
            );
            let html = build_depot_gate_html(state, &npc_name, actor_level, uid_low, uid_high);
            send_interact_html(peer, &npc_name, &html, writer)?;
            return Ok((None, None));
        };
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 仓库「{npc_name}」（模板 {template_id}），打开个人仓库"
        );
        send_depot_open(
            peer,
            actor_id,
            uid_low,
            uid_high,
            level.clamp(1, DEPOT_MAX_LEVEL),
            ware_money,
            writer,
        )?;
        return Ok((Some(OpenInteraction::Depot), None));
    }

    // 技能导师 NPC（北郡一等地图 tpl=10153）：下发原生技能学习面板 (5,9,5)。
    if template_id == crate::session::domain::npc::SKILL_MASTER_TEMPLATE_ID
        || npc_name == crate::session::domain::npc::SKILL_MASTER_NAME
    {
        let job = state
            .database
            .lock()
            .ok()
            .and_then(|database| hx2_db::actor::load(&database, actor_id).ok().flatten())
            .map(|record| record.lCampID as u32)
            .unwrap_or(1);
        let skills = crate::session::domain::skill::job_teachable_skills(state, actor_id, job);
        println!(
            "[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy} → 技能导师「{npc_name}」（模板 {template_id}，职业={job}，可教 {} 个技能），打开原生学习面板",
            skills.len()
        );
        send_skill_learn_window(peer, &npc_name, template_id, 0, &skills, writer)?;
        return Ok((None, None));
    }

    println!("[{peer}]   点 NPC uid={uid_low:08X} 距离 {dx}x{dy}，打开 GM 面板");
    let html = build_gm_panel_html(state, "");
    send_interact_html(peer, &npc_name, &html, writer)?;
    Ok((None, None))
}

/// 客户端在交互窗口里点的一条链接：`gm:` 前缀走坐骑面板或 GM 命令，其余当普通文本。
///
/// 返回值只用于日志；窗口刷新靠 `send_interact_html`。
pub(crate) fn interact_reply(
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
    if reply.subtype == INTERACT_SUBTYPE_SKILL_LEARN {
        let Some(request) = crate::session::domain::skill::parse_skill_study_request(reply.payload)
        else {
            let text = payload_to_command(reply.payload);
            println!(
                "[{peer}]   收到未识别的 (5,9,5) 上行 payload={}B text={text:?}",
                reply.payload.len()
            );
            return Ok(());
        };
        let thing_uid = thing_id.map(|thing| thing.0).unwrap_or(i64::from(actor_id));
        if let Some(outcome) = crate::session::domain::skill::learn_skill(
            state,
            world_state,
            peer,
            actor_id,
            thing_uid,
            request,
            writer,
        )? {
            let skills = crate::session::domain::skill::job_teachable_skills(state, actor_id, outcome.job);
            send_skill_learn_window(peer, "技能导师", outcome.task_id, 0, &skills, writer)?;
        }
        return Ok(());
    }
    if reply.subtype != INTERACT_SUBTYPE_HTML {
        let text = payload_to_command(reply.payload);
        println!(
            "[{peer}]   交互窗口上行子类型 {} 暂不处理（payload {} 字节 text={text:?}）",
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

    // 任务系统页面：`task:` 前缀（列表 / 详情 / 接取 / 交付 / 放弃）。
    if let Some(action) = command.strip_prefix("task:") {
        let action = action.trim();
        let mut parts = action.split_whitespace();
        let op = parts.next().unwrap_or("log");
        let id = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        let now_ms = crate::session::domain::actor::runtime::now_ms();
        return match op {
            "close" => Ok(()),
            "log" => crate::session::domain::task::ui::send_task_log_html(
                state, peer, actor_id, writer,
            ),
            "view" => crate::session::domain::task::ui::send_task_detail_html(
                state, peer, actor_id, id, writer,
            ),
            "accept" => {
                let _ = crate::session::domain::task::accept_task(state, actor_id, id, writer)?;
                crate::session::domain::task::ui::send_task_detail_html(
                    state, peer, actor_id, id, writer,
                )
            }
            "turnin" => {
                let _ = crate::session::domain::task::turn_in_task(
                    state, world_state, peer, actor_id, id, now_ms, writer,
                )?;
                crate::session::domain::task::ui::send_task_log_html(
                    state, peer, actor_id, writer,
                )
            }
            "abandon" => {
                crate::session::domain::task::abandon_task(state, actor_id, id, writer)?;
                crate::session::domain::task::ui::send_task_log_html(
                    state, peer, actor_id, writer,
                )
            }
            _ => crate::session::domain::task::ui::send_task_log_html(
                state, peer, actor_id, writer,
            ),
        };
    }

    // 神魔修验快捷控制台：`shenmo:` 前缀。
    if let Some(action) = command.strip_prefix("shenmo:") {
        let mut parts = action.trim().split_whitespace();
        let op = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("");
        let msg = match op {
            "join" => {
                let side = if arg.eq_ignore_ascii_case("god") || arg == "2" { 2 } else { 1 };
                crate::session::domain::shenmo::join_shenmo(
                    state, world_state, peer, actor_id, side, writer,
                )?
            }
            "exp" => {
                let amt = arg.parse::<u32>().unwrap_or(5000);
                let _ = crate::session::domain::shenmo::add_train_exp(
                    state, world_state, peer, actor_id, amt, writer,
                )?;
                format!("尝试增加修验经验 +{amt}")
            }
            "level" => {
                let lv = arg.parse::<u8>().unwrap_or(20);
                crate::session::domain::shenmo::set_train_level(
                    state, world_state, peer, actor_id, lv, writer,
                )?
            }
            "switch" => crate::session::domain::shenmo::switch_side(
                state, world_state, peer, actor_id, writer,
            )?,
            "reset" => crate::session::domain::shenmo::reset_skill_v2(
                state, peer, actor_id, writer,
            )?,
            "transform" => {
                crate::session::domain::shenmo::cast_shenmo_transform(
                    state,
                    world_state,
                    peer,
                    actor_id,
                    crate::session::domain::actor::runtime::now_ms(),
                    writer,
                )?;
                "已切换神魔变身状态".to_string()
            }
            _ => "未知神魔指令".to_string(),
        };
        let html = build_gm_panel_html(state, &msg);
        return send_interact_html(peer, "GM 控制台", &html, writer);
    }

    // 坐骑面板自己的页面切换：`mount:` 前缀。
    //
    // 三个页面（主页面 / 骑灵技能 / 封印确认）共用一个 460 窗口，靠这些 href 换内容，
    // 不新开窗口 —— 客户端没有「按窗口 ID 动态创建」的通道，只有服务窗口那一套固定
    // 类型（sid 14/43/47/48/51/52），塞不进自定义面板。
    if let Some(action) = command.strip_prefix("mount:") {
        let action = action.trim();
        println!("[{peer}]   坐骑面板 → {action}");

        // 带参数的两个动作：发动技能、清除记录点。
        if let Some(rest) = action.strip_prefix("cast ") {
            let index = rest.trim().parse::<usize>().unwrap_or(usize::MAX);
            let uid = thing_id.map(|thing| thing.0 as u32).unwrap_or(actor_id as u32);
            crate::session::domain::mount::start_cast(
                state, world_state, peer, actor_id, uid, index, writer,
            )?;
            // 不重发技能页：读条已经开始，重绘会让玩家的面板跳一下。
            return Ok(());
        }
        if let Some(rest) = action.strip_prefix("forget ") {
            let slot = rest.trim().parse::<u32>().unwrap_or(u32::MAX);
            let (_, message) =
                crate::session::domain::mount::forget_waypoint(state, actor_id, slot)?;
            let html =
                crate::session::domain::mount::build_waypoints_html(state, actor_id, &message)?;
            return send_interact_html(peer, "灵兽识途", &html, writer);
        }

        return match action {
            // 客户端 <a closewindow="1"> 自己关，服务端不用发任何包。
            "close" => Ok(()),
            "back" => {
                let html = crate::session::domain::mount::build_html(state, actor_id, "");
                send_interact_html(peer, "骑乘灵兽", &html, writer)
            }
            "skills" => {
                let html = crate::session::domain::mount::build_skills_html(state, actor_id);
                send_interact_html(peer, "骑灵技能", &html, writer)
            }
            // 「查看」记录点不是发动技能：不读条、不消耗饥饿度。
            // 真正的传送在 dispatch 层拦 `mount:goto`，那一步才付代价。
            "waypoints" => {
                let html =
                    crate::session::domain::mount::build_waypoints_html(state, actor_id, "")?;
                send_interact_html(peer, "灵兽识途", &html, writer)
            }
            "record" => {
                let (_, message) =
                    crate::session::domain::mount::record_waypoint(state, world_state, actor_id)?;
                let html =
                    crate::session::domain::mount::build_waypoints_html(state, actor_id, &message)?;
                send_interact_html(peer, "灵兽识途", &html, writer)
            }
            "seal" => {
                let html = crate::session::domain::mount::build_seal_confirm_html(state, actor_id);
                send_interact_html(peer, "封印骑灵", &html, writer)
            }
            "guihuagao" => crate::session::domain::mount::confirm_use_guihuagao(
                state,
                world_state,
                peer,
                actor_id,
                writer,
            ),
            "sealconfirm" => {
                // 封印顺序：**先封印，成功了再下马**（用户 2026-12-13 定）。
                //
                // 反过来的话，背包满 / 灵珠模板缺失这类「封印没成」的情况会变成
                // 玩家白白被踢下坐骑 —— 没拿到灵珠还下了马，等于白掉一次骑乘。
                // seal_mount 失败时不碰坐骑记录，所以后面只看 succeeded 决定下不下马。
                //
                // 文案是给玩家看的：不提物品 ID、不提「扣 10」这类实现细节，
                // 只说结果和下一步（用户 2026-12-13 明确要求站在玩家视角）。
                use crate::session::domain::mount::SealOutcome;
                let (message, succeeded) = match crate::session::domain::mount::seal_mount(
                    state, peer, actor_id, writer,
                ) {
                    Ok(SealOutcome::Sealed { lifespan }) => (
                        format!("封印完成。这颗灵珠的寿命是 {lifespan}，已经放进背包。"),
                        true,
                    ),
                    Ok(SealOutcome::Died) => (
                        "灵兽的寿命已经耗尽，它消散了，没有留下灵珠。".to_string(),
                        true,
                    ),
                    Ok(SealOutcome::NoMount) => ("没有可以封印的骑灵。".to_string(), false),
                    Ok(SealOutcome::NoOrbTemplate) => (
                        "封印没有完成：这只骑灵的记录不完整，请找管理员处理。".to_string(),
                        false,
                    ),
                    Ok(SealOutcome::BagFull) => (
                        "背包满了，灵珠放不进去。腾出一格再试一次。".to_string(),
                        false,
                    ),
                    Err(error) => (format!("封印没有完成：{error}"), false),
                };
                // 封印真的成功了（灵珠已进包 / 寿命耗尽消散）才下马。
                //
                // ride_down 负责清骑乘状态、移除状态包（右下角骑灵图像）、
                // 发 0x1060/0x1061 让客户端摘模型、恢复移速、撤兽头图标。
                // 坐骑记录这时已经删掉，不补这一步就是「人在马上但马没了」。
                if succeeded {
                    if let Some(thing) = thing_id {
                        if world_state.mount.riding.contains_key(&thing.0) {
                            crate::session::domain::mount::ride_down(
                                state, world_state, peer, thing, actor_id as u32, writer,
                            )?;
                            println!("[{peer}]   封印成功，自动下马");
                        }
                    }
                }
                let html = crate::session::domain::mount::build_seal_result_html(
                    state, actor_id, &message, succeeded,
                );
                send_interact_html(peer, "封印骑灵", &html, writer)
            }
            // 解除召唤 = 下坐骑；关窗由 href 上的 closewindow="1" 完成。
            "dismiss" => {
                let result_text = match thing_id {
                    Some(thing) => match crate::session::domain::mount::ride_down(
                        state,
                        world_state,
                        peer,
                        thing,
                        actor_id as u32,
                        writer,
                    ) {
                        Ok(()) => "已解除召唤。".to_string(),
                        Err(error) => format!("解除召唤失败：{error}"),
                    },
                    None => "角色还没进世界，稍后再试".to_string(),
                };
                let html = crate::session::domain::mount::build_html(state, actor_id, &result_text);
                send_interact_html(peer, "骑乘灵兽", &html, writer)
            }
            _ => {
                println!("[{peer}]   坐骑面板：未知动作 {action}");
                Ok(())
            }
        };
    }

    // 坐骑面板：打开 / 刷新 / 上骑 / 下骑，全部复用这一个 HTML 窗口。
    if matches!(verb_and_args, "ride" | "rideup" | "ridedown") {
        let result_text = match (verb_and_args, thing_id) {
            ("rideup", Some(thing)) => {
                match crate::session::domain::mount::ride_up(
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
                        crate::session::domain::mount::RIDE_SPEED_LEVEL
                    ),
                    Err(error) => format!("上骑失败：{error}"),
                }
            }
            ("ridedown", Some(thing)) => {
                match crate::session::domain::mount::ride_down(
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
        let html = crate::session::domain::mount::build_html(state, actor_id, &result_text);
        return send_interact_html(peer, "骑乘灵兽", &html, writer);
    }

    // 空命令（或者 gm:panel）就是「刷新一下」。
    let result_text = if verb_and_args.is_empty() || verb_and_args == "panel" {
        String::new()
    } else {
        run_gm_command(state, actor_id, verb_and_args)
    };

    let html = build_gm_panel_html(state, &result_text);
    send_interact_html(peer, "GM 面板", &html, writer)
}
