//! 命令分派：把读线程翻译好的 `ClientCommand` 交给对应的业务函数。
//!
//! 这里只做三件事——找到连接、取/存会话状态、调用业务函数。
//! 任何真正的协议解析、数值计算、发包都在各域自己的文件里，
//! 所以读这个文件就能看清「上行有哪些动作、每个动作改了谁的状态」。

use super::world_loop::{Delayed, DelayedAction, CHANGE_MAP_DELAY_MS};
use super::*;

impl WorldLoop {
    pub(crate) fn handle_command(&mut self, command: ClientCommand, now_ms: u64) {
        let Self {
            state,
            world_state,
            sessions,
            delayed,
            ..
        } = self;
        match command {
            ClientCommand::DropGoods {
                connection_id,
                body,
            } => {
                let Some(session) = sessions.get(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.my_actor_id else {
                    return;
                };
                if let Err(error) = drop_goods_to_ground(
                    state,
                    world_state,
                    &session.peer,
                    actor_id as i32,
                    &body,
                    &session.writer,
                ) {
                    println!("[{}]   丢弃物品失败: {error}", session.peer);
                }
            }

            ClientCommand::OpenBox {
                connection_id,
                box_uid,
                subtype,
            } => {
                let Some(session) = sessions.get(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.my_actor_id else {
                    return;
                };
                if let Err(error) = open_drop_chest(
                    state,
                    world_state,
                    &session.peer,
                    actor_id as i32,
                    box_uid,
                    subtype,
                    &session.writer,
                ) {
                    println!("[{}]   点掉落盒处理失败: {error}", session.peer);
                }
            }

            ClientCommand::Damage { actor_id, amount } => {
                let key = i64::from(actor_id);
                let Some(runtime) = world_state.actors.get_mut(&key) else {
                    println!("[GM]   actor {actor_id} 没有运行时状态，扣血跳过");
                    return;
                };
                let left = runtime.take_damage(amount);
                println!("[GM]   actor {actor_id} 扣血 {amount}，剩余 {left}");
            }

            ClientCommand::Drain { actor_id, percent } => {
                let key = i64::from(actor_id);
                let Some(runtime) = world_state.actors.get_mut(&key) else {
                    println!("[GM]   actor {actor_id} 没有运行时状态，扣血蓝跳过");
                    return;
                };
                // 按上限的百分比扣，不按当前值：血满时也要稳定掉一半。
                let hp_loss = (i64::from(runtime.hp_max) * i64::from(percent) / 100) as i32;
                let mp_loss = (i64::from(runtime.mp_max) * i64::from(percent) / 100) as i32;
                let hp_lost = runtime.take_damage(hp_loss);
                let mp_before = runtime.mp;
                runtime.mp = (runtime.mp - mp_loss).max(0);
                let mp_lost = mp_before - runtime.mp;
                let hp_now = runtime.hp;
                let mp_now = runtime.mp;
                let hp_max = runtime.hp_max;
                let mp_max = runtime.mp_max;
                println!(
                    "[GM]   actor {actor_id} 扣上限的 {percent}%：血 -{hp_lost}（{hp_now}/{hp_max}），法 -{mp_lost}（{mp_now}/{mp_max}）"
                );
                let Some((peer, writer)) = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()))
                else {
                    println!("[GM]   actor {actor_id} 不在线，血蓝没有下发");
                    return;
                };
                // 必须主动发：take_damage 只改内存，血条要等下次状态结算才会动。
                let _ = send_via(
                    &writer,
                    &hx2_actor::sync::encode_single_prop(
                        hx2_actor::sync::SYNC_CTRL_TYPE_ACTOR,
                        actor_id as u32,
                        hx2_actor::sync::PROP_HP,
                        hp_now,
                    ),
                );
                let _ = send_via(
                    &writer,
                    &hx2_actor::sync::encode_single_prop(
                        hx2_actor::sync::SYNC_CTRL_TYPE_ACTOR,
                        actor_id as u32,
                        hx2_actor::sync::PROP_MP,
                        mp_now,
                    ),
                );
                println!("[{peer}]   已重发血蓝：{hp_now} / {mp_now}");
            }

            ClientCommand::SetHpCap { actor_id, hp_max } => {
                let key = i64::from(actor_id);
                let Some(runtime) = world_state.actors.get_mut(&key) else {
                    println!("[GM]   actor {actor_id} 没有运行时状态，改上限跳过");
                    return;
                };
                let mp_max = runtime.mp_max;
                runtime.sync_caps(hp_max, mp_max);
                // 当前血设成 10%，用户要的是「血不满」这个验药前提。
                runtime.hp = (hp_max / 10).max(1);
                println!("[GM]   actor {actor_id} 血量上限 {hp_max}，当前 {} ", runtime.hp);
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                if let Some((peer, writer)) = target {
                    let tile = world_state
                        .world
                        .all_things()
                        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
                        .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
                    let walk_style = world_state
                        .move_modes
                        .get(&i64::from(actor_id))
                        .copied()
                        .unwrap_or(WALK_STYLE_WALK);
                    if let Err(error) = send_hero_context(
                        &writer,
                        &peer,
                        actor_id as u32,
                        state,
                        world_state,
                        Some(walk_style),
                        tile,
                        true,
                    ) {
                        println!("[{peer}]   GM 重发主角上下文失败: {error}");
                    }
                }
            }

            ClientCommand::GmNotice { actor_id, text } => {
                // 右侧公告图标链：和 Notice（屏幕中部浮动提示）不是一回事。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过公告");
                    return;
                };
                if let Err(error) = super::interact::send_sys_notice(&peer, &text, &writer) {
                    println!("[{peer}]   公告下发失败: {error}");
                }
            }

            ClientCommand::BuffRush { actor_id, seconds } => {
                let key = i64::from(actor_id);
                let Some((peer, writer)) = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()))
                else {
                    println!("[GM]   actor {actor_id} 不在线，跳过 BUFF 压缩");
                    return;
                };
                let deadline = now_ms.saturating_add(u64::from(seconds) * 1000);
                let Some(list) = world_state.statuses.get_mut(&key) else {
                    println!("[{peer}]   GM 压缩跳过：actor {actor_id} 身上没有生效中的状态");
                    return;
                };
                let count = list.len();
                for status in list.iter_mut() {
                    status.expires_at_ms = deadline;
                    status.low_time_warned = false;
                    if status.sent_to_client {
                        // 重发 ADD：客户端图标上的倒计时按剩余毫秒算，不重发就还显示旧值。
                        let _ = super::item_effect::send_status(
                            &writer,
                            actor_id,
                            status,
                            now_ms,
                            super::item_effect::STATUS_ADD,
                        );
                    }
                }
                println!("[{peer}]   GM 把 actor {actor_id} 的 {count} 条状态剩余压到 {seconds} 秒");
            }

            ClientCommand::Notice {
                actor_id,
                text,
                message_type,
            } => {
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| session.writer.clone());
                let Some(writer) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过浮动提示");
                    return;
                };
                if let Err(error) = super::item_effect::push_notice(&writer, actor_id, &text) {
                    println!("[GM]   浮动提示下发失败（type={message_type}）: {error}");
                }
            }

            ClientCommand::RefreshItems { actor_id } => {
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过物品上下文重发");
                    return;
                };
                let book = load_goods_book(state, actor_id);
                let uid_high = goods_uid_high(current_map_id(state, actor_id));
                let mut sent = 0;
                for container_id in [CONTAINER_EQUIPMENT, CONTAINER_INVENTORY] {
                    let Some(container) = book.container(container_id) else {
                        continue;
                    };
                    for (_place, goods) in container.iter() {
                        let uid_low = goods.uid as u32;
                        if let Err(error) = send_goods_context(
                            &state.config,
                            &writer,
                            uid_low,
                            uid_high,
                            goods,
                        ) {
                            println!("[{peer}]   重发物品上下文失败: {error}");
                            return;
                        }
                        sent += 1;
                    }
                }
                println!("[{peer}]   GM 重发物品上下文 {sent} 件（装备栏 + 背包）");
            }
            ClientCommand::GmDropGoods {
                actor_id,
                goods_id,
                number,
            } => {
                let Some((peer, writer)) = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()))
                else {
                    println!("[GM]   actor {actor_id} 不在线，没法在脚下生成掉落物");
                    return;
                };
                let Some((x, y)) = world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == ThingId(i64::from(actor_id)))
                    .map(|thing| (thing.tile.x, thing.tile.y))
                else {
                    println!("[{peer}]   GM 丢物品：角色不在世界里");
                    return;
                };
                // 一个盒子最多 DROP_CHEST_SLOTS 格。超过就再建一个盒子 ——
                // 客户端窗口 135 固定 4 页 × 6 格，但页数 = 件数/6+1，
                // 件数一多就得翻页，而翻页后第 2 页起的框显示不稳（用户 2026-11-28 实测）。
                // 所以每盒只放一页装得下的量，永远不需要翻页。
                let pile_max = state
                    .config
                    .goods
                    .get(goods_id)
                    .map(|goods| goods.pile_max.max(1))
                    .unwrap_or(1);
                let mut remaining = number.max(1);
                let mut occupied: Vec<(i16, i16)> = world_state
                    .world
                    .all_things()
                    .map(|thing| (thing.tile.x, thing.tile.y))
                    .collect();
                let mut placed_chests = 0;
                while remaining > 0 {
                    let mut items: Vec<DropItem> = Vec::new();
                    while remaining > 0 && items.len() < DROP_CHEST_SLOTS {
                        let take = remaining.min(pile_max);
                        items.push(DropItem {
                            goods_id,
                            number: take,
                            uid_low: 0,
                            uid_high: 0,
                            equip: None,
                        });
                        remaining -= take;
                    }
                    let slot_count = items.len();
                    let mut target = None;
                    'search: for radius in 0..=6i16 {
                        for offset_x in -radius..=radius {
                            for offset_y in -radius..=radius {
                                if offset_x.abs().max(offset_y.abs()) != radius {
                                    continue;
                                }
                                let candidate =
                                    (x.saturating_add(offset_x), y.saturating_add(offset_y));
                                if !occupied.contains(&candidate) {
                                    target = Some(candidate);
                                    break 'search;
                                }
                            }
                        }
                    }
                    let Some(target) = target else {
                        println!("[{peer}]   GM 丢物品：角色周围没空格了，剩 {remaining} 件没放");
                        break;
                    };
                    occupied.push(target);
                    match container::spawn_drop_chest(
                        state,
                        world_state,
                        &peer,
                        actor_id,
                        items,
                        target.0,
                        target.1,
                        &writer,
                    ) {
                        Some(chest_id) => {
                            placed_chests += 1;
                            println!(
                                "[{peer}]   GM 在 ({},{}) 生成掉落箱 #{chest_id:08X}：物品{goods_id} {slot_count} 格",
                                target.0, target.1
                            );
                        }
                        None => {
                            println!("[{peer}]   GM 生成掉落箱失败，剩 {remaining} 件没放");
                            break;
                        }
                    }
                }
                if placed_chests > 1 {
                    println!("[{peer}]   GM 丢物品：共 {placed_chests} 个盒子（每盒最多 {DROP_CHEST_SLOTS} 格）");
                }
            }

            ClientCommand::GmInteract { actor_id, html } => {
                let Some((peer, writer)) = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()))
                else {
                    println!("[GM]   actor {actor_id} 不在线，没法推交互窗口");
                    return;
                };
                if let Err(error) = super::interact::send_interact_html(&peer, &html, &writer) {
                    println!("[{peer}]   GM 交互窗口下发失败: {error}");
                }
            }

            ClientCommand::OpenDepot { actor_id } => {
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，没法开仓库");
                    return;
                };
                // 窗口 168 的定时器每秒拿这 8 字节去 CClientWorld+4 的哈希表按 **uid** 查对象
                // （不是按坐标！2026-12-01 23:10 内存实证：表里 key = (uid_low, uid_high)），
                // 只接受 type 1/2。GM 没有点具体 NPC，就在玩家所在图上找最近的仓库掌柜取它的 uid；
                // 找不到就退回玩家自己的 uid（表里有 key=(actor_id, 0)，定时器距离 0 不会关窗）。
                let player_tile = world_state
                    .world
                    .current_tile(hx2_world::ThingId(actor_id as i64));
                let player_map = world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == hx2_world::ThingId(actor_id as i64))
                    .map(|thing| thing.map_id);
                let nearest_npc_uid = world_state
                    .world
                    .all_things()
                    .filter(|thing| Some(thing.map_id) == player_map)
                    .filter(|thing| {
                        thing
                            .monster
                            .as_ref()
                            .is_some_and(|monster| {
                                super::interact::DEPOT_NPC_TEMPLATES
                                    .contains(&monster.template_id)
                            })
                    })
                    .min_by_key(|thing| {
                        let dx = i32::from(thing.tile.x)
                            - player_tile.map_or(0, |tile| i32::from(tile.x));
                        let dy = i32::from(thing.tile.y)
                            - player_tile.map_or(0, |tile| i32::from(tile.y));
                        dx * dx + dy * dy
                    })
                    .map(|thing| thing.id.0 as u64);
                let target_uid = nearest_npc_uid.unwrap_or(actor_id as u64);
                let uid_low = (target_uid & 0xFFFF_FFFF) as u32;
                let uid_high = (target_uid >> 32) as u32;
                if let Err(error) = super::interact::send_depot_open(
                    &peer, actor_id, uid_low, uid_high, 1, 0, &writer,
                )

                {
                    println!("[{peer}]   GM 仓库窗口下发失败: {error}");
                }
            }

            ClientCommand::OpenShop {
                actor_id,
                npc_uid,
                body_f0,
                body_f1,
                arg_a,
                arg_b,
            } => {
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，没法开商店");
                    return;
                };
                // 0 当「不指定」用：GM 面板的 href 不能省略中间参数，
                // 要单独调 A/B 就得给 npc_uid 占个位。
                let npc_uid = npc_uid.filter(|uid| *uid != 0);
                let map_id = current_map_id(state, actor_id);
                // 不取「第一个 is_npc」，而是「第一个能在 npc_shop.res 里匹配上的」——
                // 地图上第一个 NPC 往往是军需官/训练官，取到它会直接 return，看起来像命令没生效。
                let mut chosen = None;
                for thing in world_state.world.all_things() {
                    if thing.map_id != map_id {
                        continue;
                    }
                    let Some(monster) = thing.monster.as_ref() else {
                        continue;
                    };
                    if !monster.is_npc {
                        continue;
                    }
                    if let Some(uid) = npc_uid {
                        if thing.id.0 as u32 != uid {
                            continue;
                        }
                    }
                    let npc_name = super::shop::decode_thing_name(&thing.name);
                    if let Some(entry) =
                        state.config.shop.find(map_id, monster.template_id, &npc_name)
                    {
                        chosen = Some((thing.id.0 as u32, monster.template_id, npc_name, entry));
                        break;
                    }
                }
                let Some((uid_low, template_id, npc_name, entry)) = chosen else {
                    println!("[GM]   actor {actor_id} 当前图 {map_id} 找不到能在 npc_shop.res 匹配的商人 NPC（npc_uid={npc_uid:?}）");
                    return;
                };
                println!(
                    "[GM]   actor {actor_id} 图 {map_id} 选中商人「{npc_name}」uid={uid_low} 模板={template_id} NpcID={}",
                    entry.npc_id
                );
                // GM 面板的 href 不能省略中间参数，要单独调 A/B 就得给 npc_uid/f0/f1 占位，
                // 所以 0 一律当「不指定」：npc_uid=0 自动挑商人，f0/f1=0 回到真实商人的 uid_low/0。
                // self 哨兵（u32::MAX）仍把 f0/f1 指到玩家自己：OnTimer 用 (f0,f1) 查对象再算距离，
                // 指向自己时距离恒 0，于是「距离 >= 10 关窗」这条支路被排除 —— 只剩「查表没命中」。
                let self_id = actor_id as u32;
                let resolved_f0 = match body_f0 {
                    Some(u32::MAX) => self_id,
                    Some(0) | None => uid_low,
                    Some(value) => value,
                };
                let resolved_f1 = match body_f1 {
                    Some(u32::MAX) => self_id,
                    Some(0) | None => 0,
                    Some(value) => value,
                };
                // A/B = 容器 ID / 容器容量（2026-12-02 定案）。默认值跟真实商人路径一致，
                // 显式传参时仍可任意组合，用来做二分实验。
                let resolved_a = arg_a.unwrap_or(super::shop::SHOP_CONTAINER_ID);
                let resolved_b = arg_b.unwrap_or(super::shop::SHOP_GRID_CAPACITY);
                if let Err(error) = super::shop::send_shop_open(
                    &peer,
                    actor_id,
                    entry,
                    resolved_f0,
                    resolved_f1,
                    resolved_a,
                    resolved_b,
                    &writer,
                ) {
                    println!("[{peer}]   GM 商店窗口下发失败: {error}");
                }
                // 只有按「约定的容器号」开窗时才铺货：显式传 A 的 GM 实验是在试语义，
                // 往那个容器塞货会把实验本身搅乱。
                if resolved_a == super::shop::SHOP_CONTAINER_ID {
                    let goods_uid_high = super::container::goods_uid_high(map_id);
                    if let Err(error) = super::shop::send_shop_goods(
                        &state.config,
                        &peer,
                        &writer,
                        entry,
                        goods_uid_high,
                        resolved_a,
                        resolved_b,
                    ) {
                        println!("[{peer}]   GM 商店货架下发失败: {error}");
                    }
                }
            }
            ClientCommand::InteractReply { connection_id, body } => {
                let Some(session) = sessions.get(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.my_actor_id else {
                    return;
                };
                let peer = session.peer.clone();
                let writer = session.writer.clone();
                let thing_id = session.my_thing;
                if let Err(error) = super::interact::handle_client_reply(
                    state,
                    world_state,
                    &peer,
                    actor_id as i32,
                    thing_id,
                    &body,
                    &writer,
                ) {
                    println!("[{peer}]   交互窗口上行处理失败: {error}");
                }
            }

            ClientCommand::NpcMeet {
                connection_id,
                payload,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.my_actor_id else {
                    return;
                };
                let peer = session.peer.clone();
                let writer = session.writer.clone();
                // 仓库窗口右下角的金额是 cmd 0 里唯一那个数，客户端不会自己去查库。
                // 读失败就退化成 0（窗口照样能开，只是金额显示 0），不阻塞交互。
                let (ware_money, depot_level) = {
                    let database = match state.database.lock() {
                        Ok(database) => database,
                        Err(_) => {
                            println!("[{peer}]   读仓库金额：数据库锁被毒化");
                            return;
                        }
                    };
                    let ware_money = match hx2_db::actor::load(&database, actor_id as i32) {
                        Ok(Some(record)) => record.lWareMoney.max(0) as u32,
                        Ok(None) => 0,
                        Err(error) => {
                            println!("[{peer}]   读仓库金额失败: {error}");
                            0
                        }
                    };
                    // 已持锁，必须用不自己加锁的那个版本（load_depot_level 会再 lock 死锁）。
                    let depot_level =
                        super::interact::depot_level_from(&database, actor_id as i32);
                    (ware_money, depot_level)
                };
                match super::interact::handle_npc_meet(
                    &world_state.world,
                    &state.config,
                    &peer,
                    actor_id as i32,
                    ware_money,
                    depot_level,
                    &payload,
                    &writer,
                ) {
                    Ok(opened) => session.open_interaction = opened,
                    Err(error) => println!("[{peer}]   点 NPC 处理失败: {error}"),
                }
            }

            ClientCommand::Attach {
                connection_id,
                peer,
                stream,
                writer,
                enter_code,
                shutdown,
            } => {
                println!("[{peer}] 场景服接入 connection_id={connection_id}");
                sessions.insert(
                    connection_id,
                    SessionState::new(peer, stream, writer, enter_code, shutdown),
                );
            }

            ClientCommand::Detach { connection_id } => {
                if let Some(session) = sessions.remove(&connection_id) {
                    leave_world(&*state, world_state, &session.peer, session.my_thing);
                }
            }

            ClientCommand::Mac {
                connection_id,
                packet,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                let actor_id = match handle_scene_mac(
                    &session.writer,
                    &session.peer,
                    &packet,
                    session.enter_code,
                ) {
                    Ok(actor_id) => actor_id,
                    Err(error) => {
                        println!("[{}]   MAC 处理失败: {error}", session.peer);
                        return;
                    }
                };
                session.pending_actor_id = actor_id;
                if let Some(actor_id) = actor_id {
                    delayed.push(Delayed {
                        due_ms: now_ms + CHANGE_MAP_DELAY_MS,
                        connection_id,
                        action: DelayedAction::SendChangeMap { actor_id },
                    });
                }
            }

            ClientCommand::Container {
                connection_id,
                body,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                // 客户端关窗口会发 (5,7,6)：交互状态跟着清掉，否则关掉仓库后
                // 右键背包物品还会被当成「存入」。
                if body.len() >= 2 && u16::from_le_bytes([body[0], body[1]]) == 6 {
                    session.open_interaction = None;
                }
                let result = match session.actor_id() {
                    Some(actor_id) => handle_container_request(
                        state,
                        world_state,
                        &session.peer,
                        actor_id as i32,
                        &body,
                        &session.writer,
                    ),
                    None => {
                        println!(
                            "[{}]   容器请求早于角色就绪，丢弃 {} 字节",
                            session.peer,
                            body.len()
                        );
                        Ok(())
                    }
                };
                if let Err(error) = result {
                    println!("[{}]   容器请求处理失败: {error}", session.peer);
                }
            }

            ClientCommand::MapLoaded { connection_id } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.pending_actor_id.take() else {
                    println!("[{}]   MAP_LOADED 早于 MAC，忽略", session.peer);
                    return;
                };
                session.my_actor_id = Some(actor_id);
                match enter_world(
                    state,
                    world_state,
                    &session.peer,
                    actor_id,
                    &session.writer,
                    &mut session.published,
                ) {
                    Ok(thing) => session.my_thing = thing,
                    Err(error) => {
                        println!("[{}]   进世界失败: {error}", session.peer);
                        // enter_world 在实体已经进世界之后还要连发 (5,1)/容器/CLEAN_SHOW，
                        // 任何一步发包失败都会从那里 `?` 返回 Err；不清掉就是别人屏幕上
                        // 永不消失的影子（审查 S2）。对没进过世界的 actor，leave_world
                        // 是幂等 no-op（world.leave 只会回 NotFound）。
                        leave_world(
                            &*state,
                            world_state,
                            &session.peer,
                            Some(ThingId(actor_id as i64)),
                        );
                    }
                }
            }

            ClientCommand::Depot {
                connection_id,
                body,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                // 仓库命令只在进世界之后才有意义：开窗包把目标 uid 写进了客户端
                // CDepot_C+8/+12，那一步必然已经进过世界。
                let Some(actor_id) = session.my_actor_id else {
                    println!(
                        "[{}]   仓库命令早于进世界（{} 字节），丢弃",
                        session.peer,
                        body.len()
                    );
                    return;
                };
                let peer = session.peer.clone();
                let writer = session.writer.clone();
                let changed = match super::interact::handle_depot_request(
                    state,
                    &peer,
                    actor_id as i32,
                    &body,
                    &writer,
                ) {
                    Ok(changed) => changed,
                    Err(error) => {
                        println!("[{peer}]   仓库命令处理失败: {error}");
                        false
                    }
                };
                if changed {
                    // 钱只改了数据库。客户端背包里的数字来自 329 私有上下文的 +0xD9
                    // （selector 1003，见 hx2-proto 的 MONEY_OFFSET），而 SetPropNum
                    // 只写字段不刷 UI —— 所以必须重发整份 329 才会变。
                    // reset_runtime = false：钱变了不该把血蓝按面板满值重置。
                    let tile = world_state
                        .world
                        .all_things()
                        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
                        .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
                    let walk_style = world_state
                        .move_modes
                        .get(&i64::from(actor_id))
                        .copied()
                        .unwrap_or(WALK_STYLE_WALK);
                    if let Err(error) = send_hero_context(
                        &writer,
                        &peer,
                        actor_id,
                        state,
                        world_state,
                        Some(walk_style),
                        tile,
                        false,
                    ) {
                        println!("[{peer}]   仓库改钱后重发主角上下文失败: {error}");
                    } else {
                        println!("[{peer}]   仓库改钱后重发主角上下文（背包金额已刷新）");
                    }
                }
            }

            ClientCommand::Move {
                connection_id,
                packet,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                if let Err(error) = handle_client_move(
                    state,
                    world_state,
                    &session.peer,
                    session.my_thing,
                    session.my_actor_id,
                    &packet,
                    &session.writer,
                    &mut session.published,
                ) {
                    println!("[{}]   移动处理失败: {error}", session.peer);
                }
            }

            ClientCommand::SkillCast {
                connection_id,
                packet,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                if let Err(error) = handle_client_skill(
                    state,
                    world_state,
                    &session.peer,
                    session.my_thing,
                    &packet,
                    &session.writer,
                    &mut session.published,
                ) {
                    println!("[{}]   施法处理失败: {error}", session.peer);
                }
            }

            ClientCommand::MoveMode { connection_id } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                if let Err(error) = handle_move_mode(
                    state,
                    world_state,
                    &session.peer,
                    session.my_thing,
                    session.my_actor_id,
                    &session.writer,
                ) {
                    println!("[{}]   切移动模式失败: {error}", session.peer);
                }
            }

            ClientCommand::PkMode {
                connection_id,
                subtype,
                mode,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                if subtype == 5 {
                    // 只记录不落库：客户端的 PK 模式是纯本地的，构造函数每次
                    // 清零，且没有从服务端接收模式的路径，存了也送不回去。
                    println!(
                        "[{}]   PK 模式 → {}（客户端本地状态，不落库）",
                        session.peer,
                        pk_mode_name(mode)
                    );
                } else if subtype == 3 || subtype == 4 {
                    // 子类型 3/4 是**骑乘系统请求**，不是 PK 查询。
                    //
                    // 依据：旧服务端 hx2stub 3.0 的 2026-10-28 官方服实测 ——
                    // 客户端主动发 C2S 0x103F，sub=03/04 请求骑乘数据、sub=05 是 PK 模式、
                    // sub=06 是喂养；S2C 的响应格式是**回显该 sub + 0x00 0x00**（3 字节 body）。
                    // 不回这一条，客户端的骑乘面板拿不到初始状态。
                    let uid = session.my_thing.map(|id| id.0).unwrap_or(0);
                    let body = [subtype as u8, 0, 0];
                    let mut packet = [0u8; 32];
                    match hx2_proto::wire::encode_thing_action(
                        uid,
                        ACTION_PK_MODE,
                        &body,
                        &mut packet,
                    ) {
                        Ok(length) => {
                            if let Err(error) = session.writer.send(packet[..length].to_vec()) {
                                println!(
                                    "[{}]   0x103F 子类型 {subtype} 回显发送失败: {error}",
                                    session.peer
                                );
                            } else {
                                println!(
                                    "[{}]   0x103F 子类型 {subtype} → 回显 3 字节（骑乘系统请求）",
                                    session.peer
                                );
                            }
                        }
                        Err(error) => {
                            println!("[{}]   0x103F 回显编码失败: {error:?}", session.peer)
                        }
                    }
                } else {
                    println!("[{}]   PK 子类型 {subtype}（未处理）", session.peer);
                }
            }

            ClientCommand::UiSettings {
                connection_id,
                body,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                if body.len() != UI_SETTINGS_BODY_LEN {
                    println!(
                        "[{}]   UI 设置上报长度异常：期望 {UI_SETTINGS_BODY_LEN} 实际 {}",
                        session.peer,
                        body.len()
                    );
                    return;
                }
                if let Some(actor_id) = session.my_actor_id {
                    save_ui_settings(state, actor_id, &body);
                    println!(
                        "[{}]   UI 设置上报 80 字节已保存：显示开关=0x{:02X} 锁定开火=0x{:02X} 自动复活={:02X?}",
                        session.peer,
                        body[70],
                        body[71],
                        &body[72..80]
                    );
                }
            }

            ClientCommand::UseItem {
                connection_id,
                body,
            } => {
                let Some(session) = sessions.get_mut(&connection_id) else {
                    return;
                };
                let Some(actor_id) = session.my_actor_id else {
                    return;
                };
                // 骑乘道具要拿实体 id 当动作头 uid；还没进世界时直接忽略。
                let Some(thing_id) = session.my_thing else {
                    return;
                };
                // 窗口状态上报补丁（2026-12-08 新方案）只报装备栏位（body[21] bit0），
                // 不报仓库位——bit1 恒 0，不能用这里纠正仓库状态，否则仓库开着
                // 也会被当成「已关闭」清掉。仓库状态由服务端自己的开关逻辑维护。
                let interaction = session.open_interaction;
                let peer = session.peer.clone();
                let writer = session.writer.clone();
                if let Err(error) = use_goods_item(
                    state,
                    world_state,
                    &peer,
                    actor_id,
                    thing_id,
                    &body,
                    interaction,
                    &writer,
                ) {
                    println!("[{peer}]   右键使用物品失败: {error}");
                }
            }

            ClientCommand::RefreshHero { actor_id } => {
                // GM 改了等级 / 装备，要立刻让客户端重画面板。
                // 用 `reset_runtime = true`：升等级必须把血蓝拉到新上限，
                // 否则客户端血条会停在旧上限、看起来像掉了一大截血。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过主角上下文重发");
                    return;
                };
                let tile = world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == ThingId(i64::from(actor_id)))
                    .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
                let walk_style = world_state
                    .move_modes
                    .get(&i64::from(actor_id))
                    .copied()
                    .unwrap_or(WALK_STYLE_WALK);
                if let Err(error) = send_hero_context(
                    &writer,
                    &peer,
                    actor_id as u32,
                    state,
                    world_state,
                    Some(walk_style),
                    tile,
                    true,
                ) {
                    println!("[{peer}]   GM 重发主角上下文失败: {error}");
                } else {
                    println!("[{peer}]   GM 重发主角上下文（等级/装备已变）");
                }
            }


            ClientCommand::BrushProp {
                actor_id,
                prop_id,
                value,
            } => {
                let thing_id = ThingId(i64::from(actor_id));
                // ① 先改服务端实体，否则客户端重算动画后跑得飞快、服务端还在按
                //    旧节奏插值（2026-12-03 实测：客户端 4.0s 到、服务端 15.1s 才到）。
                if prop_id == 40 {
                    let level = value.min(8) as u8;
                    match world_state.world.set_speed_level(thing_id, level) {
                        Ok(applied) => println!("[GM]   actor {actor_id} 移速等级 → {applied}"),
                        Err(error) => {
                            println!("[GM]   actor {actor_id} 属性刷新改移速失败: {error:?}");
                        }
                    }
                }
                // ② 再发动作包让客户端重算动画帧（唯一带 sub_10019F20 的通道）。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| session.writer.clone());
                let Some(writer) = target else {
                    println!("[GM]   actor {actor_id} 不在线，属性刷新只改了服务端状态");
                    return;
                };
                if let Err(error) = send_brush_prop(&writer, actor_id, prop_id, value) {
                    println!("[GM]   actor {actor_id} 属性刷新发包失败: {error}");
                } else {
                    println!("[GM]   actor {actor_id} 属性刷新 prop={prop_id} value={value}");
                }
            }

            ClientCommand::SetSpeedLevel { actor_id, level } => {
                // 动态速度的唯一落点：改实体 → 销毁重建 → 重发私有上下文。
                let thing_id = ThingId(i64::from(actor_id));
                let applied = match world_state.world.set_speed_level(thing_id, level) {
                    Ok(applied) => applied,
                    Err(error) => {
                        println!("[GM]   actor {actor_id} 改移速失败: {error:?}");
                        return;
                    }
                };
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，移速只改了服务端状态");
                    return;
                };
                // **不要发 0x1002 销毁包**：主角不是 ThingTable 里的普通实体，
                // 销毁会触发「释放容器 → CActor::OnSetPrivateContext Failed →
                // CreateThing Failed」，客户端把主角拆掉后重建不回来，人物直接消失。
                // 2026-12-02 实测（trace.txt）：主角消失 + 连容器一起释放。
                // 现在只重发 (5,1) 私有上下文，客户端按同一个对象更新字段。
                let tile = world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == thing_id)
                    .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
                let walk_style = world_state
                    .move_modes
                    .get(&i64::from(actor_id))
                    .copied()
                    .unwrap_or(WALK_STYLE_WALK);
                if let Err(error) = send_hero_context(
                    &writer,
                    &peer,
                    actor_id as u32,
                    state,
                    world_state,
                    Some(walk_style),
                    tile,
                    true,
                ) {
                    println!("[{peer}]   改移速后重建上下文失败: {error}");
                } else {
                    println!("[{peer}]   移速等级 → {applied}（{}ms/格，已重建模型）", hx2_world::thing::speed_level_step_ms(applied));
                }
            }
            ClientCommand::RebuildHero { actor_id } => {
                // 改移速等级后客户端不会重算动画帧（`CHero::OnSetPrivateContext` 只
                // memcpy + clamp），所以先发 (5,3) 把模型删掉、再发 (5,1) 重建。
                // 中间会有一帧空白，这是让新速度立刻可见的最小代价。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过模型重建");
                    return;
                };
                // 同样不发 0x1002：主角销毁后客户端重建不回来（见 SetSpeedLevel 的注释）。
                let tile = world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == ThingId(i64::from(actor_id)))
                    .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
                let walk_style = world_state
                    .move_modes
                    .get(&i64::from(actor_id))
                    .copied()
                    .unwrap_or(WALK_STYLE_WALK);
                if let Err(error) = send_hero_context(
                    &writer,
                    &peer,
                    actor_id as u32,
                    state,
                    world_state,
                    Some(walk_style),
                    tile,
                    true,
                ) {
                    println!("[{peer}]   重建主角上下文失败: {error}");
                } else {
                    println!("[{peer}]   GM 重建主角模型（移速等级已改）");
                }
            }

            ClientCommand::Teleport { actor_id, x, y } => {
                // GM 传送：只改 tile 并广播**一个点**，客户端按「校正摆位」（动作 11）
                // 直接摆过去。发两点会走成「从旧位置走过去」，400 格要好几分钟。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| session.peer.clone());
                let Some(peer) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过传送");
                    return;
                };
                let id = ThingId(i64::from(actor_id));
                match world_state.world.teleport(id, POINTS::new(x, y)) {
                    Ok(broadcasts) => {
                        let mut sent = 0usize;
                        for broadcast in broadcasts {
                            let recipients: Vec<i64> =
                                broadcast.recipients.iter().map(|id| id.0).collect();
                            sent += recipients.len();
                            state.registry.send_many(&recipients, &broadcast.packet);
                        }
                        println!("[{peer}]   GM 传送到 ({x},{y})，广播给 {sent} 个实体");
                    }
                    Err(error) => println!("[{peer}]   GM 传送失败: {error:?}"),
                }
            }

            ClientCommand::ToggleGapPanel { actor_id, on } => {
                // 只是往表里塞/删一个 key，真正的推送在 `tick_gap_panels` 里。
                // 插入时把时间戳写成 0，让下一拍立刻推第一条，不用等 200ms。
                let key = i64::from(actor_id);
                if on {
                    world_state.gap_panels.insert(key, 0);
                    println!("[GM]   actor {actor_id} 打开移动 gap 面板");
                } else {
                    world_state.gap_panels.remove(&key);
                    println!("[GM]   actor {actor_id} 关闭移动 gap 面板");
                }
            }

            ClientCommand::WearFromBag {
                actor_id,
                bag_place,
                force,
            } => {
                // 右键穿戴的备用入口：客户端右键装备不发包（实测 0 次 0x1042），
                // 只能由 GM 命令投进来，走的是和右键药水同一个穿装备函数。
                let target = sessions
                    .iter()
                    .find(|(_, session)| session.my_actor_id == Some(actor_id as u32))
                    .map(|(_, session)| (session.peer.clone(), session.writer.clone()));
                let Some((peer, writer)) = target else {
                    println!("[GM]   actor {actor_id} 不在线，跳过穿戴");
                    return;
                };
                if let Err(error) = wear_from_bag_by_place(
                    state,
                    world_state,
                    &peer,
                    actor_id,
                    bag_place,
                    force,
                    &writer,
                ) {
                    println!("[{peer}]   GM 穿戴失败: {error}");
                }
            }

            ClientCommand::Logout {
                connection_id,
                flag,
            } => {
                let Some(session) = sessions.get(&connection_id) else {
                    return;
                };
                let what = if flag == 1 { "返回人物选择" } else { "离开游戏" };
                println!(
                    "[{}]   客户端请求{what}（flag={flag}）→ 开始 {LOGOUT_COUNTDOWN_SECONDS} 秒退出倒计时",
                    session.peer
                );
                if let Some(actor_id) = session.my_actor_id {
                    save_actor_position(&*state, world_state, actor_id);
                }
                // 第一条「您将在 N 秒后退出游戏」也走延时任务（due_ms = now_ms），
                // 这样倒计时只有一个出口，不会出现「立刻发一条 + 延时又发一条」的重复。
                // 不能像以前那样立刻 close_socket：那样倒计时窗一条消息都收不到，
                // 用户看到的就是「点了离开游戏直接掉线、没有倒计时」。
                //
                // **每秒必须重发一条动作 1**：窗口 245 自己没有定时器
                // （`sub_1004E300` 建窗只取子控件 + 设一次初始文本，没有 SetTimer），
                // `sub_1004E410` 也是收一条刷一次文本、不会自己减。
                // 所以「5 4 3 2 1」这个递减完全由服务端驱动：
                // 第 0 秒发 5、第 1 秒发 4 … 第 4 秒发 1，第 5 秒发动作 2、第 6 秒发动作 3。
                // 第一条必须**晚** 500ms：客户端的 (4138,3) 总线注册发生在
                // 它把上行 0x102A 发出去**之后**（sub_10070360 / sub_10074EE0 里
                // 先组包发 4138，再 sub_1006FFA0 / sub_10075270 注册），
                // 服务端如果 0 延迟回第一条，回包会赶在注册完成之前到、被丢掉，
                // 用户看到的就是「窗口弹了但没有数字」。
                const LOGOUT_FIRST_TICK_DELAY_MS: u64 = 500;
                for elapsed in 0..LOGOUT_COUNTDOWN_SECONDS {
                    delayed.push(Delayed {
                        due_ms: now_ms + LOGOUT_FIRST_TICK_DELAY_MS + elapsed as u64 * 1000,
                        connection_id,
                        action: DelayedAction::SendLogoutTick {
                            seconds_left: LOGOUT_COUNTDOWN_SECONDS - elapsed,
                        },
                    });
                }
                let countdown_done_ms = now_ms + LOGOUT_COUNTDOWN_SECONDS as u64 * 1000;
                delayed.push(Delayed {
                    due_ms: countdown_done_ms,
                    connection_id,
                    action: DelayedAction::SendLogoutSaving,
                });
                delayed.push(Delayed {
                    due_ms: countdown_done_ms + 1000,
                    connection_id,
                    action: DelayedAction::SendLogoutQuit {
                        // flag=1 返回人物选择（小退）：只断连接，不发动作 3。
                        // flag=2 离开游戏（大退）：发动作 3，客户端关进程。
                        return_to_select: flag == 1,
                    },
                });
            }
        }
    }
}
