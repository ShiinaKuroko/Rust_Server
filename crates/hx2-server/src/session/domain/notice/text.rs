//! 通知系统：屏幕飘字、上方公告位、系统消息与金钱文案。

use std::io;
use std::sync::mpsc::Sender;

use hx2_proto::msgid::msgid::CSC_SYSTEMMESSAGE;
use hx2_proto::wire::encode_thing_action;

use crate::session::infra::{encode_gbk, send_via};

/// 系统消息的类型：屏幕下方居中的黄色纯文本。原厂 Common/SysMessageDef.h 的 SMT_UNDER = 3。
///
/// 客户端 ChatClient 的 CSysMsgReceiver::ShowMessage 里 case SMT_UNDER: OnUnderMessage(pszText)，
/// 就是「无法使用 XXX」那种一行黄字，没有窗口、不进聊天频道。
/// 对比：SMT_FLOAT = 0 是屏幕中上部飘一下，SMT_SYSTEM = 7 才进聊天频道。
/// SMT_FLOAT：从画面下方往上飘的提示，用户 2026-11-28 明确要的就是这个。
///
/// 客户端 sub_1001C9D0(ShowMessage) 只认 0/1/2/3/4 五种，7 和 12 走 default:return。
pub(crate) const NOTICE_TYPE_FLOAT: i32 = 0;

/// 屏幕上方固定公告位（原厂 `SMT_HELP = 4`）。
///
/// 客户端 `sub_1001C9D0` 的 case 4 → `CPromptWnd::AddPrompt`（`ChatClient!0x1001AF60`），
/// 绑定 UI 资源 455「帮助提示栏」，rect `400,25,250,30` —— 就在屏幕上方正中。
/// 它把文本**按行切开逐行画**，所以可以发多行（用 `\n` 分隔）。
/// 这条通道专给「移动 gap 面板」用：要一块不飘走、能持续更新的固定区域。
pub(crate) const NOTICE_TYPE_HELP: i32 = 4;

/// 系统消息 body 的固定头长度：[类型][文本字节数] 各 4 字节。
///
/// .1 客户端 CSysMsgReceiver::OnAction（ChatClient!0x1001CB10）只读两段：
/// `nLen == [body+4] + 8` 且 `nLen >= 8`，然后从 body+8 拷 [body+4] 字节文本。
/// 原厂 SSysMessage 里的 nSoundID 这一版已被删掉 —— 多发 4 字节，整包静默丢弃。
pub(crate) const NOTICE_HEAD_LEN: usize = 8;

/// 屏幕飘一行字（通道 0 = 飘字）。
pub(crate) fn push_notice(writer: &Sender<Vec<u8>>, actor_id: i32, text: &str) -> io::Result<()> {
    push_system_message(writer, actor_id, NOTICE_TYPE_FLOAT, text)
}

/// 屏幕上方固定公告位（通道 4）。多行用 `\n` 分隔，`CPromptWnd` 会逐行画。
pub(crate) fn push_help_notice(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    text: &str,
) -> io::Result<()> {
    push_system_message(writer, actor_id, NOTICE_TYPE_HELP, text)
}

/// 把铜板数排成「X金X银X铜」。
///
/// 1 金 = 10000 铜，1 银 = 100 铜（用户 2026-12-01 定）。前导的 0 段省掉：
/// 45 铜只显示「45铜」，10000 铜显示「1金」，全 0 显示「0铜」。
///
/// 用户 2026-12-01 二次纠正：数字和单位之间**不要空格**，浮动提示本身
/// 就占一行宽，再塞空格会撑出可视区。
pub(crate) fn format_money(copper: u32) -> String {
    let gold = copper / 10_000;
    let silver = copper % 10_000 / 100;
    let rest = copper % 100;
    let mut parts: Vec<String> = Vec::with_capacity(3);
    if gold > 0 {
        parts.push(format!("{gold}金"));
    }
    if silver > 0 {
        parts.push(format!("{silver}银"));
    }
    if rest > 0 || parts.is_empty() {
        parts.push(format!("{rest}铜"));
    }
    parts.join("")
}

/// 金钱变动的一句话文案。
///
/// 用户 2026-12-01 要的两种句式：
/// - 进账：`{动作}获得1金23银45铜`（动作可以是掉落 / 出售 / 交易 / GM …）
/// - 出账：`{动作}消耗：1金23银45铜`（买入、修理）
pub(crate) fn money_message(action: &str, copper: u32, gained: bool) -> String {
    let amount = format_money(copper);
    if gained {
        format!("{action}获得{amount}")
    } else {
        format!("{action}消耗：{amount}")
    }
}

/// 组系统消息 body：[i32 类型][i32 文本字节数][GBK 文本]。
///
/// 抽成纯函数是为了让测试直接盯住「8 字节头」这条硬约束 —— 客户端
/// ChatClient!0x1001CB10 的判据是 `nLen == [body+4] + 8`，多一个字节都不行。
pub(crate) fn system_message_body(message_type: i32, text: &str) -> Vec<u8> {
    let gbk = crate::session::infra::encode_gbk(text);
    let mut body = Vec::with_capacity(NOTICE_HEAD_LEN + gbk.len());
    body.extend_from_slice(&message_type.to_le_bytes());
    body.extend_from_slice(&(gbk.len() as i32).to_le_bytes());
    body.extend_from_slice(&gbk);
    body
}

/// 发一条系统消息（SMT_*），客户端按 nType 决定投到哪个提示通道。
pub(crate) fn push_system_message(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    message_type: i32,
    text: &str,
) -> io::Result<()> {
    // .1 客户端 ChatClient!0x1001CB10 的判据是 `nLen == [body+4] + 8` 且 `nLen >= 8`，
    // 再从 body+8 拷 [body+4] 字节文本（上限 510）。原厂 SSysMessage 的 nSoundID 这一版
    // 已经被删掉，只剩 [类型][长度] 两段 —— 多发 4 字节就是整包静默丢弃。
    // [2026-11-28] 用户点了四次 GM 面板一次都没显示，就是因为这里还在按原厂 12 字节发。
    let body = system_message_body(message_type, text);
    let mut packet = vec![0u8; 32 + body.len()];
    let len = encode_thing_action(actor_id as i64, CSC_SYSTEMMESSAGE, &body, &mut packet).map_err(
        |error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("提示包组包失败: {error:?}"),
            )
        },
    )?;
    send_via(writer, &packet[..len])
}


/// 下发一条系统消息。
///
/// 包形状是 `[u16 root=2] + 44 字节头 + GBK 文本`，头里 `body[41]=2` 让客户端
/// 转给 `CBulletinContainer::AddItem`，`body[42..44]` 是文本字节数。
/// root 只发 2：场景服 sink 只订阅 2/5/8，这里塞 main 会被当类型字节丢掉。
pub(crate) fn send_sys_notice(
    peer: &str,
    text: &str,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let payload = encode_gbk(text);
    // 44 字节头 + payload。总长必定 >= 44，过得了 sub_1000F060 的 41 字节门槛。
    let mut body = vec![0u8; 44];
    body[41] = 2; // 转发到 CBulletinContainer::AddItem
    body[42..44].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    body.extend_from_slice(&payload);

    // sub_10013AD0 的 root<16 分支只剥 2 字节 root，handler 收到的首个 u16 就是
    // sub_1000F8B0 眼里的「类型字节」。所以这里绝不能再塞 main —— 塞了 main 低字节 13
    // 会大于 7，sub_1000F8B0 直接 return 0。root 只发 2：场景服 sink 只订阅 2/5/8。
    let mut packet = Vec::with_capacity(2 + body.len());
    packet.extend_from_slice(&2u16.to_le_bytes());
    packet.extend_from_slice(&body);
    send_via(writer, &packet)?;
    println!("[{peer}]   系统消息：{text}");
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_money_drops_leading_zero_segments() {
        assert_eq!(format_money(1_009_999), "100金99银99铜");
        assert_eq!(format_money(10_000), "1金");
        assert_eq!(format_money(12_345), "1金23银45铜");
        assert_eq!(format_money(45), "45铜");
        assert_eq!(format_money(0), "0铜");
    }

    #[test]
    fn money_message_uses_gain_and_spend_phrasings() {
        assert_eq!(
            money_message("掉落", 12_345, true),
            "掉落获得1金23银45铜"
        );
        assert_eq!(
            money_message("购买", 12_345, false),
            "购买消耗：1金23银45铜"
        );
    }

    #[test]
    fn system_message_body_is_eight_byte_head_plus_text() {
        let body = system_message_body(3, "满血");
        assert_eq!(body.len(), 12, "两个 DWORD 头 + GBK 文本（满血 = 4 字节）");
        let dword =
            |at: usize| i32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]]);
        assert_eq!(dword(0), 3, "SMT_UNDER 在 +0x00");
        assert_eq!(dword(4), 4, "文本字节数在 +0x04");
        assert_eq!(&body[8..], &[0xC2, 0xFA, 0xD1, 0xAA], "文本从 +0x08 起，GBK 编码");
        assert_eq!(
            body.len() as i32,
            dword(4) + 8,
            "客户端判据 nLen == [body+4] + 8 必须成立"
        );
    }
}
