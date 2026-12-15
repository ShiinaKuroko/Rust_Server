use super::*;

impl DebugHandler {
    pub(crate) fn list(&self) -> Reply {
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let mut statement = match database.connection().prepare(
            "SELECT actor_id, name, exploit_level, cur_map_id, cur_map_loc_x, cur_map_loc_y
               FROM actors ORDER BY actor_id",
        ) {
            Ok(statement) => statement,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let rows = match statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)? as i32,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, i64>(2)? as i32,
                row.get::<_, i64>(3)? as i32,
                row.get::<_, i64>(4)? as i32,
                row.get::<_, i64>(5)? as i32,
            ))
        }) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows.flatten() {
            let (actor_id, name, level, map_id, x, y) = row;
            let online = if self.state.registry.sender_of(actor_id as i64).is_some() {
                "在线"
            } else {
                "离线"
            };
            lines.push(format!(
                "{actor_id}\t{}\t等级{level}\t地图{map_id}\t({x},{y})\t{online}",
                display_name(&name)
            ));
        }
        if lines.is_empty() {
            lines.push("（库里还没有角色）".to_string());
        }
        Reply::Ok(lines)
    }

    /// GM：把一段 HTML 推到该角色的交互窗口（root 5 / main 9 / 子类型 0）。
    ///
    /// 用法：`interact <角色> <HTML 或文件路径>`。参数指向的文件存在时按**原始字节**
    /// 读进来，否则直接把参数当正文。
    ///
    /// 为什么留文件这条路：① 客户端按 GBK 解析正文，Rust 标准库没有 GBK 编码器，
    /// 中文只能用外部工具先编好；② GM 行解析把双引号当引号开关，带属性的 HTML
    /// 根本没法直接塞在命令行里。
    pub(crate) fn interact(&self, request: &Request) -> Reply {
        let usage = "用法：interact <角色> [HTML 或文件路径]（省略正文 = 发 GM 面板）";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", usage);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        // 不带正文时发内置的 GM 面板：这是「屏幕右侧入口」还没做出来之前的
        // 联调入口，一条 `interact GM3` 就能把可点的面板推上去。
        let html = match request.arg(1) {
            None => crate::session::contract::interact::build_gm_panel_html(&self.state, ""),
            Some(body_text) => {
                let path = std::path::Path::new(body_text);
                if path.is_file() {
                    match std::fs::read(path) {
                        Ok(bytes) => bytes,
                        Err(error) => {
                            return Reply::error("io", format!("读不了 {body_text}：{error}"));
                        }
                    }
                } else {
                    body_text.as_bytes().to_vec()
                }
            }
        };
        if html.is_empty() {
            return Reply::error("bad_args", "交互正文是空的");
        }
        let length = html.len();
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmInteract { actor_id, html })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法推交互窗口");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "已投递交互窗口：角色 {actor_id} 正文 {length} 字节"
        ))
    }

    /// `hurt <角色> <伤害>`：真实扣血（走战斗同一套 `take_damage`）。
    ///
    /// 验药必须有「血不满」这个前提。`hp` 命令只改下发值，服务端 `ActorRuntime.hp`
    /// 还是满的，喝药会被 `heal` 的上限钳住，血条纹丝不动，看起来像药没用。
    /// 这条命令把真实血量打下去，之后喝药才能看到血条一格格涨回来。
    pub(crate) fn hurt(&self, request: &Request) -> Reply {
        let (actor_id, amount) = match self.actor_and_nonneg(request, "用法：hurt <角色> <伤害>") {
            Ok(pair) => (pair.0, pair.1 as i32),
            Err(reply) => return reply,
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Damage { actor_id, amount })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法扣血");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "hurt {amount} -> actor {actor_id}（已投递扣血，血条会先掉下去）"
        ))
    }

    /// `hpcap <角色> <上限>`：把血量上限改大、当前血设成上限的 10%。
    ///
    /// 存在意义是测客户端自带的自动补血设置（用户 2026-11-26 要求）：
    /// 血上限拉大、血量压到 10%，挂机看血条能不能自己补回去。
    /// notice <角色> <文本>：往客户端推一条屏幕浮动提示（SMT_FLOAT）。
    ///
    /// 验提示通道专用：不必先制造「血满」「已有更强的 BUFF」这些前置条件。
    /// 文本里的空格要整段保留，所以第 2 个参数之后的全部拼回去。
    /// 往客户端右侧推一条公告（ChatClient 的 CBulletin 图标链）。
    ///
    /// 和 `notice` 不同：`notice` 是屏幕中部的浮动提示（走 (5,5) 0x103E），
    /// 这个是右侧从上往下落、带光圈、点一下弹对话框的那个公告图标。
    /// 通道还没定案，`interact::send_sys_notice` 会同时试 (1,13) 和 (2,13) 两条。
    pub(crate) fn bulletin(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：bulletin <角色> <文本>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        if request.args.len() < 2 {
            return Reply::error("usage", "用法：bulletin <角色> <文本>");
        }
        let text = request.args[1..].join(" ");
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmNotice {
                        actor_id,
                        text: text.clone(),
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法推公告");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("bulletin -> actor {actor_id}：{text}"))
    }

    /// 把一段原始字节直接推给角色（调试未知包格式用）。
    ///
    /// 用法：`raw <角色> <十六进制>`，例：`raw 16 02000D002C00`。
    /// 这条只为排查协议，不参与任何业务逻辑。
    pub(crate) fn raw(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：raw <角色> <hex>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        if request.args.len() < 2 {
            return Reply::error("usage", "用法：raw <角色> <hex>");
        }
        let hex: String = request.args[1..]
            .join("")
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        if hex.len() % 2 != 0 {
            return Reply::error("usage", "hex 长度必须是偶数");
        }
        let mut bytes = Vec::with_capacity(hex.len() / 2);
        let chars: Vec<char> = hex.chars().collect();
        for pair in chars.chunks(2) {
            let text: String = pair.iter().collect();
            let Ok(byte) = u8::from_str_radix(&text, 16) else {
                return Reply::error("usage", "hex 只能是 0-9a-fA-F");
            };
            bytes.push(byte);
        }
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmRaw {
                        actor_id,
                        bytes: bytes.clone(),
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法下发");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("raw -> actor {actor_id}，{} 字节", bytes.len()))
    }


    pub(crate) fn notice(&self, request: &Request) -> Reply {
        let Some(actor) = request.arg(0) else {
            return Reply::error("usage", "用法：notice <角色> <文本>");
        };
        let Ok(actor_id) = actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        if request.args.len() < 2 {
            return Reply::error("usage", "用法：notice <角色> <文本>");
        }
        // 第二个参数是系统消息类型。.1 客户端 ShowMessage 只认 0/1/2/3/4：
        // 0 = 浮动、3 = 下方黄字、4 = 聊天频道；7 和 12 走 default 直接丢弃。
        // 剩下的全部是文本 —— 文本里带空格也能整段保留。
        let Some(raw_type) = request.arg(1) else {
            return Reply::error("usage", "用法：notice <角色> <类型> <文本>");
        };
        let Ok(message_type) = raw_type.parse::<i32>() else {
            return Reply::error("usage", "第二个参数要是数字类型：0 浮动 / 3 下方黄字 / 4 聊天频道");
        };
        if request.args.len() < 3 {
            return Reply::error("usage", "用法：notice <角色> <类型> <文本>");
        }
        let text = request.args[2..].join(" ");
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Notice {
                        actor_id,
                        text: text.clone(),
                        message_type,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法发提示");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("notice -> actor {actor_id}：{text}"))
    }

    /// 把角色身上所有状态的剩余时间压到 N 秒。
    ///
    /// BUFF 规则里「剩余 5 分钟提醒一次」正常要等 25 分钟才看得到，压到 5 秒就能立刻验证。
    pub(crate) fn buffrush(&self, request: &Request) -> Reply {
        let Some(raw_actor) = request.arg(0) else {
            return Reply::error("usage", "用法：buffrush <角色> <剩余秒数>");
        };
        let Ok(actor_id) = raw_actor.parse::<i32>() else {
            return Reply::error("usage", "角色要是数字 actor id");
        };
        let Some(raw_seconds) = request.arg(1) else {
            return Reply::error("usage", "用法：buffrush <角色> <剩余秒数>");
        };
        let Ok(seconds) = raw_seconds.parse::<u32>() else {
            return Reply::error("usage", "剩余秒数要是非负整数");
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::BuffRush { actor_id, seconds })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法压缩状态");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!("buffrush -> actor {actor_id}：状态剩余压到 {seconds} 秒"))
    }

    /// 扣掉「上限 × 百分比」的血和蓝。
    ///
    /// 验回复药必须先让血蓝都不满：hp 命令只改下发值、服务端真血量还是满的，
    /// 喝药会被上限钳住；hurt 只能扣血、扣不了蓝。这条一次把两样都打下去，
    /// 而且按上限算，所以血满时也是稳定掉一半。
    pub(crate) fn drain(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("usage", "用法：drain <角色> [百分比 1..100，默认 50]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let percent: u32 = match request.arg(1) {
            Some(text) => match text.parse::<u32>() {
                Ok(value) if value >= 1 && value <= 100 => value,
                _ => {
                    return Reply::error("bad_args", format!("百分比必须是 1..100，收到 {text}"))
                }
            },
            None => 50,
        };
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::Drain { actor_id, percent })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法扣血蓝");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "drain {percent}% -> actor {actor_id}（已投递，血蓝各掉 {percent}% 上限）"
        ))
    }

}
