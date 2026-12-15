//! NPC 交互窗口（root 5 / main 9）：HTML 下发、点击上行分派、GM 面板。

use crate::session::AppState;
#[cfg(test)]
use crate::session::infra::codec::payload_to_command;
use crate::session::infra::send_via;
use crate::session::infra::encode_gbk;
use hx2_proto::thing::{CMD_ROOT_THING, THING_MAIN_INTERACT};
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

/// 子类型 0 = HTML 正文。
///
/// 依据 `InteractClient!sub_1000EC00` 的 `switch`：0 → `sub_10013010(v4)`（CInteractWindow
/// 的 HTML 渲染），1 → 任务窗口数据，2 → 任务窗口切页，5 → 技能学习窗口。
pub const INTERACT_SUBTYPE_HTML: u16 = 0;

/// 子类型 6 = 设置 460 窗口标题（**服务端自定义扩展，原厂没有**）。
///
/// 格式：`[u16 6][u16 len][GBK 标题]`，紧跟在 `[u16 5][u16 9]` 之后。
/// 客户端 `InteractClient.dll` 的 `(5,9)` 入口 `sub_1000EC00` 已被本地补丁
/// 插入一段 shellcode：识别子类型 6 时取出标题，调
/// `XGeneralMainWnd::SetWindowTextA`（窗口对象 vtable + 64）设置 460 窗口标题栏。
///
/// 补丁与还原见 `temp/InteractClient.orig.dll` / `temp/InteractClient.patched.dll`。
/// 原厂没有这条子类型，所以只在打过补丁的客户端上生效；未打补丁时客户端会走
/// switch 的 default 分支，静默忽略，不影响原厂行为。
pub const INTERACT_SUBTYPE_TITLE: u16 = 6;

/// 能和 NPC 对话的最大格距（切比雪夫距离，即 max(|dx|,|dy|)）。
///
/// 伪服 `authorize_npc_meet` 用的是 16 格，那是 `hx2_protocol_probe.py:2721` 抓包
/// 调出来的口径；但 16 格等于半个屏幕，2026-11-27 用户实测「从屏幕左下角都能和
/// 右上角的 NPC 对话」。
///
/// 用户要求**统一 4 格，不按 NPC 的 eyeshot 分档**（m18190 第 3 条），所以这里
/// 是固定值。`monster.cse` 的 eyeshot 列照常解析进 `MonsterTemplate`，留给以后
/// 怪物 AI 的索敌范围用，交互这里不用它。
pub const NPC_TALK_RANGE: i32 = 4;


/// 组一条 `(5,9,子类型 0) + HTML` 的交互窗口包。
///
/// 排布是 `[u16 root=5][u16 main=9][u16 子类型]` 直接接正文，**没有 uid 前缀**：
/// 客户端接收器 `sub_1000EC00(__int16 *a1, unsigned int n2)` 第一句就是
/// `v3 = *a1; v4 = a1 + 1; v5 = n2 - 2;`，把第一个 u16 当子类型、后面的当正文。
pub fn build_interact_html_packet(html: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(6 + html.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_INTERACT.to_le_bytes());
    packet.extend_from_slice(&INTERACT_SUBTYPE_HTML.to_le_bytes());
    packet.extend_from_slice(html);
    packet
}

/// 组一条 `(5,9,子类型 6) + [u16 len] + GBK 标题 + \0` 的窗口标题包。
///
/// **末尾的 \0 是必须的**：客户端补丁把标题指针直接交给
/// `XGeneralMainWnd::SetWindowTextA`，那是 C 字符串接口，按 \0 截断。
/// 2026-12-12 首版漏了这个 \0，标题栏「骑乘灵兽」后面拖出一串乱码
/// （读到了紧跟其后的正文包字节）。
pub fn build_interact_title_packet(title_gbk: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(9 + title_gbk.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_INTERACT.to_le_bytes());
    packet.extend_from_slice(&INTERACT_SUBTYPE_TITLE.to_le_bytes());
    packet.extend_from_slice(&(title_gbk.len() as u16).to_le_bytes());
    packet.extend_from_slice(title_gbk);
    packet.push(0);
    packet
}

/// 把交互窗口推给某个连接，并可选设置窗口标题。
///
/// 客户端解析 HTML 失败是**静默**的（`sub_1000D620` 返回 0，trace 里一个字都不打），
/// 所以这里把包长和正文首字节打出来，联调时靠日志二分。
///
/// `title` 为空串时不发标题包（保持原厂行为）；非空时**先发标题包再发正文**，
/// 客户端两个包按序处理，标题栏先变、内容随后刷新。
pub(crate) fn send_interact_html(
    peer: &str,
    title: &str,
    html: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if !title.is_empty() {
        let title_packet = build_interact_title_packet(&encode_gbk(title));
        send_via(writer, &title_packet)?;
        println!("[{peer}] 场景服 → (5,9,6) 窗口标题「{title}」");
    }
    let packet = build_interact_html_packet(html);
    send_via(writer, &packet)?;
    let head = html.first().copied().unwrap_or(0);
    println!(
        "[{peer}] 场景服 → (5,9) 交互窗口 包长={} 正文={} 字节 首字节={:#04X}",
        packet.len(),
        html.len(),
        head
    );
    Ok(())
}



/// 上行 `(5,9)` 的 body 拆成「子类型 + 剩余字节」。
pub struct ClientReply<'a> {
    pub subtype: u16,
    pub payload: &'a [u8],
}

pub fn parse_client_reply(body: &[u8]) -> Option<ClientReply<'_>> {
    if body.len() < 2 {
        return None;
    }
    Some(ClientReply {
        subtype: u16::from_le_bytes([body[0], body[1]]),
        payload: &body[2..],
    })
}

/// 需要「角色」作为第一个参数的 GM 动词。
///
/// 交互窗口里点链接的人就是角色本人，所以面板上的 href 只写 `gm:add 1900 5`，
/// 角色 id 由这里补进去 —— 不把角色名（可能是中文 GBK）写进 href。
const VERBS_NEEDING_ACTOR: [&str; 15] = [
    "add",
    "del",
    "drop",
    "level",
    "prop",
    "brush",
    "notice",
    "bulletin",
    "wear",
    "bag",
    "shop",
    "depot",
    "money",
    "speed",
    "gap",
];

/// 生成 GM 面板的 HTML（已转成 GBK 字节）。
///
/// `last_result` 是上一次点击的执行结果，空串表示刚打开。
/// GM 面板的 HTML。
///
/// 内容住在 server/data/html/gm/panel.html，改按钮文案或增删区块只改那个文件，
/// 存盘即生效（模板引擎带热重载）。这里只负责备料：上次命令的结果、两组灵珠的
/// 模板 ID 与职业名。
///
/// 为什么灵珠用「脚下掉落」而不是塞背包：珠子在 Medicament.cse 里叠放数量 = 1，
/// 一格一颗，塞背包会把格子占满，掉落盒更接近原厂。
///
///   普通 = 神灵珠 14031..14050（骑灵等级 1，20 级可用，寿命 50 那档）
///   高级 = 骑灵珠 14051..14150 的第 5 档（骑灵等级 5 = 神骏，70 级可用）
///          四职业的起点是 14071 / 14096 / 14121 / 14146（职业段 25、档段 5）
pub fn build_gm_panel_html(state: &Arc<AppState>, last_result: &str) -> Vec<u8> {
    render_gm_panel(&state.html, last_result)
}

/// 真正渲染的那一层。单独拆出来是为了让单测能只拿一个模板引擎就验证输出，
/// 不必为了测一段 HTML 去搭一个完整的 AppState。
fn render_gm_panel(engine: &crate::html::Engine, last_result: &str) -> Vec<u8> {
    let vars = crate::html::Vars::new()
        .text("result", last_result)
        .flag("has_result", !last_result.is_empty())
        .rows(
            "god_orbs",
            orb_rows(&[
                (14031, "逐日"),
                (14036, "水云"),
                (14041, "灵犀"),
                (14046, "遁血"),
            ]),
        )
        .rows(
            "riding_orbs",
            orb_rows(&[
                (14071, "逐日"),
                (14096, "水云"),
                (14121, "灵犀"),
                (14146, "遁血"),
            ]),
        );
    match engine.render("gm/panel", &vars) {
        Ok(html) => encode_gbk(&crate::html::kit::apply_layout(&html)),
        Err(error) => {
            println!("[html] 渲染 gm/panel 失败：{error}");
            encode_gbk(
                r#"<div width="720" height="680" left="80" top="40"><text color="255,120,120">GM 面板加载失败。</text><br></div>"#,
            )
        }
    }
}

/// 灵珠按钮的行数据：模板里写成 {{orb.id}} / {{orb.name}}。
fn orb_rows(items: &[(u32, &str)]) -> Vec<std::collections::HashMap<String, String>> {
    items
        .iter()
        .map(|(id, name)| {
            let mut row = std::collections::HashMap::new();
            row.insert("id".to_string(), id.to_string());
            row.insert("name".to_string(), name.to_string());
            row
        })
        .collect()
}

/// 从 0x1038 上行 body 解出 (uid_low, uid_high)。
///
/// 伪服 `hx2server/interaction.py:31` 的判据：`len(body) != 14` 直接拒 ——
/// 整包 14 = 6 头 + 8 body，所以到这一层 body 正好 8 字节。
pub(crate) fn parse_meet_uids(payload: &[u8]) -> Option<(u32, u32)> {
    if payload.len() < 8 {
        return None;
    }
    Some((
        u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]),
        u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]),
    ))
}



/// 把一条交互窗口命令交给 GM 能力层执行，返回给人看的一句话。
pub(crate) fn run_gm_command(state: &Arc<AppState>, actor_id: i32, text: &str) -> String {
    let parsed = match hx2_gm::parse_request(text, 4096) {
        Ok(Some(request)) => request,
        Ok(None) => return "（空命令）".to_string(),
        Err(error) => return format!("命令解析失败: {error}"),
    };
    let mut args = parsed.args;
    if VERBS_NEEDING_ACTOR.contains(&parsed.verb.as_str()) {
        args.insert(0, actor_id.to_string());
    }
    let request = hx2_gm::Request {
        verb: parsed.verb,
        args,
    };
    let handler = crate::session::contract::gm::DebugHandler::new(state.clone());
    match hx2_gm::GmHandler::handle(&handler, request) {
        hx2_gm::Reply::Ok(lines) => {
            if lines.is_empty() {
                "完成".to_string()
            } else {
                lines.join(" / ")
            }
        }
        hx2_gm::Reply::Err { code, message } => format!("失败 {code}: {message}"),
    }
}

#[cfg(test)]
mod bulletin_body_tests {
    use super::*;

    #[test]
    fn bulletin_body_layout_matches_client_reader() {
        // sub_1000FC70 的三个硬条件：总长 >= 45、body[0] == 0、
        // 总长 == u16(body[42..44]) + 44；body[41] == 2 才会进 CBulletinContainer::AddItem。
        let payload = encode_gbk("测试|http://127.0.0.1:8080/x.html");
        let mut body = vec![0u8; 44];
        body[41] = 2;
        body[42..44].copy_from_slice(&(payload.len() as u16).to_le_bytes());
        body.extend_from_slice(&payload);

        assert!(body.len() >= 0x2D, "总长必须 >= 45（sub_1000FC70 门槛）");
        assert_eq!(body[0], 0, "首字节 0 才进 sub_1000FC70");
        assert_eq!(
            body.len(),
            u16::from_le_bytes(body[42..44].try_into().unwrap()) as usize + 44,
            "总长必须 == body[42..44] + 44"
        );
        assert_eq!(body[41], 2, "body[41] == 2 才转发给 CBulletinContainer");
        assert_eq!(&body[44..], payload.as_slice(), "payload 从 body[44] 开始");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_proto::wire::THING_ACTION_HEAD_LEN;
    use crate::session::domain::item::depot::*;


    #[test]
    fn depot_packet_layout_matches_client_reader() {
        // 两条独立动作包（必须分两次写，客户端按「一次 recv 一条消息」切包）：
        //   包 1 = 14 头 + [u32 cmd=5][u32 x][u32 y]        （先设目标坐标）
        //   包 2 = 14 头 + [u32 cmd=0][56 字节参数]          （再开窗口）
        // 顺序反了就是「OnShow 拿到 0 → 定时器第一 tick 关窗」。
        let set_target = build_depot_set_target_packet(15, 0x0203_000D, 0);
        assert_eq!(
            set_target.len(),
            THING_ACTION_HEAD_LEN + 4 + DEPOT_CMD_SET_TARGET_LEN
        );

        // --- 包 1：CMD_SET_TARGET ---
        assert_eq!(&set_target[..4], &[5, 0, 5, 0], "包 1 root/main");
        assert_eq!(
            u64::from_le_bytes(set_target[4..12].try_into().unwrap()),
            15u64,
            "包 1 uid"
        );
        assert_eq!(
            u16::from_le_bytes(set_target[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "包 1 动作号"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[14..18].try_into().unwrap()),
            DEPOT_CMD_SET_TARGET,
            "包 1 命令号必须是 5"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[18..22].try_into().unwrap()),
            0x0203_000D,
            "包 1 目标 uid 低 32 位"
        );
        assert_eq!(
            u32::from_le_bytes(set_target[22..26].try_into().unwrap()),
            0,
            "包 1 目标 uid 高 32 位"
        );

        // --- 包 2：CMD_VIEW ---
        let packet = build_depot_open_packet(15, 0x0203_000D, 0, 1, 0);
        assert_eq!(
            packet.len(),
            THING_ACTION_HEAD_LEN + 4 + DEPOT_CMD_VIEW_LEN
        );
        assert_eq!(&packet[..4], &[5, 0, 5, 0], "包 2 root/main");
        assert_eq!(
            u64::from_le_bytes(packet[4..12].try_into().unwrap()),
            15u64,
            "包 2 uid"
        );
        assert_eq!(
            u16::from_le_bytes(packet[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "包 2 动作号"
        );
        // 命令号必须是 0（CMD_VIEW），>= 8 客户端直接不分发。
        assert_eq!(
            u32::from_le_bytes(packet[14..18].try_into().unwrap()),
            DEPOT_CMD_VIEW,
            "包 2 命令号"
        );
        let param = &packet[18..];
        assert_eq!(param.len(), DEPOT_CMD_VIEW_LEN);
        // payload[0]/[1] = NPC 的 8 字节 uid（低 32 位在前）
        assert_eq!(
            u32::from_le_bytes(param[0..4].try_into().unwrap()),
            0x0203_000D,
            "NPC uid 低 32 位"
        );
        assert_eq!(
            u32::from_le_bytes(param[4..8].try_into().unwrap()),
            0,
            "NPC uid 高 32 位"
        );
        for index in 0..DEPOT_CONTAINER_COUNT {
            let id_offset = 12 + 8 * index;
            let size_offset = 16 + 8 * index;
            let id = u32::from_le_bytes(param[id_offset..id_offset + 4].try_into().unwrap());
            assert_eq!(id, DEPOT_CONTAINER_ID_BASE + index as u32, "容器 id[{index}]");
            let size =
                u32::from_le_bytes(param[size_offset..size_offset + 4].try_into().unwrap());
            assert_eq!(size, DEPOT_PAGE_SIZE, "容器容量[{index}]");
        }
        assert_eq!(
            u32::from_le_bytes(param[52..56].try_into().unwrap()),
            1,
            "总页数"
        );
        assert_eq!(
            u32::from_le_bytes(param[8..12].try_into().unwrap()),
            0,
            "仓库金钱"
        );
    }

    #[test]
    fn depot_money_reply_layout_matches_client_handler() {
        // 客户端分发器剥掉 cmd 后把长度 +4 再交给 handler，handler 判 len < 8。
        // 所以 body 必须 12 字节（cmd + amount + ware_after），发 8 字节会读越界。
        let reply = build_depot_money_reply(15, DEPOT_CMD_SAVE_MONEY, 10000, 30000);
        assert_eq!(reply.len(), THING_ACTION_HEAD_LEN + 12);
        assert_eq!(&reply[..4], &[5, 0, 5, 0], "root/main");
        assert_eq!(
            u64::from_le_bytes(reply[4..12].try_into().unwrap()),
            15u64,
            "uid"
        );
        assert_eq!(
            u16::from_le_bytes(reply[12..14].try_into().unwrap()),
            DEPOT_ACTION_OPEN,
            "动作号 0x1047"
        );
        assert_eq!(
            u32::from_le_bytes(reply[14..18].try_into().unwrap()),
            DEPOT_CMD_SAVE_MONEY,
            "命令号"
        );
        assert_eq!(
            u32::from_le_bytes(reply[18..22].try_into().unwrap()),
            10000,
            "本次金额"
        );
        assert_eq!(
            u32::from_le_bytes(reply[22..26].try_into().unwrap()),
            30000,
            "仓库剩余"
        );
    }

    #[test]
    fn meet_payload_is_two_dwords() {
        // 伪服 interaction.py:20 的 pack("<HHHII", 5, 5, 0x1038, UID, 0) 去掉 6 字节头就是这 8 字节。
        let payload = [0x01, 0x00, 0x03, 0x02, 0, 0, 0, 0];
        assert_eq!(parse_meet_uids(&payload), Some((0x0203_0001, 0)));
        assert_eq!(parse_meet_uids(&payload[..4]), None);
    }

    #[test]
    fn packet_is_head_then_html_without_uid() {
        let packet = build_interact_html_packet(b"<window/>");
        // 6 字节头 + 正文，头是 root=5 / main=9 / 子类型=0。
        assert_eq!(&packet[..6], &[5, 0, 9, 0, 0, 0]);
        assert_eq!(&packet[6..], b"<window/>");
        assert_eq!(packet.len(), 6 + 9);
    }

    #[test]
    fn parses_reply_head_and_c_string() {
        // 实测原文：00 00 63 6D 64 5F 61 00 = 子类型 0 + "cmd_a" + NUL。
        let body = [0x00, 0x00, b'c', b'm', b'd', b'_', b'a', 0x00];
        let reply = parse_client_reply(&body).expect("8 字节 body 必然能解析");
        assert_eq!(reply.subtype, 0);
        assert_eq!(reply.payload, &[b'c', b'm', b'd', b'_', b'a', 0x00]);
        assert_eq!(payload_to_command(reply.payload), "cmd_a");
    }

    #[test]
    fn payload_to_command_decodes_gbk_href() {
        // 客户端把 href 按 GBK 原样回传：「下方黄字」= CF C2 B7 BD BB C6 D7 D6。
        let body = [
            0x00, 0x00, b'g', b'm', b':', b'n', b'o', b't', b'i', b'c', b'e', b' ', b'3', b' ',
            0xCF, 0xC2, 0xB7, 0xBD, 0xBB, 0xC6, 0xD7, 0xD6, 0x00,
        ];
        let reply = parse_client_reply(&body).expect("body 够长");
        assert_eq!(payload_to_command(reply.payload), "gm:notice 3 下方黄字");
    }

    #[test]
    fn depot_upgrade_prices_follow_the_four_tier_table() {
        // 用户 2026-12-03 定的档位：20 / 200 / 2000 / 5000 金，1 金 = 10000 铜。
        assert_eq!(depot_upgrade_cost(1), 200_000, "1→2 页 20 金");
        assert_eq!(depot_upgrade_cost(2), 2_000_000, "2→3 页 200 金");
        assert_eq!(depot_upgrade_cost(3), 20_000_000, "3→4 页 2000 金");
        assert_eq!(depot_upgrade_cost(4), 50_000_000, "4→5 页 5000 金");
        assert_eq!(depot_upgrade_cost(5), i64::MAX, "满级后没有下一档");
        assert_eq!(
            depot_upgrade_cost(0),
            depot_upgrade_cost(1),
            "等级 0 不该出现，按 1 级算"
        );
    }

    #[test]
    fn depot_page_size_matches_the_world_container() {
        // 开窗包里的容量必须和物品账本里的容器容量一致，否则客户端能放、
        // 服务端装不下（或者反过来）。
        assert_eq!(DEPOT_PAGE_SIZE, hx2_world::WAREHOUSE_PAGE_SLOT_COUNT);
        assert_eq!(DEPOT_PAGE_SIZE, 36, "用户实看一页 6x6 = 36 格");
    }

    #[test]
    fn depot_level_defaults_to_one_and_clamps_to_max() {
        let database = hx2_db::Database::open_in_memory().expect("内存库");
        // 这张表平时由 AppState::new 建，单测不走那条路径，手动补一份。
        hx2_db::session_tables::ensure_tables(database.connection());
        assert_eq!(depot_level_from(&database, 15), 1, "没记录过就是 1 级");
        hx2_db::session_tables::save_depot_level(database.connection(), 15, 3).expect("写等级");
        assert_eq!(depot_level_from(&database, 15), 3);
        // 库里被写进越界值（手工改库 / 老数据）时要夹回 1..=DEPOT_MAX_LEVEL，
        // 否则开窗包 param[48] 会发一个客户端容器数对不上的页数。
        database
            .connection()
            .execute("UPDATE actor_depot_settings SET depot_level = 99 WHERE actor_id = 15", [])
            .expect("写越界");
        assert_eq!(depot_level_from(&database, 15), DEPOT_MAX_LEVEL);
        database
            .connection()
            .execute("UPDATE actor_depot_settings SET depot_level = -3 WHERE actor_id = 15", [])
            .expect("写下界");
        assert_eq!(depot_level_from(&database, 15), 1);
    }

    #[test]
    fn panel_html_is_gbk_and_uses_div_container() {
        let engine = crate::html::Engine::load(crate::html::TEMPLATE_DIRECTORY, false)
            .expect("模板目录必须存在");
        let html = render_gm_panel(&engine, "");
        // GBK 里 `<` `<` 这些 ASCII 不变，首字节必须是 '<'（客户端硬校验）。
        assert_eq!(html.first().copied(), Some(b'<'));
        let text = String::from_utf8_lossy(&html);
        assert!(text.starts_with("<div "), "外层必须是 div，window 不递归子节点");
        // 中文必须真的变成 GBK 双字节，不能漏成 UTF-8 三字节。
        assert!(!html.windows(3).any(|w| w == [0xE6, 0x8E, 0xA7]));
    }
}
