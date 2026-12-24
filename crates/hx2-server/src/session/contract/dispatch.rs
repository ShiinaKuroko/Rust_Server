//! 命令分派：把读线程翻译好的 `ClientCommand` 交给对应的域处理器。
//!
//! 分派表只做「变体 → 方法」的映射；具体实现按域拆在 `dispatch/` 下
//! （gm / item / world / interact / link），每个方法自己解构 `WorldLoop` 取状态。

mod gm;
mod interact;
mod item;
mod link;
mod shop;
mod world;

use crate::session::{ClientCommand, WorldLoop};

impl WorldLoop {
    pub(crate) fn handle_command(&mut self, command: ClientCommand, now_ms: u64) {
        match command {
            // ── gm：调试与管理命令 ──
            ClientCommand::Damage { actor_id, amount } => self.cmd_damage(actor_id, amount),
            ClientCommand::Drain { actor_id, percent } => self.cmd_drain(actor_id, percent),
            ClientCommand::SetHpCap { actor_id, hp_max } => self.cmd_set_hp_cap(actor_id, hp_max),
            ClientCommand::GmNotice { actor_id, text } => self.cmd_gm_notice(actor_id, text),
            ClientCommand::GmRaw { actor_id, bytes } => self.cmd_gm_raw(actor_id, bytes),
            ClientCommand::BuffRush { actor_id, seconds } => self.cmd_buff_rush(actor_id, seconds, now_ms),
            ClientCommand::Notice { actor_id, text, message_type } => self.cmd_notice(actor_id, text, message_type),
            ClientCommand::RefreshItems { actor_id } => self.cmd_refresh_items(actor_id),
            ClientCommand::GmDropGoods { actor_id, goods_id, number } => self.cmd_gm_drop_goods(actor_id, goods_id, number),
            ClientCommand::GmInteract { actor_id, html } => self.cmd_gm_interact(actor_id, html),
            ClientCommand::RefreshHero { actor_id } => self.cmd_refresh_hero(actor_id),
            ClientCommand::BrushProp { actor_id, prop_id, value } => self.cmd_brush_prop(actor_id, prop_id, value),
            ClientCommand::SetSpeedLevel { actor_id, level } => self.cmd_set_speed_level(actor_id, level),
            ClientCommand::Teleport { actor_id, x, y } => self.cmd_teleport(actor_id, x, y),
            ClientCommand::ToggleGapPanel { actor_id, on } => self.cmd_toggle_gap_panel(actor_id, on),

            // ── item：背包、容器、仓库、商店、地面掉落 ──
            ClientCommand::DropGoods { connection_id, body } => self.cmd_drop_goods(connection_id, body),
            ClientCommand::OpenBox { connection_id, box_uid, subtype } => self.cmd_open_box(connection_id, box_uid, subtype),
            ClientCommand::Container { connection_id, body } => self.cmd_container(connection_id, body),
            ClientCommand::Depot { connection_id, body } => self.cmd_depot(connection_id, body),
            ClientCommand::UseItem { connection_id, body } => self.cmd_use_item(connection_id, body),
            ClientCommand::OpenDepot { actor_id } => self.cmd_open_depot(actor_id),
            ClientCommand::OpenShop { actor_id, npc_uid, body_f0, body_f1, arg_a, arg_b } => self.cmd_open_shop(actor_id, npc_uid, body_f0, body_f1, arg_a, arg_b),
            ClientCommand::ShopTrade { connection_id, packet } => self.cmd_shop_trade(connection_id, packet),
            ClientCommand::WearFromBag { actor_id, bag_place, force } => self.cmd_wear_from_bag(actor_id, bag_place, force),

            // ── world：进图、移动、技能、聊天、UI 设置 ──
            ClientCommand::Mac { connection_id, packet } => self.cmd_mac(connection_id, packet, now_ms),
            ClientCommand::MapLoaded { connection_id } => self.cmd_map_loaded(connection_id),
            ClientCommand::Move { connection_id, packet } => self.cmd_move(connection_id, packet),
            ClientCommand::SkillCast { connection_id, packet } => self.cmd_skill_cast(connection_id, packet),
            ClientCommand::SkillV2Study { connection_id, skill_v2_id } => self.cmd_skill_v2_study(connection_id, skill_v2_id),
            ClientCommand::Chat { connection_id, body } => self.cmd_chat(connection_id, body, now_ms),
            ClientCommand::MoveMode { connection_id } => self.cmd_move_mode(connection_id),
            ClientCommand::PkMode { connection_id, subtype, mode } => self.cmd_pk_mode(connection_id, subtype, mode),
            ClientCommand::UiSettings { connection_id, body } => self.cmd_ui_settings(connection_id, body),

            // ── interact：NPC 对话窗口 ──
            ClientCommand::InteractReply { connection_id, body } => self.cmd_interact_reply(connection_id, body),
            ClientCommand::NpcMeet { connection_id, payload } => self.cmd_npc_meet(connection_id, payload),

            // ── link：连接生命周期 ──
            ClientCommand::Attach { connection_id, peer, stream, writer, enter_code, shutdown } => self.cmd_attach(connection_id, peer, stream, writer, enter_code, shutdown),
            ClientCommand::Detach { connection_id } => self.cmd_detach(connection_id),
            ClientCommand::Logout { connection_id, flag } => self.cmd_logout(connection_id, flag, now_ms),
        }
    }
}
