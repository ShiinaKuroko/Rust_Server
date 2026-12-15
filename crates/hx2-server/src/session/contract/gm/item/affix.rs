use super::*;

impl DebugHandler {
    /// `affix <角色> <容器> <格位> list`
    /// `affix <角色> <容器> <格位> <槽 0..12> <效果ID>`
    /// `affix <角色> <容器> <格位> clear`
    ///
    /// 13 个效果槽就是装备 `EffectBuf` 的 26 字节：制造 0~2、升级 3~4、精炼隐藏 5~6、
    /// 宝石 7~9、卡片 10~12（常量在 `hx2_proto::goods`）。写库之后推容器 + 重发主角
    /// 上下文，服务端 `gear_affix_sum` 下一帧就把词条算进面板。
    pub(crate) fn affix(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_MAX};

        const USAGE: &str =
            "用法：affix <角色> <容器 1|2> <格位> list | <槽 0..12> <效果ID> | clear";
        let (Some(actor_text), Some(container_text), Some(place_text), Some(verb)) = (
            request.arg(0),
            request.arg(1),
            request.arg(2),
            request.arg(3),
        ) else {
            return Reply::error("bad_args", USAGE);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let container_id: u32 = match container_text.parse::<u32>() {
            Ok(value) if value == CONTAINER_EQUIPMENT || value == CONTAINER_INVENTORY => value,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!(
                        "容器只能是 {CONTAINER_EQUIPMENT}（装备）或 {CONTAINER_INVENTORY}（背包），收到 {container_text}"
                    ),
                )
            }
        };
        let place: u8 = match place_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("格位不是数字：{place_text}")),
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(index) = rows
            .iter()
            .position(|row| u32::from(row.lContainerID) == container_id && row.lPlace == place)
        else {
            return Reply::error(
                "no_goods",
                format!("容器 {container_id} 格 {place} 没有物品"),
            );
        };
        let goods_id = rows[index].lGoodsID;
        let mut buffer = rows[index].EffectBuf;

        if verb == "list" {
            let mut lines = vec![format!("容器 {container_id} 格 {place} 物品 {goods_id}")];
            for slot in 0..EFFECT_SLOT_MAX {
                let effect_id = u16::from_le_bytes([buffer[slot * 2], buffer[slot * 2 + 1]]);
                if effect_id == EFFECT_ID_NONE {
                    continue;
                }
                let detail = if effect_id == EFFECT_ID_UNPUNCHED {
                    "（未打孔）".to_string()
                } else {
                    match self.state.config.effects.get(i32::from(effect_id)) {
                        Some(entry) => format!(
                            "  TypeID {}  {:+}  {}",
                            entry.type_id, entry.params, entry.description
                        ),
                        None => "  （效果表里没有这条）".to_string(),
                    }
                };
                lines.push(format!("  槽 {slot} = 效果 {effect_id}{detail}"));
            }
            if lines.len() == 1 {
                lines.push("  13 个效果槽全空".to_string());
            }
            return Reply::Ok(lines);
        }

        if verb == "clear" {
            buffer = [0u8; 26];
        } else {
            let Some(effect_text) = request.arg(4) else {
                return Reply::error("bad_args", USAGE);
            };
            let slot: usize = match verb.parse() {
                Ok(slot) if slot < EFFECT_SLOT_MAX => slot,
                _ => {
                    return Reply::error(
                        "bad_args",
                        format!("槽号必须是 0..{}，收到 {verb}", EFFECT_SLOT_MAX - 1),
                    )
                }
            };
            let effect_id: u16 = match effect_text.parse() {
                Ok(effect_id) => effect_id,
                Err(_) => {
                    return Reply::error("bad_args", format!("效果 ID 不是非负整数：{effect_text}"))
                }
            };
            let bytes = effect_id.to_le_bytes();
            buffer[slot * 2] = bytes[0];
            buffer[slot * 2 + 1] = bytes[1];
        }

        rows[index].EffectBuf = buffer;
        if let Err(error) = goods_dao::replace_all(&mut database, actor_id, &rows) {
            return Reply::error("db", error.to_string());
        }
        drop(database);
        self.push_container(actor_id, container_id as u8);
        self.refresh_hero(actor_id, "affix")
    }

    /// `affixdemo <角色> [格位 ...]`
    ///
    /// 给**已穿戴**的装备套上词条验证模板：防具走 A 套（防御 + 生命类），
    /// 武器与首饰走 B 套（攻击类）。每件同时写 +7 与「已绑定」字样，让精炼槽
    /// 那两条隐藏词条也参与计算。
    ///
    /// **只改效果槽、精炼等级与鉴定位**，不动位置、不新增物品。
    pub(crate) fn affixdemo(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{
            equip_kind_purpose, EQUIP_PURPOSE_ADORN, EQUIP_PURPOSE_WEAPON, OSS_FLAG_IDENTIFY,
        };

        const USAGE: &str = "用法：affixdemo <角色> [格位 ...]（省略格位 = 装备栏全部）";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", USAGE);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let mut wanted: Vec<u8> = Vec::new();
        for index in 1..8 {
            let Some(text) = request.arg(index) else {
                break;
            };
            match text.parse::<u8>() {
                Ok(place) => wanted.push(place),
                Err(_) => return Reply::error("bad_args", format!("格位不是数字：{text}")),
            }
        }

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows.iter_mut() {
            if u32::from(row.lContainerID) != CONTAINER_EQUIPMENT {
                continue;
            }
            let goods_id = row.lGoodsID;
            if goods_id <= 0 {
                continue;
            }
            if !wanted.is_empty() && !wanted.contains(&row.lPlace) {
                continue;
            }
            let Some(prop) = self.state.config.goods.get(goods_id) else {
                continue;
            };
            let Some(equip) = prop.equip.as_ref() else {
                continue;
            };
            let offensive = matches!(
                equip_kind_purpose(equip.kind),
                Some(EQUIP_PURPOSE_WEAPON) | Some(EQUIP_PURPOSE_ADORN)
            );
            let template = if offensive {
                &DEMO_OFFENSE_EFFECTS
            } else {
                &DEMO_ARMOUR_EFFECTS
            };
            let mut buffer = row.EffectBuf;
            for (index, slot) in DEMO_EFFECT_SLOTS.iter().enumerate() {
                let bytes = template[index].to_le_bytes();
                buffer[slot * 2] = bytes[0];
                buffer[slot * 2 + 1] = bytes[1];
            }
            row.EffectBuf = buffer;
            row.lSmeltLevel = (7 << 2) | 3;
            row.lFlag |= OSS_FLAG_IDENTIFY;
            lines.push(format!(
                "格{} {}（{}）→ {} 套 +7 已绑定",
                row.lPlace,
                prop.name,
                goods_id,
                if offensive { "B 攻击" } else { "A 防御" }
            ));
        }
        if lines.is_empty() {
            return Reply::error("no_goods", "装备栏里没有可套模板的装备");
        }
        if let Err(error) = goods_dao::replace_all(&mut database, actor_id, &rows) {
            return Reply::error("db", error.to_string());
        }
        drop(database);
        self.push_container(actor_id, CONTAINER_EQUIPMENT as u8);
        let count = lines.len();
        lines.push(format!("共 {count} 件已写入，下面重发主角上下文"));
        match self.refresh_hero(actor_id, "affixdemo") {
            Reply::Ok(mut extra) => {
                lines.append(&mut extra);
                Reply::Ok(lines)
            }
            other => other,
        }
    }

    /// `affixshow <角色>`：列出每件装备的效果槽、词条合计与面板，**不写库**。
    pub(crate) fn affixshow(&self, request: &Request) -> Reply {
        use hx2_proto::goods::{EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_MAX};

        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：affixshow <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let rows = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            match goods_dao::load_all(&database, actor_id) {
                Ok(rows) => rows,
                Err(error) => return Reply::error("db", error.to_string()),
            }
        };

        let mut lines = Vec::new();
        for row in &rows {
            if u32::from(row.lContainerID) != CONTAINER_EQUIPMENT {
                continue;
            }
            let goods_id = row.lGoodsID;
            if goods_id <= 0 {
                continue;
            }
            let name = self
                .state
                .config
                .goods
                .get(goods_id)
                .map(|prop| prop.name.as_str())
                .unwrap_or("?");
            let plus = row.lSmeltLevel >> 2;
            let bound_display = row.lFlag & hx2_proto::goods::OSS_FLAG_IDENTIFY != 0;
            lines.push(format!(
                "格{} {name}（{}）+{plus}{}",
                row.lPlace,
                goods_id,
                if bound_display { "" } else { " 无绑定字样" }
            ));
            let buffer = row.EffectBuf;
            for slot in 0..EFFECT_SLOT_MAX {
                let effect_id = u16::from_le_bytes([buffer[slot * 2], buffer[slot * 2 + 1]]);
                if effect_id == EFFECT_ID_NONE {
                    continue;
                }
                if effect_id == EFFECT_ID_UNPUNCHED {
                    lines.push(format!("    槽 {slot} = 未打孔"));
                    continue;
                }
                match self.state.config.effects.get(i32::from(effect_id)) {
                    Some(entry) => lines.push(format!(
                        "    槽 {slot} = {}  TypeID {}  {:+}  {}",
                        effect_id, entry.type_id, entry.params, entry.description
                    )),
                    None => lines.push(format!("    槽 {slot} = {effect_id}（效果表里没有）")),
                }
            }
        }
        if lines.is_empty() {
            lines.push("装备栏是空的".to_string());
        }
        let sum = crate::session::domain::actor::panel::gear_affix_sum(&self.state, actor_id);
        lines.push(format!("词条合计 {}", sum.describe()));
        match crate::session::domain::actor::panel::describe_panel(&self.state, i64::from(actor_id)) {
            Some(panel) => lines.push(format!("面板 {panel}")),
            None => lines.push("面板：（查不到角色记录）".to_string()),
        }
        Reply::Ok(lines)
    }

    /// 重发装备栏与背包里每件物品的 `(5,1)` 私有上下文 + 容器记录。
    ///
    /// 用途：验证「客户端第二次收到同一件物品的上下文会走另一条解析效果的路」。
    /// 第一次收到时它只 memcpy 108 字节、不建效果对象，所以装备详情页的词条行一直空着。
    pub(crate) fn itemctx(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法 itemctx <角色id>");
        };
        let Ok(actor_id) = actor_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("角色 id 要整数：{actor_text}"));
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands.send(ClientCommand::RefreshItems { actor_id }).is_err() {
                    return Reply::error("no_actor", "世界循环已退出，没法重发物品上下文");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("已投递物品上下文重发（actor {actor_id}，装备栏 + 背包）"))
    }

    /// 联调探针：控制物品私有上下文 0x2C~0x6B 那 16 格填什么。
    ///
    /// 三种用法：
    ///   fillprobe                         只打印当前覆盖表与掩码
    ///   fillprobe set 2C=7,30=3           按「body 偏移 = 值」写真实语义值（十六进制偏移与值）
    ///   fillprobe clear                   清空覆盖表与掩码
    ///   fillprobe 1                       旧接口：十六进制位掩码，第 n 位填 0x1000+0x2C+4n 标记值
    ///
    /// 改完必须让客户端重建物品对象才会生效：小退重进。
    pub(crate) fn fillprobe(&self, request: &Request) -> Reply {
        let current_lines = || {
            let values = fill_probe_values();
            let mut lines = vec![format!("探针掩码 = {:#06X}", fill_probe_mask())];
            if values.is_empty() {
                lines.push("探针覆盖表 = 空".to_string());
            } else {
                let rendered: Vec<String> = values
                    .iter()
                    .map(|(offset, value)| format!("0x{offset:02X}={value}"))
                    .collect();
                lines.push(format!("探针覆盖表 = {}", rendered.join(" ")));
            }
            lines
        };
        let Some(raw) = request.args.first() else {
            return Reply::Ok(current_lines());
        };
        let raw = raw.trim();
        if raw == "clear" {
            let old_values = set_fill_probe_values(Vec::new());
            let old_mask = set_fill_probe_mask(0);
            return Reply::Ok(vec![
                format!("已清空：覆盖表 {} 项、掩码 {:#06X}", old_values.len(), old_mask),
                "小退重进后生效".to_string(),
            ]);
        }
        if raw == "set" {
            let Some(spec) = request.args.get(1) else {
                return Reply::error("bad_arg", "用法 fillprobe set 2C=7,30=3（十六进制偏移=十进制或 0x 值）");
            };
            let mut values: Vec<(usize, u32)> = Vec::new();
            for pair in spec.split(',') {
                let Some((offset_text, value_text)) = pair.split_once('=') else {
                    return Reply::error("bad_arg", format!("缺等号：{pair}"));
                };
                let Ok(offset) = usize::from_str_radix(offset_text.trim().trim_start_matches("0x"), 16) else {
                    return Reply::error("bad_arg", format!("偏移要十六进制：{offset_text}"));
                };
                let value_trimmed = value_text.trim();
                let parsed = if let Some(hex) = value_trimmed.strip_prefix("0x") {
                    u32::from_str_radix(hex, 16)
                } else {
                    value_trimmed.parse::<u32>()
                };
                let Ok(value) = parsed else {
                    return Reply::error("bad_arg", format!("值要十进制或 0x：{value_text}"));
                };
                values.push((offset, value));
            }
            let old_values = set_fill_probe_values(values);
            let mut lines = vec![format!("覆盖表 {} 项 -> 新表：", old_values.len())];
            lines.extend(current_lines());
            lines.push("小退重进后生效".to_string());
            return Reply::Ok(lines);
        }
        let text = raw.trim_start_matches("0x").trim_start_matches("0X");
        let Ok(mask) = u32::from_str_radix(text, 16) else {
            return Reply::error("bad_arg", format!("掩码要十六进制，收到 {raw}"));
        };
        let previous = set_fill_probe_mask(mask);
        Reply::Ok(vec![
            format!("探针掩码 {previous:#06X} -> {mask:#06X}"),
            "已发出的物品上下文不会变，小退重进后才生效".to_string(),
        ])
    }}
