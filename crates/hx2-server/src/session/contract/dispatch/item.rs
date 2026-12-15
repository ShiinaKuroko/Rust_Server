//! item 命令处理。

use crate::session::domain::world::scene_enter::resend_hero_context;
use crate::session::session_endpoint;
use crate::session::WorldLoop;
use crate::session::domain::item::current_map_id;
use crate::session::domain::item::dropchest::{drop_goods_to_ground, open_drop_chest};
use crate::session::domain::item::inventory::{use_goods_item, wear_from_bag_by_place};
use crate::session::contract::container;

impl WorldLoop {
    pub(super) fn cmd_drop_goods(&mut self, connection_id: u64, body: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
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

    pub(super) fn cmd_open_box(&mut self, connection_id: u64, box_uid: i64, subtype: u32) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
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

    pub(super) fn cmd_open_depot(&mut self, actor_id: i32) {
        let Self { state: _, world_state, sessions, delayed: _, .. } = self;
        let target = session_endpoint(sessions, actor_id);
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
                        crate::session::domain::item::depot::DEPOT_NPC_TEMPLATES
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
        if let Err(error) = crate::session::domain::item::depot::send_depot_open(
            &peer, actor_id, uid_low, uid_high, 1, 0, &writer,
        )

        {
            println!("[{peer}]   GM 仓库窗口下发失败: {error}");
        }
    }

    pub(super) fn cmd_open_shop(&mut self, actor_id: i32, npc_uid: Option<u32>, body_f0: Option<u32>, body_f1: Option<u32>, arg_a: Option<u32>, arg_b: Option<u32>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let target = session_endpoint(sessions, actor_id);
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
            let npc_name = crate::session::infra::codec::payload_to_command(&thing.name);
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
        let resolved_a = arg_a.unwrap_or(crate::session::domain::item::shop::SHOP_CONTAINER_ID);
        let resolved_b = arg_b.unwrap_or(crate::session::domain::item::shop::SHOP_GRID_CAPACITY);
        if let Err(error) = crate::session::domain::item::shop::send_shop_open(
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
        if resolved_a == crate::session::domain::item::shop::SHOP_CONTAINER_ID {
            let goods_uid_high = crate::session::domain::item::goods_uid_high(map_id);
            if let Err(error) = crate::session::domain::item::shop::send_shop_goods(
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
        let open_shop = crate::session::session_state::OpenShop {
            npc_uid_low: resolved_f0,
            npc_uid_high: resolved_f1,
            map_id,
            entry: entry.clone(),
        };
        if let Some(session) = sessions
            .values_mut()
            .find(|session| session.my_actor_id == Some(actor_id as u32))
        {
            session.open_interaction = Some(crate::session::session_state::OpenInteraction::Shop);
            session.open_shop = Some(open_shop);
        }
    }

    pub(super) fn cmd_container(&mut self, connection_id: u64, body: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        // 客户端关仓库(3..=7)或商店(8)窗口会发 (5,7,6)：清掉交互状态。
        // 不能在关闭装备栏(1)或背包(2)时清掉，否则开着商店/仓库时关掉装备栏会导致右键失效。
        if body.len() >= 6 && u16::from_le_bytes([body[0], body[1]]) == 6 {
            let closed_container = u32::from_le_bytes([body[2], body[3], body[4], body[5]]);
            let depot_first = crate::session::domain::item::depot::DEPOT_CONTAINER_ID_BASE;
            let depot_last = depot_first + crate::session::domain::item::depot::DEPOT_MAX_LEVEL;
            let is_depot = (depot_first..depot_last).contains(&closed_container);
            let is_shop = closed_container == crate::session::domain::item::shop::SHOP_CONTAINER_ID;
            if is_depot || is_shop {
                session.open_interaction = None;
                session.open_shop = None;
            }
        }
        let result = match session.actor_id() {
            Some(actor_id) => container::handle_container_request(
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

    pub(super) fn cmd_depot(&mut self, connection_id: u64, body: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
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
        let changed = match crate::session::domain::item::depot::handle_depot_request(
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
            match resend_hero_context(state, world_state, sessions, actor_id as i32, false) {
                Ok(()) => println!("[{peer}]   仓库改钱后重发主角上下文（背包金额已刷新）"),
                Err(error) => println!("[{peer}]   仓库改钱后重发主角上下文失败: {error}"),
            }
        }
    }

    pub(super) fn cmd_use_item(&mut self, connection_id: u64, body: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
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
        // 窗口状态上报补丁：
        // - body[16] 低 7 位为 0xA4 时有效，bit0 = 装备栏(125)可见；
        // - body[20] = 商店窗口(166)可见（1=可见，0=已关闭）。
        // 原版客户端关闭商店窗口时不发 CONTAINER_SUB_CLOSE(8)，若服务端仍残留
        // OpenInteraction::Shop，需在此按客户端实时上报清掉，避免关窗后右键误卖。
        let reports_panel_state = body.len() >= 22
            && body[16] & 0xFE == crate::session::domain::item::QUICK_PANEL_REPORT_MARK & 0xFE;
        let reported_container = if body.len() >= 12 {
            u32::from_le_bytes([body[8], body[9], body[10], body[11]])
        } else {
            0
        };
        if reports_panel_state
            && reported_container == crate::session::domain::item::CONTAINER_INVENTORY
            && session.open_interaction == Some(crate::session::session_state::OpenInteraction::Shop)
            && body[20] == 0
        {
            println!(
                "[{}]   客户端上报商店窗口已关闭（body[20]=0），清理残留商店状态",
                session.peer
            );
            session.open_interaction = None;
            session.open_shop = None;
        }
        let interaction = session.open_interaction;
        let open_shop = session.open_shop.clone();
        let peer = session.peer.clone();
        let writer = session.writer.clone();
        match crate::session::contract::container::try_quick_interaction(
            state,
            world_state,
            &peer,
            actor_id,
            &body,
            interaction,
            open_shop.as_ref(),
            &writer,
        ) {
            Ok(crate::session::contract::container::QuickOutcome::Handled { money_changed }) => {
                if money_changed {
                    if let Err(error) = resend_hero_context(
                        state,
                        world_state,
                        sessions,
                        actor_id as i32,
                        false,
                    ) {
                        println!("[{peer}]   右键出售后刷新主角上下文失败: {error}");
                    }
                }
                return;
            }
            Ok(crate::session::contract::container::QuickOutcome::NotHandled) => {}
            Err(error) => {
                println!("[{peer}]   快速交互失败: {error}");
                return;
            }
        }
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

    pub(super) fn cmd_wear_from_bag(&mut self, actor_id: i32, bag_place: i32, force: bool) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        // 右键穿戴的备用入口：客户端右键装备不发包（实测 0 次 0x1042），
        // 只能由 GM 命令投进来，走的是和右键药水同一个穿装备函数。
        let target = session_endpoint(sessions, actor_id);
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

}
