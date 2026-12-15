//! gm 命令处理。

use crate::session::{find_session, session_endpoint};
use crate::session::domain::world::scene_enter::resend_hero_context;
use hx2_world::thing::ThingId;
use crate::session::{POINTS, WorldLoop};
use crate::session::infra::send_via;
use crate::session::domain::item::ground::DROP_CHEST_SLOTS;
use crate::session::domain::item::ground::DropItem;
use crate::session::domain::item::{send_goods_context, goods_uid_high, current_map_id, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book};
use crate::session::domain::actor::send_brush_prop;

impl WorldLoop {
    pub(super) fn cmd_damage(&mut self, actor_id: i32, amount: i32) {
        let Self { state: _, world_state, sessions: _, delayed: _, .. } = self;
        let key = i64::from(actor_id);
        let Some(runtime) = world_state.actors.get_mut(&key) else {
            println!("[GM]   actor {actor_id} 没有运行时状态，扣血跳过");
            return;
        };
        let left = runtime.take_damage(amount);
        println!("[GM]   actor {actor_id} 扣血 {amount}，剩余 {left}");
    }

    pub(super) fn cmd_drain(&mut self, actor_id: i32, percent: u32) {
        let Self { state: _, world_state, sessions, delayed: _, .. } = self;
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
        let Some((peer, writer)) = session_endpoint(sessions, actor_id)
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

    pub(super) fn cmd_set_hp_cap(&mut self, actor_id: i32, hp_max: i32) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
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
        if let Err(error) = resend_hero_context(state, world_state, sessions, actor_id, true) {
            println!("[GM]   actor {actor_id} 重发主角上下文失败: {error}");
        }
    }

    pub(super) fn cmd_gm_notice(&mut self, actor_id: i32, text: String) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        // 右侧公告图标链：和 Notice（屏幕中部浮动提示）不是一回事。
        let target = session_endpoint(sessions, actor_id);
        let Some((peer, writer)) = target else {
            println!("[GM]   actor {actor_id} 不在线，跳过公告");
            return;
        };
        if let Err(error) = crate::session::domain::notice::send_sys_notice(&peer, &text, &writer) {
            println!("[{peer}]   公告下发失败: {error}");
        }
    }

    pub(super) fn cmd_gm_raw(&mut self, actor_id: i32, bytes: Vec<u8>) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        // 调试用：把原始字节原样推给该角色的场景服连接，不做任何加工。
        let target = session_endpoint(sessions, actor_id);
        let Some((peer, writer)) = target else {
            println!("[GM]   actor {actor_id} 不在线，跳过 raw 下发");
            return;
        };
        let preview: String = bytes.iter().take(32).map(|byte| format!("{byte:02X}")).collect();
        println!("[{peer}]   GM raw 下发 {} 字节：{}", bytes.len(), preview);
        if writer.send(bytes).is_err() {
            println!("[{peer}]   GM raw 下发失败：写队列已关闭");
        }
    }

    pub(super) fn cmd_buff_rush(&mut self, actor_id: i32, seconds: u32, now_ms: u64) {
        let Self { state: _, world_state, sessions, delayed: _, .. } = self;
        let key = i64::from(actor_id);
        let Some((peer, writer)) = session_endpoint(sessions, actor_id)
        else {
            println!("[GM]   actor {actor_id} 不在线，跳过 BUFF 压缩");
            return;
        };
        let deadline = now_ms.saturating_add(u64::from(seconds) * 1000);
        let Some(list) = world_state.status.lists.get_mut(&key) else {
            println!("[{peer}]   GM 压缩跳过：actor {actor_id} 身上没有生效中的状态");
            return;
        };
        let count = list.len();
        for status in list.iter_mut() {
            status.expires_at_ms = deadline;
            status.low_time_warned = false;
            if status.sent_to_client {
                // 重发 ADD：客户端图标上的倒计时按剩余毫秒算，不重发就还显示旧值。
                let _ = crate::session::domain::status::send_status(
                    &writer,
                    actor_id,
                    status,
                    now_ms,
                    crate::session::domain::status::STATUS_ADD,
                );
            }
        }
        println!("[{peer}]   GM 把 actor {actor_id} 的 {count} 条状态剩余压到 {seconds} 秒");
    }

    pub(super) fn cmd_notice(&mut self, actor_id: i32, text: String, message_type: i32) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        let target = find_session(sessions, actor_id).map(|session| session.writer.clone());
        let Some(writer) = target else {
            println!("[GM]   actor {actor_id} 不在线，跳过浮动提示");
            return;
        };
        if let Err(error) = crate::session::domain::notice::push_notice(&writer, actor_id, &text) {
            println!("[GM]   浮动提示下发失败（type={message_type}）: {error}");
        }
    }

    pub(super) fn cmd_refresh_items(&mut self, actor_id: i32) {
        let Self { state, world_state: _, sessions, delayed: _, .. } = self;
        let target = session_endpoint(sessions, actor_id);
        let Some((peer, writer)) = target else {
            println!("[GM]   actor {actor_id} 不在线，跳过物品上下文重发");
            return;
        };
        let book = load_goods_book(&state.database, &state.config.goods, actor_id);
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

    pub(super) fn cmd_gm_drop_goods(&mut self, actor_id: i32, goods_id: i32, number: i32) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some((peer, writer)) = session_endpoint(sessions, actor_id)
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
            match crate::session::domain::item::dropchest::spawn_drop_chest(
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

    pub(super) fn cmd_gm_interact(&mut self, actor_id: i32, html: Vec<u8>) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        let Some((peer, writer)) = session_endpoint(sessions, actor_id)
        else {
            println!("[GM]   actor {actor_id} 不在线，没法推交互窗口");
            return;
        };
        if let Err(error) = crate::session::contract::interact::send_interact_html(&peer, "GM 面板", &html, &writer) {
            println!("[{peer}]   GM 交互窗口下发失败: {error}");
        }
    }

    /// 三个 GM 入口（刷新英雄 / 改移速 / 重建模型）的共同动作：重发 (5,1) 私有上下文。
    fn resend_hero(&mut self, actor_id: i32, what: &str) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        match resend_hero_context(state, world_state, sessions, actor_id, true) {
            Ok(()) => println!("[GM]   actor {actor_id} {what}"),
            Err(error) => println!("[GM]   actor {actor_id} {what}失败: {error}"),
        }
    }

    pub(super) fn cmd_refresh_hero(&mut self, actor_id: i32) {
        // GM 改了等级 / 装备，要立刻让客户端重画面板。
        // resend_hero_context 用 `reset_runtime = true`：升等级必须把血蓝拉到新上限，
        // 否则客户端血条会停在旧上限、看起来像掉了一大截血。
        self.resend_hero(actor_id, "重发主角上下文（等级/装备已变）");
    }

    pub(super) fn cmd_set_speed_level(&mut self, actor_id: i32, level: u8) {
        // 动态速度的唯一落点：改实体速度档 → 重发 (5,1) 私有上下文。
        let applied = {
            let Self { world_state, .. } = self;
            match world_state.world.set_speed_level(ThingId(i64::from(actor_id)), level) {
                Ok(applied) => applied,
                Err(error) => {
                    println!("[GM]   actor {actor_id} 改移速失败: {error:?}");
                    return;
                }
            }
        };
        let step_ms = hx2_world::thing::speed_level_step_ms(applied);
        self.resend_hero(actor_id, &format!("移速等级 → {applied}（{step_ms}ms/格，已重发上下文）"));
    }

    pub(super) fn cmd_teleport(&mut self, actor_id: i32, x: i16, y: i16) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        // GM 传送：只改 tile 并广播**一个点**，客户端按「校正摆位」（动作 11）
        // 直接摆过去。发两点会走成「从旧位置走过去」，400 格要好几分钟。
        let target = find_session(sessions, actor_id).map(|session| session.peer.clone());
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

    pub(super) fn cmd_toggle_gap_panel(&mut self, actor_id: i32, on: bool) {
        let Self { state: _, world_state, sessions: _, delayed: _, .. } = self;
        // 只是往表里塞/删一个 key，真正的推送在 `tick_gap_panels` 里。
        // 插入时把时间戳写成 0，让下一拍立刻推第一条，不用等 200ms。
        let key = i64::from(actor_id);
        if on {
            world_state.runtime.gap_panels.insert(key, 0);
            println!("[GM]   actor {actor_id} 打开移动 gap 面板");
        } else {
            world_state.runtime.gap_panels.remove(&key);
            println!("[GM]   actor {actor_id} 关闭移动 gap 面板");
        }
    }

    pub(super) fn cmd_brush_prop(&mut self, actor_id: i32, prop_id: u32, value: u32) {
        let Self { state: _, world_state, sessions, delayed: _, .. } = self;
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
        let target = find_session(sessions, actor_id).map(|session| session.writer.clone());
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

}