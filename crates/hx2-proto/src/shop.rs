//! NPC 对话与商店的线格式。
//!
//! ## 证据来源
//!
//! docs/HX2/前人恢复工作区-协议与数据.md 第 3.4 节，以及
//! generated/legacy_trade_protocol_evidence.json（TradeClient.dll sha256
//! F8B42E699EB3E3CD48F4043BD6D011D35E7CE8F0C587273A80A1842445806DDA）。
//!
//! ## 两条完全不同的通道
//!
//! 1. **NPC 对话**：右键 NPC 上行 14 字节 (5,5,0x1038, uid_low, uid_high)；
//!    响应走 root=2 / main=13，body 是通用消息号 0 + 以 NUL 结尾的 GBK 文本。
//!    注意响应**不是** (5,6)，别搞混。
//! 2. **商店**：动作号 0x100D（**不是 HX3 的 0x0139**），payload 以 8 字节 NPC uid 开头，
//!    第 9 字节是命令 1..5，后面按命令各自展开。
//!
//! ## 商店的几个硬钳位
//!
//! - 类型数 type-count 钳到 7（客户端分派表只认 7 个类型）。
//! - 商品一页 16 个。
//! - 距离上限 NPC_TALK_TILE = 16（16 接受、17 拒绝，整数欧氏距离）。
//! - npc_shop.res 里没有 BindSell / CurrencyFormat / TypeID 字段，
//!   所以服务端这三项全发默认 0，所有商品归 type 0。

/// 右键/点选 NPC 的动作号。
pub const ACTION_MEET_MONSTER: u16 = 0x1038;
/// 右键 NPC 上行的总长度：动作头 14 字节。
pub const MEET_MONSTER_LEN: usize = 14;

/// NPC 对话文本响应的根消息号。
pub const CMD_ROOT_SELECTACTOR: u16 = 2;
/// NPC 对话文本响应的主消息号。
pub const TALK_MAIN_TEXT: u16 = 13;
/// 对话文本里的通用消息号（后面跟 GBK 文本）。
pub const TALK_GENERIC_MESSAGE: u32 = 0;

/// 商店动作号。
///
/// ## 2026-11-30 已作废，别再往这条路上写
///
/// `0x100D` 来自前人伪服（`docs/HX2/前人恢复工作区-协议与数据.md:234`），
/// 2026-11-30 用 capstone 扫了 `TradeClient.dll` 整个 `.text`（376,832 字节，
/// VA 0x10001000 起）：`0x100D` **0 处命中**、`0x1038` **0 处命中**、
/// `0x1045` **6 处命中**（全在 `sub_1001A970`~`sub_1001B0D0` 这 7 个函数里）。
///
/// 它还给的「分派表 0x100764F4：open=0x100017B4 / repair=0x10003719」也核过：
/// `0x100017B4` 落在 `sub_10001770`（`CActorTradeWnd` 构造函数，全是 vftable 赋值），
/// `0x10003719` 落在 `sub_10003610`（`CAccountSpace<32,32,1,1>` 构造函数），
/// `0x100092FE` 不在任何函数体内。那套资料大概率是 HX3 的。
///
/// 真消息号见 [`ACTION_NPC_TRADE`]。
pub const ACTION_SHOP: u16 = 0x100D;

/// 客户端 `CNpcTrade` 真正注册的商店动作号。
///
/// 证据：`TradeClient!sub_1001B0D0`（= `CNpcTrade::Register`）调
/// `(注册函数)(sink, handler, 4165, 3, 0, "CNpcTrade::OnAction")` ⇒ event_id = 0x1045、channel = 3。
/// 四个上行构造函数（`sub_1001A970/1001AAA0/1001AC00/1001AD60`）里立即数 `4165` 也全部落在这里。
pub const ACTION_NPC_TRADE: u16 = 0x1045;

/// 商店包的外层 main。客户端自己的上行包写的也是 5（`v8[1] = 5`）。
pub const NPC_TRADE_MAIN: u16 = 5;

/// 客户端 `CNpcTrade::OnAction` 认的子命令：打开商店窗口。
///
/// 客户端 `sub_1001AEB0` 读 `subcmd = v6[2]`（u32）后查表 `dword_1007987C`：
/// `[0] = sub_1001B280`（打开）、`[2] = sub_1001B310`、`[4] = sub_1001B4A0`、`[3/6/7]` 为空。
pub const NPC_TRADE_SUBCMD_OPEN: u32 = 0;

/// 组「打开商店」下行包（26 字节）。
///
/// 线格式（全部小端）：
/// ```text
/// u16 root        = 5
/// u16 main        = 5
/// u16 action      = 0x1045
/// u32 npc_uid_low         ┐ 客户端 `OnAction` 读成 field0 / field1
/// u32 npc_uid_high        ┘
/// u32 subcmd      = 0     ⇒ 分派到 sub_1001B280
/// u32 arg_a               ┐ sub_1001B280 读成 a2[0] / a2[1]，
/// u32 arg_b               ┘ 然后 sub_1001CF00(a, b, 0) → sub_1001E150(a, b)
/// ```
///
/// `arg_a` / `arg_b` 的语义还没定：`sub_1001E150` 里 `a` 是容器查找键、`b` 是参数。
/// 先用 GM 命令 `shop` 把两者当旋钮试，不写死。
pub fn encode_npc_trade_open(
    actor_id: i32,
    npc_uid_low: u32,
    npc_uid_high: u32,
    arg_a: u32,
    arg_b: u32,
) -> Vec<u8> {
    // 动作号必须在 u64 uid 之后 —— 客户端所有动作包都走同一个 14 字节头
    // （SC_THING_ACTION_HEAD = [u16 root][u16 main][u64 uid][u16 sub_msgid]），
    // 0x103E 系统消息、0x1047 仓库窗口能通都是因为它用 encode_thing_action 封的。
    //
    // body 20 字节，布局由 `CNpcTrade::OnAction`（TradeClient!sub_1001AEB0）钉死：
    //   if (v6 && n0xC >= 0xC) {          // 至少 12 字节
    //       this[3] = v6[0]; this[4] = v6[1];   // 前 8 字节原样存起来
    //       v6 += 2; n0xC -= 8;
    //       subcmd = *v6++; n0xC -= 4;          // 第 9..12 字节
    //       handler[subcmd](v6, n0xC);          // 剩下的当子体
    //   }
    // 而 handler 0（sub_1001B280）自己再要求子体 >= 8 字节，读 a2[0]/a2[1]。
    // 所以 [f0][f1][subcmd][A][B] 缺一不可，12 字节的 [subcmd][A][B] 会变成
    // f0=0/f1=A/subcmd=B/子体长度 0，handler 判 n8 >= 8 失败直接什么都不做。
    // 头里的 u64 uid 必须是**自己**（0x103E 系统消息、0x1047 仓库窗口都是 actor_id，
    // 这两条链路真机已验证能通）。NPC 的 uid 放在 body 的 f0/f1 里 ——
    // 客户端上行 0x1045 的模板正是「6 字节分发头 + this+8 的 8 字节（NPC uid）+ subcmd」，
    // 也就是 f0/f1 本来就是 NPC 身份，不是包头的会话身份。
    let mut body = Vec::with_capacity(20);
    body.extend_from_slice(&npc_uid_low.to_le_bytes());
    body.extend_from_slice(&npc_uid_high.to_le_bytes());
    body.extend_from_slice(&NPC_TRADE_SUBCMD_OPEN.to_le_bytes());
    body.extend_from_slice(&arg_a.to_le_bytes());
    body.extend_from_slice(&arg_b.to_le_bytes());
    let mut out = vec![0u8; 32 + body.len()];
    let len = crate::wire::encode_thing_action(i64::from(actor_id), ACTION_NPC_TRADE, &body, &mut out)
        .expect("32 + 20 字节缓冲足够容纳 14 字节动作头");
    out.truncate(len);
    out
}

/// 商店命令：打开。
pub const SHOP_COMMAND_OPEN: u8 = 1;
/// 商店命令：翻页查看。
pub const SHOP_COMMAND_VIEW: u8 = 2;
/// 商店命令：购买。
pub const SHOP_COMMAND_BUY: u8 = 3;
/// 商店命令：出售。
pub const SHOP_COMMAND_SALE: u8 = 4;
/// 商店命令：修理。
pub const SHOP_COMMAND_REPAIR: u8 = 5;

/// 商店类型最多几个。
pub const SHOP_MAX_TYPES: usize = 7;
/// 每页商品数。
pub const SHOP_GOODS_PER_PAGE: usize = 16;
/// NPC 交互距离上限（格）。
pub const NPC_TALK_TILE: i32 = 16;

/// NPC uid 在外层上的字节数。
pub const SHOP_UID_LEN: usize = 8;
/// open 请求长度：uid(8) + cmd(1)。
pub const SHOP_OPEN_REQUEST_LEN: usize = SHOP_UID_LEN + 1;
/// view 请求长度：uid(8) + cmd(1) + type:i32 + page:i32。
pub const SHOP_VIEW_REQUEST_LEN: usize = SHOP_UID_LEN + 1 + 4 + 4;
/// buy 请求里 uid 与 cmd 之后的部分：type:i32 + goods:i32 + quantity:i32。
pub const SHOP_BUY_TAIL_LEN: usize = 12;
/// buy 请求总长。
pub const SHOP_BUY_REQUEST_LEN: usize = SHOP_UID_LEN + 1 + SHOP_BUY_TAIL_LEN;

/// 一次商店请求。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopRequest {
    Open,
    View {
        type_id: i32,
        page: i32,
    },
    Buy {
        type_id: i32,
        goods_id: i32,
        quantity: i32,
    },
    /// 出售与修理的其余字段还没有证据，这里只保留命令本身，
    /// 让调用方能把包认出来并记日志，而不是当成未知包丢掉。
    Unsupported {
        command: u8,
    },
}

impl ShopRequest {
    pub fn command(&self) -> u8 {
        match self {
            ShopRequest::Open => SHOP_COMMAND_OPEN,
            ShopRequest::View { .. } => SHOP_COMMAND_VIEW,
            ShopRequest::Buy { .. } => SHOP_COMMAND_BUY,
            ShopRequest::Unsupported { command } => *command,
        }
    }
}

/// 把客户端上行的商店包拆成 NPC uid 与命令。
///
/// 返回 None 表示长度不够或命令不认识。
pub fn decode_shop_request(body: &[u8]) -> Option<(u64, ShopRequest)> {
    if body.len() < SHOP_OPEN_REQUEST_LEN {
        return None;
    }
    let uid = u64::from_le_bytes([
        body[0], body[1], body[2], body[3], body[4], body[5], body[6], body[7],
    ]);
    let command = body[8];
    let rest = &body[SHOP_UID_LEN + 1..];
    let request = match command {
        SHOP_COMMAND_OPEN => ShopRequest::Open,
        SHOP_COMMAND_VIEW => {
            if rest.len() < 8 {
                return None;
            }
            ShopRequest::View {
                type_id: i32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]),
                page: i32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]),
            }
        }
        SHOP_COMMAND_BUY => {
            if rest.len() < SHOP_BUY_TAIL_LEN {
                return None;
            }
            ShopRequest::Buy {
                type_id: i32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]),
                goods_id: i32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]),
                quantity: i32::from_le_bytes([rest[8], rest[9], rest[10], rest[11]]),
            }
        }
        other => ShopRequest::Unsupported { command: other },
    };
    Some((uid, request))
}

/// 组 open 响应。
///
/// type_ids 超过 7 个会被截断到 7 个（客户端只认 7 个类型）。
pub fn encode_shop_open_response(bind_sell: i32, currency_format: i32, type_ids: &[i32]) -> Vec<u8> {
    let count = type_ids.len().min(SHOP_MAX_TYPES);
    let mut out = Vec::with_capacity(1 + 4 + 4 + 4 + count * 4);
    out.push(SHOP_COMMAND_OPEN);
    out.extend_from_slice(&bind_sell.to_le_bytes());
    out.extend_from_slice(&currency_format.to_le_bytes());
    out.extend_from_slice(&(count as i32).to_le_bytes());
    for type_id in &type_ids[..count] {
        out.extend_from_slice(&type_id.to_le_bytes());
    }
    out
}

/// 组 view 响应。
///
/// goods_ids 超过 16 个会被截断（一页 16 个）；负页码钳到 0。
pub fn encode_shop_view_response(
    page_count: i32,
    page: i32,
    type_id: i32,
    goods_ids: &[i32],
) -> Vec<u8> {
    let count = goods_ids.len().min(SHOP_GOODS_PER_PAGE);
    let page = page.max(0);
    let mut out = Vec::with_capacity(1 + 4 + 4 + 4 + 4 + count * 4);
    out.push(SHOP_COMMAND_VIEW);
    out.extend_from_slice(&page_count.to_le_bytes());
    out.extend_from_slice(&page.to_le_bytes());
    out.extend_from_slice(&type_id.to_le_bytes());
    out.extend_from_slice(&(count as i32).to_le_bytes());
    for goods_id in &goods_ids[..count] {
        out.extend_from_slice(&goods_id.to_le_bytes());
    }
    out
}

/// 组 buy 响应。
///
/// 与请求不同，响应里 uid 是拆成两个 u32 放在最前面，命令跟在后面，
/// 然后是 goods_id / quantity / paid_amount。
pub fn encode_shop_buy_response(
    npc_uid_low: u32,
    npc_uid_high: u32,
    goods_id: i32,
    quantity: i32,
    paid_amount: i32,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 4 + 1 + 4 + 4 + 4);
    out.extend_from_slice(&npc_uid_low.to_le_bytes());
    out.extend_from_slice(&npc_uid_high.to_le_bytes());
    out.push(SHOP_COMMAND_BUY);
    out.extend_from_slice(&goods_id.to_le_bytes());
    out.extend_from_slice(&quantity.to_le_bytes());
    out.extend_from_slice(&paid_amount.to_le_bytes());
    out
}

/// 解析 open 响应（自测用）。
pub fn decode_shop_open_response(body: &[u8]) -> Option<(i32, i32, Vec<i32>)> {
    if body.len() < 1 + 4 + 4 + 4 || body[0] != SHOP_COMMAND_OPEN {
        return None;
    }
    let bind_sell = i32::from_le_bytes([body[1], body[2], body[3], body[4]]);
    let currency_format = i32::from_le_bytes([body[5], body[6], body[7], body[8]]);
    let count = i32::from_le_bytes([body[9], body[10], body[11], body[12]]);
    if count < 0 || count as usize > SHOP_MAX_TYPES {
        return None;
    }
    let needed = 13 + count as usize * 4;
    if body.len() < needed {
        return None;
    }
    let mut type_ids = Vec::with_capacity(count as usize);
    for index in 0..count as usize {
        let base = 13 + index * 4;
        type_ids.push(i32::from_le_bytes([
            body[base],
            body[base + 1],
            body[base + 2],
            body[base + 3],
        ]));
    }
    Some((bind_sell, currency_format, type_ids))
}

/// 组 NPC 对话文本响应：root=2 / main=13 / 通用消息号 0 / NUL 结尾的 GBK 字节。
///
/// 文本本身是 GBK，不能在这里做 UTF-8 转换（转换在调用方边界做）。
/// 末尾的 NUL 是协议的一部分，不能省。
pub fn encode_talk_text(root: u16, main: u16, gbk_text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 4 + gbk_text.len() + 1);
    out.extend_from_slice(&root.to_le_bytes());
    out.extend_from_slice(&main.to_le_bytes());
    out.extend_from_slice(&TALK_GENERIC_MESSAGE.to_le_bytes());
    out.extend_from_slice(gbk_text);
    out.push(0);
    out
}

/// 整数欧氏距离平方，用于距离闸（避免开方）。
pub fn distance_squared(ax: i32, ay: i32, bx: i32, by: i32) -> i32 {
    let dx = ax - bx;
    let dy = ay - by;
    dx * dx + dy * dy
}

/// 是否在 NPC 交互距离内（含边界，距离 16 接受、17 拒绝）。
pub fn within_talk_range(ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    let limit = NPC_TALK_TILE;
    distance_squared(ax, ay, bx, by) <= limit * limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meet_monster_is_fourteen_bytes_with_uid_at_offset_four() {
        assert_eq!(MEET_MONSTER_LEN, 14);
        assert_eq!(ACTION_MEET_MONSTER, 0x1038);
        // 动作头：root(2) + main(2) + uid(8) + action(2)
        assert_eq!(4 + 8 + 2, MEET_MONSTER_LEN);
    }

    #[test]
    fn shop_commands_are_one_through_five() {
        assert_eq!(SHOP_COMMAND_OPEN, 1);
        assert_eq!(SHOP_COMMAND_VIEW, 2);
        assert_eq!(SHOP_COMMAND_BUY, 3);
        assert_eq!(SHOP_COMMAND_SALE, 4);
        assert_eq!(SHOP_COMMAND_REPAIR, 5);
        // 不是 HX3 的 0x0139
        assert_ne!(ACTION_SHOP, 0x0139);
        assert_eq!(ACTION_SHOP, 0x100D);
    }

    #[test]
    fn decodes_open_request() {
        let mut body = Vec::new();
        body.extend_from_slice(&0x0002_0001_0000_0003u64.to_le_bytes());
        body.push(SHOP_COMMAND_OPEN);
        assert_eq!(body.len(), SHOP_OPEN_REQUEST_LEN);
        let (uid, request) = decode_shop_request(&body).expect("应当能解");
        assert_eq!(uid, 0x0002_0001_0000_0003);
        assert_eq!(request, ShopRequest::Open);
    }

    #[test]
    fn decodes_view_request() {
        let mut body = Vec::new();
        body.extend_from_slice(&7u64.to_le_bytes());
        body.push(SHOP_COMMAND_VIEW);
        body.extend_from_slice(&2i32.to_le_bytes());
        body.extend_from_slice(&1i32.to_le_bytes());
        assert_eq!(body.len(), SHOP_VIEW_REQUEST_LEN);
        let (uid, request) = decode_shop_request(&body).unwrap();
        assert_eq!(uid, 7);
        assert_eq!(request, ShopRequest::View { type_id: 2, page: 1 });
    }

    #[test]
    fn decodes_buy_request_with_three_i32_tail() {
        let mut body = Vec::new();
        body.extend_from_slice(&9u64.to_le_bytes());
        body.push(SHOP_COMMAND_BUY);
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&1001i32.to_le_bytes());
        body.extend_from_slice(&3i32.to_le_bytes());
        assert_eq!(body.len(), SHOP_BUY_REQUEST_LEN);
        let (uid, request) = decode_shop_request(&body).unwrap();
        assert_eq!(uid, 9);
        assert_eq!(
            request,
            ShopRequest::Buy {
                type_id: 0,
                goods_id: 1001,
                quantity: 3
            }
        );
    }

    #[test]
    fn short_or_truncated_requests_are_rejected() {
        assert!(decode_shop_request(&[0u8; 8]).is_none());
        // view 但 type/page 不全
        let mut short_view = vec![0u8; SHOP_UID_LEN];
        short_view.push(SHOP_COMMAND_VIEW);
        assert!(decode_shop_request(&short_view).is_none());
        // buy 但数量不全
        let mut short_buy = vec![0u8; SHOP_UID_LEN];
        short_buy.push(SHOP_COMMAND_BUY);
        short_buy.extend_from_slice(&[0u8; 8]);
        assert!(decode_shop_request(&short_buy).is_none());
    }

    #[test]
    fn unknown_command_is_kept_for_logging() {
        let mut body = vec![0u8; SHOP_UID_LEN];
        body.push(99);
        let (_, request) = decode_shop_request(&body).unwrap();
        assert_eq!(request, ShopRequest::Unsupported { command: 99 });
        assert_eq!(request.command(), 99);
    }

    #[test]
    fn open_response_clamps_type_count_to_seven() {
        let types = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let body = encode_shop_open_response(0, 0, &types);
        // 1 + 4 + 4 + 4 + 7*4
        assert_eq!(body.len(), 13 + SHOP_MAX_TYPES * 4);
        let (bind_sell, currency, decoded) = decode_shop_open_response(&body).unwrap();
        assert_eq!(bind_sell, 0);
        assert_eq!(currency, 0);
        assert_eq!(decoded, vec![1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(decoded.len(), SHOP_MAX_TYPES);
    }

    #[test]
    fn view_response_clamps_to_one_page_and_non_negative_page() {
        let goods: Vec<i32> = (0..20).collect();
        let body = encode_shop_view_response(3, -5, 0, &goods);
        assert_eq!(body.len(), 1 + 4 + 4 + 4 + 4 + SHOP_GOODS_PER_PAGE * 4);
        assert_eq!(body[0], SHOP_COMMAND_VIEW);
        // page 被钳到 0
        assert_eq!(i32::from_le_bytes(body[5..9].try_into().unwrap()), 0);
        assert_eq!(
            i32::from_le_bytes(body[13..17].try_into().unwrap()) as usize,
            SHOP_GOODS_PER_PAGE
        );
    }

    #[test]
    fn buy_response_puts_uid_first_then_command() {
        let body = encode_shop_buy_response(0x1122_3344, 0x5566_7788, 1001, 3, 300);
        assert_eq!(body.len(), 21);
        assert_eq!(u32::from_le_bytes(body[0..4].try_into().unwrap()), 0x1122_3344);
        assert_eq!(u32::from_le_bytes(body[4..8].try_into().unwrap()), 0x5566_7788);
        assert_eq!(body[8], SHOP_COMMAND_BUY);
        assert_eq!(i32::from_le_bytes(body[9..13].try_into().unwrap()), 1001);
        assert_eq!(i32::from_le_bytes(body[13..17].try_into().unwrap()), 3);
        assert_eq!(i32::from_le_bytes(body[17..21].try_into().unwrap()), 300);
    }

    #[test]
    fn talk_text_is_root_main_generic_then_nul_terminated_gbk() {
        // GBK "你好" = C4 E3 BA C3
        let body = encode_talk_text(CMD_ROOT_SELECTACTOR, TALK_MAIN_TEXT, &[0xC4, 0xE3, 0xBA, 0xC3]);
        assert_eq!(u16::from_le_bytes([body[0], body[1]]), 2);
        assert_eq!(u16::from_le_bytes([body[2], body[3]]), 13);
        assert_eq!(u32::from_le_bytes(body[4..8].try_into().unwrap()), 0);
        assert_eq!(&body[8..12], &[0xC4, 0xE3, 0xBA, 0xC3]);
        assert_eq!(*body.last().unwrap(), 0, "必须以 NUL 结尾");
    }

    #[test]
    fn talk_range_accepts_sixteen_and_rejects_seventeen() {
        assert!(within_talk_range(0, 0, 16, 0));
        assert!(!within_talk_range(0, 0, 17, 0));
        assert!(within_talk_range(0, 0, 0, 16));
        assert!(!within_talk_range(0, 0, 17, 1));
        // 12-12-... 勾股数：20 格的欧氏距离超过 16
        assert!(!within_talk_range(0, 0, 12, 12));
        assert!(within_talk_range(150, 285, 150, 285));
        assert_eq!(distance_squared(0, 0, 3, 4), 25);
    }

    #[test]
    fn decodes_client_buy_and_sell_packets() {
        let npc_uid = 0x0000_0000_0203_0001u64;
        let mut buy = vec![5, 0, 5, 0, 0x45, 0x10];
        buy.extend_from_slice(&npc_uid.to_le_bytes());
        buy.extend_from_slice(&1u32.to_le_bytes());
        buy.extend_from_slice(&1912u32.to_le_bytes());
        buy.extend_from_slice(&2u32.to_le_bytes());
        assert_eq!(buy.len(), 26);
        let (uid, request) = decode_npc_trade_request(&buy).unwrap();
        assert_eq!(uid, npc_uid);
        assert_eq!(request, NpcTradeRequest::Buy { goods_id: 1912, count: 2 });

        let mut sell = vec![5, 0, 5, 0, 0x45, 0x10];
        sell.extend_from_slice(&npc_uid.to_le_bytes());
        sell.extend_from_slice(&2u32.to_le_bytes());
        sell.extend_from_slice(&0x0008_0004_586F_DE09u64.to_le_bytes());
        sell.extend_from_slice(&995u32.to_le_bytes());
        assert_eq!(sell.len(), 30);
        let (uid, request) = decode_npc_trade_request(&sell).unwrap();
        assert_eq!(uid, npc_uid);
        assert_eq!(request, NpcTradeRequest::Sell { uid: 0x0008_0004_586F_DE09, count: 995 });
    }

    #[test]
    fn trade_result_packet_is_38_bytes() {
        let packet = encode_npc_trade_result(15, 0x0203_0001, 0, NPC_TRADE_SUBCMD_BUY, 2, 3, 20);
        assert_eq!(packet.len(), 38);
        assert_eq!(&packet[0..2], &5u16.to_le_bytes());
        assert_eq!(&packet[4..12], &15u64.to_le_bytes());
        assert_eq!(&packet[12..14], &0x1045u16.to_le_bytes());
        assert_eq!(&packet[14..18], &0x0203_0001u32.to_le_bytes());
        assert_eq!(&packet[18..22], &0u32.to_le_bytes());
        assert_eq!(&packet[22..26], &1u32.to_le_bytes());
        assert_eq!(&packet[26..30], &2u32.to_le_bytes(), "goods_id");
        assert_eq!(&packet[30..34], &3u32.to_le_bytes(), "count");
        assert_eq!(&packet[34..38], &20u32.to_le_bytes(), "amount");
    }
}

/// 客户端 0x1045 子命令：购买（子体 [u32 goods_id][u32 count]）。
pub const NPC_TRADE_SUBCMD_BUY: u32 = 1;
/// 客户端 0x1045 子命令：出售（子体 [u64 item_uid][u32 count]）。
pub const NPC_TRADE_SUBCMD_SELL: u32 = 2;
/// 客户端 0x1045 子命令：修理（子体 [u64 item_uid]，0 表示全部修理）。
pub const NPC_TRADE_SUBCMD_REPAIR: u32 = 3;

/// 客户端上行的 0x1045 商店请求。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcTradeRequest {
    Open,
    Buy { goods_id: u32, count: u32 },
    Sell { uid: u64, count: u32 },
    Repair { uid: u64 },
}

/// 解析客户端上行的 0x1045 整包。
///
/// 上行与下行线格式不同：动作号紧跟 6 字节分发头
/// `[u16 root=5][u16 main=5][u16 action=0x1045][u64 npc_uid][u32 subcmd][子体]`，
/// 没有下行那种 14 字节动作头的自报 uid 字段（见 2026-12-01 真机买/卖包）。
pub fn decode_npc_trade_request(packet: &[u8]) -> Option<(u64, NpcTradeRequest)> {
    if packet.len() < 18 {
        return None;
    }
    let root = u16::from_le_bytes([packet[0], packet[1]]);
    let main = u16::from_le_bytes([packet[2], packet[3]]);
    let action = u16::from_le_bytes([packet[4], packet[5]]);
    if root != 5 || main != NPC_TRADE_MAIN || action != ACTION_NPC_TRADE {
        return None;
    }
    let npc_uid = u64::from_le_bytes([
        packet[6], packet[7], packet[8], packet[9], packet[10], packet[11], packet[12], packet[13],
    ]);
    let subcmd = u32::from_le_bytes([packet[14], packet[15], packet[16], packet[17]]);
    let request = match subcmd {
        NPC_TRADE_SUBCMD_OPEN => NpcTradeRequest::Open,
        NPC_TRADE_SUBCMD_BUY => {
            if packet.len() < 26 {
                return None;
            }
            NpcTradeRequest::Buy {
                goods_id: u32::from_le_bytes([packet[18], packet[19], packet[20], packet[21]]),
                count: u32::from_le_bytes([packet[22], packet[23], packet[24], packet[25]]),
            }
        }
        NPC_TRADE_SUBCMD_SELL => {
            if packet.len() < 30 {
                return None;
            }
            NpcTradeRequest::Sell {
                uid: u64::from_le_bytes([
                    packet[18], packet[19], packet[20], packet[21], packet[22], packet[23],
                    packet[24], packet[25],
                ]),
                count: u32::from_le_bytes([packet[26], packet[27], packet[28], packet[29]]),
            }
        }
        NPC_TRADE_SUBCMD_REPAIR => {
            if packet.len() < 26 {
                return None;
            }
            NpcTradeRequest::Repair {
                uid: u64::from_le_bytes([
                    packet[18], packet[19], packet[20], packet[21], packet[22], packet[23],
                    packet[24], packet[25],
                ]),
            }
        }
        _ => return None,
    };
    Some((npc_uid, request))
}

/// 组 0x1045 买卖结果包（14 字节动作头 + 24 字节体）。
///
/// 客户端 `sub_1001B310`（买）/`sub_1001B4A0`（卖）在 OnAction 剥掉
/// `[u64 npc_uid][u32 subcmd]` 后，把剩余三字当作
/// `[u32 goods_id][u32 count][u32 amount]`：goods_id 查物品名，count 是数量，amount 是金额。
/// `npc_uid_low/high` 必须与开窗时一致。
pub fn encode_npc_trade_result(
    actor_id: i32,
    npc_uid_low: u32,
    npc_uid_high: u32,
    subcmd: u32,
    goods_id: u32,
    count: u32,
    amount: u32,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(24);
    body.extend_from_slice(&npc_uid_low.to_le_bytes());
    body.extend_from_slice(&npc_uid_high.to_le_bytes());
    body.extend_from_slice(&subcmd.to_le_bytes());
    body.extend_from_slice(&goods_id.to_le_bytes());
    body.extend_from_slice(&count.to_le_bytes());
    body.extend_from_slice(&amount.to_le_bytes());
    let mut out = vec![0u8; 32 + body.len()];
    let len = crate::wire::encode_thing_action(
        i64::from(actor_id),
        ACTION_NPC_TRADE,
        &body,
        &mut out,
    )
    .expect("32 + 24 字节缓冲足够容纳 14 字节动作头");
    out.truncate(len);
    out
}
