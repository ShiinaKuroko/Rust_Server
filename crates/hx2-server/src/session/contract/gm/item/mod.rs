use super::*;

mod affix;

mod grant;

impl DebugHandler {
    /// `wear <角色> <背包格位>`：把背包该格的装备穿到对应装备栏格位。
    ///
    /// 为什么要这个命令：客户端右键**装备**不发 0x1042（`MedicineClient!sub_10002EF0`
    /// 查不到使用效果就直接 return），服务端收不到事件，右键穿戴这条路走不通。
    /// 这里绕开客户端，直接调同一段穿装备逻辑（背包格与装备栏格都会刷新、外观也会重发）。
    pub(crate) fn wear(&self, request: &Request) -> Reply {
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
    pub(crate) fn prop(&self, request: &Request) -> Reply {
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
        if let Err(error) = crate::session::domain::actor::push_sync_prop(&sender, actor_id, selector, value) {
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
    pub(crate) fn brush(&self, request: &Request) -> Reply {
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

    pub(crate) fn delete(&self, request: &Request) -> Reply {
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

    /// `slot <角色> <槽 0..23> <值>`：覆盖单个属性槽的下发值。
    pub(crate) fn slot(&self, request: &Request) -> Reply {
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

    /// 直接给角色弹个人仓库窗口（`(5,5) 0x1047`）。
    ///
    /// 正常入口是右键点仓库掌柜，但那个要人跑到 NPC 旁边；这条旁路只验窗口格式。
    /// 用法：`depot <角色>`
    pub(crate) fn depot(&self, request: &Request) -> Reply {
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
    pub(crate) fn shop(&self, request: &Request) -> Reply {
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

}
