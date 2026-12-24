use super::*;

impl DebugHandler {
    /// 改等级并让世界循环重发主角上下文。
    ///
    /// 为什么不能只发一条属性同步：客户端面板的血蓝上限、四攻防全部来自
    /// 329 字节私有上下文里的 24 个属性槽（`scene_enter.rs` 按 `hx2_actor::build_panel` 算），
    /// 单发 selector 4 只改等级数字，血蓝上限还是旧的。所以这里改库，
    /// 再把「重发 `(5,2)`」投给世界循环 —— 只有它独占 `&mut WorldState`。
    pub(crate) fn level(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(level_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：level <角色> <等级 1..120>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let level: u32 = match level_text.parse() {
            Ok(level) if (1..=120).contains(&level) => level,
            _ => {
                return Reply::error("bad_args", format!("等级必须是 1..120，收到 {level_text}"))
            }
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        record.lExploitLevel = level as u8;
        // 当前血蓝归零 = 让 `send_hero_context(reset_runtime = true)` 按新面板满血满蓝重建
        // （`scene_enter.rs`：`saved_hp == 0` 时直接取 `hp_max`，并顺手写回库）。
        record.lCurHP = 0;
        record.lCurPW = 0;
        if let Err(error) = hx2_db::actor::save(&mut database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        let sent = match self.state.commands.lock() {
            Ok(commands) => commands.send(ClientCommand::RefreshHero { actor_id }),
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
        }
        Reply::ok_line(format!("level={level} -> actor {actor_id}（已投递主角上下文刷新）"))
    }

    /// `tp <角色> <x> <y>`：把角色瞬间搬到指定地形格。
    ///
    /// 只改服务端 tile 并广播**一个点**——客户端解 0x1003 时 1 点走动作 11
    /// （校正摆位，直接把模型摆过去），2 点以上才是走路动画。所以真传送必须发 1 点。
    /// 不切地图：目标图必须和当前图一致。
    pub(crate) fn teleport(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(x_text), Some(y_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：tp <角色> <地形格 x> <地形格 y>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let (Ok(x), Ok(y)) = (x_text.parse::<i16>(), y_text.parse::<i16>()) else {
            return Reply::error(
                "bad_args",
                format!("坐标必须是整数地形格，收到 {x_text},{y_text}"),
            );
        };
        let sent = match self.state.commands.lock() {
            Ok(commands) => commands.send(ClientCommand::Teleport { actor_id, x, y }),
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法传送");
        }
        Reply::ok_line(format!("teleport actor {actor_id} -> ({x},{y})"))
    }

    /// `speed <角色> <0..8>`：覆盖移速等级（客户端属性 40，数据区 +0x35）。
    ///
    /// 为什么只有这一格能调：玩家移动是客户端本地算的，服务端不参与位移节奏，
    /// 唯一能影响它的下发值就是 329 字节私有上下文里的这一格。
    /// 客户端侧证据：`CHero::SetPropNum`（ThingClient!0x10013270）case 40 写
    /// `this+69`（= 数据区 +0x35）并 clamp 0..8；`CHero::OnSetPrivateContext`
    /// （sub_10012F60）memcpy 完也 clamp 同一格。
    ///
    /// 只改下发值，不写库；`reset` 或重启恢复成行走模式对应的真实值（走 3 / 跑 4）。
    pub(crate) fn speed(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(level_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：speed <角色> <0..8>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let level: u32 = match level_text.parse() {
            Ok(level) if level <= 8 => level,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("移速等级必须是 0..8，收到 {level_text}"),
                )
            }
        };
        // 走世界循环：改实体状态 + 销毁重建模型 + 重发私有上下文，三件事必须
        // 在同一个地方做（只有世界循环持有 `&mut WorldState`）。
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::SetSpeedLevel {
                        actor_id,
                        level: level as u8,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法改移速");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("speed_level={level} -> actor {actor_id}（已投递，不重建模型）"))
    }

    /// `gap <角色> <on|off>`：开/关屏幕上方固定公告位的「移动 gap 面板」。
    ///
    /// 面板每 200ms 刷一条「跑了多久 / 应走几格 / 服务端插值位置 / 目的地」，
    /// 用来量客户端动画和服务端插值差多少格——服务端看不见客户端画面，
    /// 只能把自己的推算摆到屏幕上让用户对照。
    ///
    /// 走的是 THING 根 (5,5) 的 0x103E 系统消息，通道 4 = SMT_HELP，
    /// 落在 `CPromptWnd`（UI 资源 455，屏幕上方 rect 400,25,250,30）。
    pub(crate) fn gap(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(mode_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：gap <角色> <on|off>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let on = match mode_text.to_ascii_lowercase().as_str() {
            "on" | "1" | "true" => true,
            "off" | "0" | "false" => false,
            _ => {
                return Reply::error(
                    "bad_args",
                    format!("第二个参数只认 on / off，收到 {mode_text}"),
                )
            }
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::ToggleGapPanel { actor_id, on })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法开关面板");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "gap panel {} -> actor {actor_id}",
            if on { "on" } else { "off" }
        ))
    }

    /// `attr <角色> <力> <体> <智> <精> <敏>`：覆盖五维下发值。
    pub(crate) fn attr(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：attr <角色> <力> <体> <智> <精> <敏>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        const NAMES: [&str; 5] = ["力量", "体质", "智力", "精神", "敏捷"];
        let mut five = [0i32; 5];
        for (index, slot) in five.iter_mut().enumerate() {
            let Some(text) = request.arg(index + 1) else {
                return Reply::error("bad_args", "要五个值：力 体 智 精 敏");
            };
            match text.parse::<i32>() {
                Ok(value) if value >= 0 => *slot = value,
                _ => {
                    return Reply::error(
                        "bad_args",
                        format!("{}必须是非负整数，收到 {text}", NAMES[index]),
                    )
                }
            }
        }
        let what = format!(
            "五维 力{} 体{} 智{} 精{} 敏{}",
            five[0], five[1], five[2], five[3], five[4]
        );
        self.edit_override(actor_id, &what, move |entry| entry.five = Some(five))
    }

    pub(crate) fn hpcap(&self, request: &Request) -> Reply {
        let (actor_id, hp_max) =
            match self.actor_and_nonneg(request, "用法：hpcap <角色> <血量上限>") {
                Ok(pair) => (pair.0, pair.1 as i32),
                Err(reply) => return reply,
            };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::SetHpCap { actor_id, hp_max })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法改血量上限");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "hpcap {hp_max} -> actor {actor_id}（已投递，当前血 = 上限 10%）"
        ))
    }

    /// `hp <角色> <当前血> [上限]`：覆盖生命值下发值。
    pub(crate) fn hp(&self, request: &Request) -> Reply {
        self.vital_override(request, "hp", "血")
    }

    /// `mp <角色> <当前法术值> [上限]`：覆盖法术值下发值。
    pub(crate) fn mp(&self, request: &Request) -> Reply {
        self.vital_override(request, "mp", "法术值")
    }

    pub(crate) fn vital_override(&self, request: &Request, verb: &str, label: &str) -> Reply {
        let (Some(actor_text), Some(current_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", format!("用法：{verb} <角色> <当前值> [上限]"));
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let current: u32 = match current_text.parse() {
            Ok(value) => value,
            Err(_) => return Reply::error("bad_args", format!("当前值不是非负整数：{current_text}")),
        };
        let maximum: Option<u32> = match request.arg(2) {
            Some(text) => match text.parse() {
                Ok(value) => Some(value),
                Err(_) => return Reply::error("bad_args", format!("上限不是非负整数：{text}")),
            },
            None => None,
        };
        let what = match maximum {
            Some(maximum) => format!("{label}={current}/{maximum}"),
            None => format!("{label}={current}"),
        };
        let is_hp = verb == "hp";
        self.edit_override(actor_id, &what, move |entry| {
            if is_hp {
                entry.hp = Some(current);
                if let Some(maximum) = maximum {
                    entry.hp_max = Some(maximum);
                }
            } else {
                entry.mp = Some(current);
                if let Some(maximum) = maximum {
                    entry.mp_max = Some(maximum);
                }
            }
        })
    }

    /// `money <角色> <铜板数>`：把身上金钱写进库（1 金 = 10000 铜，1 银 = 100 铜）。
    ///
    /// 以前只改下发值，重登就归零；现在先改库里的 `lHoldMoney` 再刷新主角上下文，
    /// 小退大退都留着。上限按官方 `HoldMoneyLimit`（1~120 级都是 99,999,999 铜）。
    pub(crate) fn money(&self, request: &Request) -> Reply {
        let (actor_id, copper) = match self.actor_and_nonneg(
            request,
            "用法：money <角色> <铜板数>（1 金 = 10000 铜）",
        ) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        let copper = copper.min(99_999_999);

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        record.lHoldMoney = copper as i32;
        if let Err(error) = hx2_db::actor::save(&mut database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        // 清掉旧的调试覆盖：不清的话下发仍旧走覆盖值，库里的新钱在界面上看不见。
        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.edit(actor_id, |entry| entry.gold = None),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }

        let sent = match self.state.commands.lock() {
            Ok(commands) => {
                let refreshed = commands.send(ClientCommand::RefreshHero { actor_id });
                // 顺带推一条「获得金钱」浮动提示：这既是 GM 加钱的反馈，
                // 也是 SMT_FLOAT 通道的第一次真机验证（文案与实际掉落/买卖共用 money_message）。
                let _ = commands.send(ClientCommand::Notice {
                    actor_id,
                    text: money_message("GM", copper, true),
                    message_type: NOTICE_TYPE_FLOAT,
                });
                refreshed
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
        }
        Reply::ok_line(format!(
            "金钱 {copper} 铜 = {}金{}银{}铜 -> actor {actor_id}（已写库并投递主角上下文刷新）",
            copper / 10000,
            copper % 10000 / 100,
            copper % 100
        ))
    }

    /// `exp <角色> <经验值|+增量>`：修改角色经验并写库（支持 `+100000` 增量或直接设值）。
    pub(crate) fn exp(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(value_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：exp <角色> <经验值|+增量>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let (is_delta, amount) = if let Some(rest) = value_text.strip_prefix('+') {
            match rest.parse::<u32>() {
                Ok(v) => (true, v),
                Err(_) => return Reply::error("bad_args", format!("经验增量不是非负整数：{value_text}")),
            }
        } else {
            match value_text.parse::<u32>() {
                Ok(v) => (false, v),
                Err(_) => return Reply::error("bad_args", format!("经验值不是非负整数：{value_text}")),
            }
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(mut record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        let current = record.lExploitAll.max(0) as u32;
        let next = if is_delta {
            current.saturating_add(amount)
        } else {
            amount
        }
        .min(i32::MAX as u32);
        record.lExploitAll = next as i32;
        if let Err(error) = hx2_db::actor::save(&mut database, &record) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.edit(actor_id, |entry| entry.experience = None),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }

        let notice = if is_delta {
            format!("获得经验：{amount}（当前 {next}）")
        } else {
            format!("经验已设为：{next}")
        };
        let sent = match self.state.commands.lock() {
            Ok(commands) => {
                let refreshed = commands.send(ClientCommand::RefreshHero { actor_id });
                let _ = commands.send(ClientCommand::Notice {
                    actor_id,
                    text: notice,
                    message_type: NOTICE_TYPE_FLOAT,
                });
                refreshed
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        };
        if sent.is_err() {
            return Reply::error("no_actor", "世界循环已退出，没法刷新主角");
        }
        Reply::ok_line(format!("经验={next} -> actor {actor_id}（已写库并刷新）"))
    }

    /// `unlockskill <角色> <技能ID|all>`：解锁 100 级终极技能学习权限（模拟使用卷轴）。
    pub(crate) fn unlockskill(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(target_text)) = (request.arg(0), request.arg(1)) else {
            return Reply::error("bad_args", "用法：unlockskill <角色> <技能ID|all>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let loaded = match hx2_db::actor::load(&database, actor_id) {
            Ok(loaded) => loaded,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let Some(record) = loaded else {
            return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
        };
        let job = (record.lCampID as u32).max(1);
        let to_unlock: Vec<u16> = if target_text.eq_ignore_ascii_case("all") {
            self.state
                .config
                .skill
                .job_skill_ids(job)
                .iter()
                .copied()
                .filter(|&id| crate::session::domain::skill::is_ultimate_skill(id))
                .map(|id| id as u16)
                .collect()
        } else {
            match target_text.parse::<i32>() {
                Ok(id) if crate::session::domain::skill::is_ultimate_skill(id) => vec![id as u16],
                _ => {
                    return Reply::error(
                        "bad_args",
                        format!("终极技能 ID 必须是 91..=98 或 all，收到 {target_text}"),
                    )
                }
            }
        };
        for &skill_id in &to_unlock {
            if let Err(error) = hx2_db::skill::unlock(&database, actor_id, skill_id) {
                return Reply::error("db", format!("写解锁表失败: {error}"));
            }
        }
        drop(database);
        let names = to_unlock
            .iter()
            .map(|&id| {
                self.state
                    .config
                    .skill
                    .skill(i32::from(id))
                    .map(|skill| format!("{}({id})", skill.name))
                    .unwrap_or_else(|| id.to_string())
            })
            .collect::<Vec<_>>()
            .join("、");
        if let Ok(commands) = self.state.commands.lock() {
            let _ = commands.send(ClientCommand::Notice {
                actor_id,
                text: format!("已解锁终极技能：{names}"),
                message_type: NOTICE_TYPE_FLOAT,
            });
        }
        Reply::ok_line(format!("unlocked {names} -> actor {actor_id}"))
    }

    /// `learnall <角色>`：解锁并学满当前职业全部技能，并立即推送 520B `0x1007` 点亮技能栏。
    pub(crate) fn learnall(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：learnall <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let (job, count) = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            let loaded = match hx2_db::actor::load(&database, actor_id) {
                Ok(loaded) => loaded,
                Err(error) => return Reply::error("db", error.to_string()),
            };
            let Some(record) = loaded else {
                return Reply::error("no_actor", format!("actor {actor_id} 在库里没有"));
            };
            let job = (record.lCampID as u32).max(1);
            let skill_ids: Vec<i32> = self.state.config.skill.job_skill_ids(job).to_vec();
            let mut learned = 0usize;
            for skill_id in skill_ids {
                if crate::session::domain::skill::is_ultimate_skill(skill_id) {
                    if let Err(error) = hx2_db::skill::unlock(&database, actor_id, skill_id as u16)
                    {
                        return Reply::error("db", format!("写解锁表失败: {error}"));
                    }
                }
                let max_level = self
                    .state
                    .config
                    .skill
                    .skill(skill_id)
                    .map(|skill| skill.levels.len().max(1) as u16)
                    .unwrap_or(1);
                if let Err(error) =
                    hx2_db::skill::upsert(&database, actor_id, skill_id as u16, max_level, 0)
                {
                    return Reply::error("db", format!("写已学技能失败: {error}"));
                }
                learned += 1;
            }
            (job, learned)
        };
        if let Some(writer) = self.state.registry.sender_of(i64::from(actor_id)) {
            if let Err(error) = crate::session::domain::skill::send_skill_table(
                &self.state,
                PEER_LABEL,
                actor_id,
                i64::from(actor_id),
                &writer,
            ) {
                println!("[{PEER_LABEL}] 推送 0x1007 技能表失败: {error}");
            }
        }
        if let Ok(commands) = self.state.commands.lock() {
            let _ = commands.send(ClientCommand::Notice {
                actor_id,
                text: format!("已习得本职业全部 {count} 个技能（满级）"),
                message_type: NOTICE_TYPE_FLOAT,
            });
        }
        Reply::ok_line(format!("已为 actor {actor_id}（职业 {job}）学满全部 {count} 个技能"))
    }

    /// `reset <角色>`：清空该角色的全部调试覆盖，回到真实值。
    pub(crate) fn reset(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：reset <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        match self.state.debug_overrides.lock() {
            Ok(mut table) => table.clear(actor_id),
            Err(_) => return Reply::error("db", "调试覆盖表锁被毒化"),
        }
        self.refresh_hero(actor_id, "已清空调试覆盖")
    }

    /// `panel <角色>`：打印库里的真实值、真实五维、以及当前生效的覆盖。只读。
    pub(crate) fn panel(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：panel <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let record = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            match hx2_db::actor::load(&database, actor_id) {
                Ok(Some(record)) => record,
                Ok(None) => return Reply::error("no_actor", format!("actor {actor_id} 在库里没有")),
                Err(error) => return Reply::error("db", error.to_string()),
            }
        };
        let job = (record.lCampID as u32).max(1);
        let level = (record.lExploitLevel as u32).max(1);
        let five = hx2_actor::five_attr_at(job, level);
        let over = self
            .state
            .debug_overrides
            .lock()
            .ok()
            .and_then(|table| table.get(actor_id));

        let mut lines = vec![
            format!("名字={} 职业={job} 等级={level}", display_name(&record.szName)),
            {
                // packed 结构体的字段不能直接取引用（E0793），先拷到局部变量。
                let exploit_all = record.lExploitAll;
                let hold_money = record.lHoldMoney;
                format!("库里 累计经验={exploit_all} 身上金钱={hold_money}")
            },
            format!("真实五维 力{} 体{} 智{} 精{} 敏{}", five.strength, five.constitution, five.wisdom, five.spirit, five.dexterity),
        ];
        match over {
            None => lines.push("调试覆盖：无（下发用真实值）".to_string()),
            Some(over) => {
                lines.push(format!(
                    "覆盖 level={:?} five={:?} 血={:?}/{:?} 法术值={:?}/{:?} 金钱={:?} 经验={:?}",
                    over.level, over.five, over.hp, over.hp_max, over.mp, over.mp_max, over.gold, over.experience
                ));
                if !over.slots.is_empty() {
                    let mut slots: Vec<String> = over
                        .slots
                        .iter()
                        .map(|(slot, value)| format!("{slot}={value}"))
                        .collect();
                    slots.sort();
                    lines.push(format!("覆盖槽 ({}) {}", over.slots.len(), slots.join(" ")));
                }
            }
        }
        Reply::Ok(lines)
    }

    /// `job <角色> <1..4>`：改职业（写库，`lCampID` 就是职业槽）。
    pub(crate) fn job(&self, request: &Request) -> Reply {
        let (actor_id, value) = match self.actor_and_nonneg(
            request,
            "用法：job <角色> <1 战士 / 2 法师 / 3 幻师 / 4 暗巫>",
        ) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        if !(1..=4).contains(&value) {
            return Reply::error("bad_args", format!("职业必须是 1..4，收到 {value}"));
        }
        self.write_actor_field(actor_id, format!("job={value}"), move |record| {
            record.lCampID = value as u8;
        })
    }

    /// `sex <角色> <0|1>`：改性别（写库，影响外观与脸型）。
    pub(crate) fn sex(&self, request: &Request) -> Reply {
        let (actor_id, value) = match self.actor_and_nonneg(request, "用法：sex <角色> <0 女 / 1 男>") {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        if value > 1 {
            return Reply::error("bad_args", format!("性别只能是 0 或 1，收到 {value}"));
        }
        self.write_actor_field(actor_id, format!("sex={value}"), move |record| {
            record.lSex = value as u8;
        })
    }

}
