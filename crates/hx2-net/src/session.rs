//! 单连接的登录状态机。
//!
//! 源码依据：`SrcServer/GameServer/` 的 ConnectStateSink.cpp（OnAccept:33-93 / InitUser:122-146）、
//! LoginStateSink.cpp（StartConnectSink:137-175 / OnRecv:46-116 / InterpretMac:292-394）、
//! RunStateSink.cpp（OnRecv:47-94）、LogoutStateSink.cpp（OnRecv:44-46）。
//!
//! 状态迁移：建连 → Login → 收到 337 字节 MAC 包 → 等 Vestibule 回包（通过 → Running，失败 → Close）；
//! Login 态的包长度/根命令不符 → Ignored；Running → Logout 之后不再收。
//!
//! 三处与 C 不同（都是修 bug）：① interpretMac 先判 nLen == 337 再切片，不越界；
//! ② RunStateSink::OnRecv 先判 nLen >= 2；③ 150 秒存档检查拆成 `should_auto_save` 由 tick 调，避免收包与计时耦合。

use hx2_proto::simple_crypt::{decrypt_single_xor, LOGIN_MAC_XOR_ADD, LOGIN_MAC_XOR_START};

// 消息键常量（Common/DMsgKeyRoot.h、Common/DMsgKeyMain.h）

pub const CMD_ROOT_SELECTACTOR: u16 = 0x0002;  // CMD_ROOT_SELECTACTOR：选角阶段的所有包。
pub const CMD_ROOT_THING: u16 = 0x0005;  // CMD_ROOT_THING：进入场景后所有与实体相关的包。
pub const CMD_ROOT_INITIALIZE: u16 = 0x0016;  // CMD_ROOT_INITIALIZE：连上后的第一包，服务器参数。

pub const ROOTSELECTACTOR_SC_MAIN_ENTERCODE: u16 = 5;  // ROOTSELECTACTOR_SC_MAIN_ENTERCODE：服务器下发验证券。
pub const ROOTSELECTACTOR_CS_MAIN_MAC: u16 = 6;  // ROOTSELECTACTOR_CS_MAIN_MAC：客户端回传加密的 MAC 包。

pub const CS_SELECTACTOR_HEAD_LEN: usize = 4;  // sizeof(CS_SELECTACTOR_HEAD)：只有 m_wKeyRoot + m_wKeyMain 两个 WORD。
pub const CS_SELECTACTOR_MAC_HEAD_LEN: usize = 337;  // sizeof(CS_SELECTACTOR_MAC_HEAD)：337 字节（偏移见 LoginMac）。
pub const SC_SELECTACTOR_ENTERCODE_LEN: usize = 8;  // sizeof(SC_SELECTACTOR_ENTERCODE)：头 4 字节 + m_dwEnterCode。
pub const SC_INITIALIZE_MSGFORMAT_LEN: usize = 18;  // sizeof(SC_INITIALIZE_MSGFORMAT)：WORD m_wKeyRoot + 4 个 BOOL（Common/DErrorCode.h:116-126）。

pub const AUTO_SAVE_INTERVAL_MS: u32 = 150_000;  // C 的 150000 毫秒：RunStateSink.cpp:91 的自动存档间隔。

// 状态与结果

/// 对应 C 的 CONN_STATE（SrcServer/Include/IConnectSink.h）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnState {
    Login,  // enConnState_Login：已发验证券，等 MAC 包。
    Running,  // enConnState_Running：已过 Vestibule 校验，正常收场景包。
    Logout,  // enConnState_Logout：CLogoutStateSink::OnRecv 是空实现，收到什么都丢。
}

/// 关闭连接的原因。对应 C 里所有 KickUser + CloseConnect 的分支。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    /// InterpretMac 里 nLen != sizeof(CS_SELECTACTOR_MAC_HEAD)：
    /// 源码文案「登录失败，请检查客户端的版本是否正确！」。
    WrongMacLength,
    LoginRejected,  // Vestibule 回包校验失败（VESTIBULE_RET_RECV_RESULT / lReturn != 1）。
}

/// 一包（已解密）的处理结果。
///
/// 注意：入参是解密后的明文字节，解密由加密层负责，
/// 见 hx2-proto::crypt_stream::decrypt_client_packet。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PacketOutcome {
    Ignored,  // 什么都不做（C 里是 return 或打一行日志）。
    /// Login 态收到合法 MAC 包。body 是解密后的 333 字节
    /// （m_MACBuf 起，不含 4 字节头）。
    LoginMac(LoginMac),
    /// Running 态收到场景包。root 是 wKeyRoot，body 已跳过那 2 字节
    /// （与 C 的 Buf += sizeof(WORD) 一致），开头是 wKeyMain。
    DispatchRoot { root: u16, body: Vec<u8> },
    Close(CloseReason),  // 需要关闭连接。
}

/// CS_SELECTACTOR_MAC_HEAD 解密后的字段（偏移相对 body，即原包偏移减 4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginMac {
    pub body: Vec<u8>,  // 解密后的 333 字节原文，调用方需要 MACBuf/RandChar16_V 时自己切。
    pub mac_buf: [u8; 128],  // m_MACBuf[128] @ body 0..128。
    pub buff_hd: [u8; 64],  // BuffHD[64] @ body 128..192。
    pub rand_char16: [u8; 16],  // RandChar16_V[16] @ body 192..208。
    pub serial_no: [u8; 20],  // szSerialNO[20] @ body 208..228。
    pub user_id: u32,  // m_dwUserID @ body 228..232。
    pub buff_bios: [u8; 64],  // BuffBios[64] @ body 232..296。
    pub actor_id: u32,  // m_dwActorID @ body 296..300。
    pub buff_cpu: [u8; 32],  // BuffCpu[32] @ body 300..332。
    /// lQQFlag @ body 332。只有 1 字节——这一点容易看漏，
    /// 337 = 336 + 1 说明 lQQFlag 在 VC6 里是 char/bool 而不是 4 字节 BOOL。
    pub qq_flag: u8,
}

/// SERVER_INITIALIZE_PARAM（Common/DErrorCode.h:116-126 的 4 个 BOOL）。
///
/// 原厂从 GameServer 的配置读，这里由调用方给定；默认全 false 是保守值。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InitializeParams {
    pub can_sell_point: bool,  // m_bCanSellPoint：是否允许卖点卡。
    pub branch_serv: bool,  // m_bBranchServ：是否分支服。
    pub lan_battle_flag: bool,  // m_bLanBattleFlag：局域网对战标记。
    pub is_test_server: bool,  // m_bIsTestServer：测试服标记。
}

// Session

/// 一条玩家连接的状态机。
#[derive(Debug)]
pub struct Session {
    state: ConnState,
    /// m_dwEnterCode = g_GameServerFacade.GetRandomNumber() % 100（LoginStateSink.cpp:151）。
    /// 取值 0..=99，所以异或密钥只用低 8 位就够。
    enter_code: u32,
    user_id: u32,  // 客户端 MAC 包里带的 m_dwUserID，等 Vestibule 回包时要用。
    actor_id: u32,  // 同上，m_dwActorID。
    qq_flag: u8,  // lQQFlag，登录流程里要透传给 Vestibule。
    last_save_ms: u32,  // 上一次存档时刻（毫秒），对应 m_dwSaveTick。
}

impl Session {
    /// 新建一条连接。enter_code 由调用方生成（原厂 GetRandomNumber() % 100）。
    ///
    /// 返回值第二项是上线就要发出去的两个包，顺序与 C 一致：
    /// OnAccept 先调 StartConnectSink（发 ENTERCODE），返回后才 InitUser（发 INITIALIZE）。
    pub fn new(enter_code: u32, params: InitializeParams, now_ms: u32) -> (Self, Vec<Vec<u8>>) {
        let session = Self {
            state: ConnState::Login,
            enter_code,
            user_id: 0,
            actor_id: 0,
            qq_flag: 0,
            last_save_ms: now_ms,
        };
        let packets = session.welcome_packets(params);
        (session, packets)
    }

    pub fn welcome_packets(&self, params: InitializeParams) -> Vec<Vec<u8>> {  // 上线的两个包：ENTERCODE 8 字节 + INITIALIZE 18 字节。
        vec![self.enter_code_packet(), Self::initialize_packet(params)]
    }

    pub fn enter_code_packet(&self) -> Vec<u8> {  // SC_SELECTACTOR_ENTERCODE：root + main + m_dwEnterCode，全部小端。
        let mut packet = Vec::with_capacity(SC_SELECTACTOR_ENTERCODE_LEN);
        packet.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        packet.extend_from_slice(&ROOTSELECTACTOR_SC_MAIN_ENTERCODE.to_le_bytes());
        packet.extend_from_slice(&self.enter_code.to_le_bytes());
        packet
    }

    /// SC_INITIALIZE_MSGFORMAT：只有 m_wKeyRoot，没有 m_wKeyMain，后面跟 4 个 BOOL。
    ///
    pub fn initialize_packet(params: InitializeParams) -> Vec<u8> {  // 这个结构不在 DMsgFormat.h 里，生成器扫不到，所以手写。
        let mut packet = Vec::with_capacity(SC_INITIALIZE_MSGFORMAT_LEN);
        packet.extend_from_slice(&CMD_ROOT_INITIALIZE.to_le_bytes());
        for flag in [
            params.can_sell_point,
            params.branch_serv,
            params.lan_battle_flag,
            params.is_test_server,
        ] {
            // C 的 BOOL 是 4 字节 int，不是 Rust 的 1 字节 bool。
            packet.extend_from_slice(&(i32::from(flag)).to_le_bytes());
        }
        packet
    }

    pub fn state(&self) -> ConnState {
        self.state
    }

    pub fn enter_code(&self) -> u32 {
        self.enter_code
    }

    pub fn user_id(&self) -> u32 {
        self.user_id
    }

    pub fn actor_id(&self) -> u32 {
        self.actor_id
    }

    pub fn qq_flag(&self) -> u8 {
        self.qq_flag
    }

    /// 切到运行态。对应 LoginStateSink::TurnToRunState 的最后一步
    /// （pRunSink->StartConnectSink + OnMessage(enConnSink_UserLogin_V, ...)）。
    ///
    pub fn turn_to_running(&mut self) {  // 调用方应在 Vestibule 回包校验通过后调用。
        self.state = ConnState::Running;
    }

    pub fn turn_to_logout(&mut self) {  // 切到退出态。C 里由 CLogoutStateSink 接手，之后收到的包全部丢弃。
        self.state = ConnState::Logout;
    }

    /// 处理一包已解密的明文字节。
    ///
    /// plain 是 [wKeyRoot: u16][wKeyMain: u16][...]，与 ProcFullPackage
    /// 交给 PushRecv 的缓冲一致。
    pub fn on_packet(&mut self, plain: &[u8]) -> PacketOutcome {
        match self.state {
            // CLogoutStateSink::OnRecv 是空函数体，收到什么都不做。
            ConnState::Logout => PacketOutcome::Ignored,
            ConnState::Login => self.on_packet_login(plain),
            ConnState::Running => self.on_packet_running(plain),
        }
    }

    fn on_packet_login(&mut self, plain: &[u8]) -> PacketOutcome {
        // C：if (nLen < sizeof(CS_SELECTACTOR_HEAD)) return;
        if plain.len() < CS_SELECTACTOR_HEAD_LEN {
            return PacketOutcome::Ignored;
        }
        let root = u16::from_le_bytes([plain[0], plain[1]]);
        let main = u16::from_le_bytes([plain[2], plain[3]]);

        // C：if (pSelectHead->m_wKeyRoot != CMD_ROOT_SELECTACTOR) return;
        if root != CMD_ROOT_SELECTACTOR {
            return PacketOutcome::Ignored;
        }

        match main {
            ROOTSELECTACTOR_CS_MAIN_MAC => self.interpret_mac(plain),
            // C 的 default 分支只打一行日志，然后什么都不做。
            _ => PacketOutcome::Ignored,
        }
    }

    fn interpret_mac(&mut self, plain: &[u8]) -> PacketOutcome {  // 对应 CLoginStateSink::InterpretMac（LoginStateSink.cpp:292-394）。
        // C：if (1 != m_nState || nLen != sizeof(CS_SELECTACTOR_MAC_HEAD)) -> KickUser。
        if plain.len() != CS_SELECTACTOR_MAC_HEAD_LEN {
            return PacketOutcome::Close(CloseReason::WrongMacLength);
        }

        // C：UnEncryptSingle_Xor(Buf + 4, nLen - 4, m_dwEnterCode, 0x74, 0x23)
        //     —— 4 字节头是明文，只有后面 333 字节被异或。
        let mut body = plain[CS_SELECTACTOR_HEAD_LEN..].to_vec();
        decrypt_single_xor(
            &mut body,
            (self.enter_code & 0xFF) as u8,
            LOGIN_MAC_XOR_START,
            LOGIN_MAC_XOR_ADD,
        );

        // 下面这些下标都落在已确认长度的 body（333 字节）里，不会越界。
        let mac = LoginMac {
            mac_buf: take_array(&body[0..128]),
            buff_hd: take_array(&body[128..192]),
            rand_char16: take_array(&body[192..208]),
            serial_no: take_array(&body[208..228]),
            user_id: u32::from_le_bytes([body[228], body[229], body[230], body[231]]),
            buff_bios: take_array(&body[232..296]),
            actor_id: u32::from_le_bytes([body[296], body[297], body[298], body[299]]),
            buff_cpu: take_array(&body[300..332]),
            qq_flag: body[332],
            body,
        };

        self.user_id = mac.user_id;
        self.actor_id = mac.actor_id;
        self.qq_flag = mac.qq_flag;
        PacketOutcome::LoginMac(mac)
    }

    fn on_packet_running(&mut self, plain: &[u8]) -> PacketOutcome {
        // C 直接 *((WORD*)Buf) 不判长度，这里补上防御。
        if plain.len() < 2 {
            return PacketOutcome::Ignored;
        }
        let root = u16::from_le_bytes([plain[0], plain[1]]);
        PacketOutcome::DispatchRoot {
            root,
            body: plain[2..].to_vec(),
        }
    }

    /// 对应 RunStateSink.cpp:91：GetTickCount() > m_dwSaveTick + 150000。
    ///
    pub fn should_auto_save(&mut self, now_ms: u32) -> bool {  // 只在 Running 态返回 true，返回时会顺手刷新计时，避免同一毫秒内重复触发。
        if self.state != ConnState::Running {
            return false;
        }
        if now_ms.wrapping_sub(self.last_save_ms) > AUTO_SAVE_INTERVAL_MS {
            self.last_save_ms = now_ms;
            return true;
        }
        false
    }
}

fn take_array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes[..N]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> InitializeParams {
        InitializeParams {
            can_sell_point: true,
            branch_serv: false,
            lan_battle_flag: true,
            is_test_server: false,
        }
    }

    fn build_mac_packet(enter_code: u32, user_id: u32, actor_id: u32, qq_flag: u8) -> Vec<u8> {  // 构造一个合法的 MAC 包（337 字节，body 加密）。
        let mut plain = vec![0u8; CS_SELECTACTOR_MAC_HEAD_LEN];
        plain[0..2].copy_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        plain[2..4].copy_from_slice(&ROOTSELECTACTOR_CS_MAIN_MAC.to_le_bytes());

        // 先在明文 body 里写字段，再整体加密。
        let body_start = CS_SELECTACTOR_HEAD_LEN;
        plain[body_start + 228..body_start + 232].copy_from_slice(&user_id.to_le_bytes());
        plain[body_start + 296..body_start + 300].copy_from_slice(&actor_id.to_le_bytes());
        plain[body_start + 332] = qq_flag;
        // 顺手塞点标记字节，验证头部没被误加密
        plain[body_start + 5] = 0xA5;

        decrypt_single_xor(
            &mut plain[body_start..],
            (enter_code & 0xFF) as u8,
            LOGIN_MAC_XOR_START,
            LOGIN_MAC_XOR_ADD,
        );
        plain
    }

    #[test]
    fn welcome_sends_entercode_then_initialize() {
        let (session, packets) = Session::new(42, params(), 0);
        assert_eq!(session.state(), ConnState::Login);
        assert_eq!(packets.len(), 2, "上线先发 ENTERCODE，再发 INITIALIZE");

        let enter = &packets[0];
        assert_eq!(enter.len(), SC_SELECTACTOR_ENTERCODE_LEN);
        assert_eq!(u16::from_le_bytes([enter[0], enter[1]]), CMD_ROOT_SELECTACTOR);
        assert_eq!(
            u16::from_le_bytes([enter[2], enter[3]]),
            ROOTSELECTACTOR_SC_MAIN_ENTERCODE
        );
        assert_eq!(u32::from_le_bytes([enter[4], enter[5], enter[6], enter[7]]), 42);

        let init = &packets[1];
        assert_eq!(init.len(), SC_INITIALIZE_MSGFORMAT_LEN);
        assert_eq!(u16::from_le_bytes([init[0], init[1]]), CMD_ROOT_INITIALIZE);
        // 4 个 BOOL 按结构体顺序：can_sell_point / branch_serv / lan_battle_flag / is_test_server
        let flags: Vec<i32> = (0..4)
            .map(|index| {
                let start = 2 + index * 4;
                i32::from_le_bytes([init[start], init[start + 1], init[start + 2], init[start + 3]])
            })
            .collect();
        assert_eq!(flags, vec![1, 0, 1, 0]);
    }

    #[test]
    fn short_packet_is_ignored_in_login_state() {
        let (mut session, _) = Session::new(7, params(), 0);
        assert_eq!(session.on_packet(&[0x02, 0x00]), PacketOutcome::Ignored);
    }

    #[test]
    fn non_selectactor_root_is_ignored_in_login_state() {
        let (mut session, _) = Session::new(7, params(), 0);
        let mut plain = vec![0u8; 4];
        plain[0..2].copy_from_slice(&CMD_ROOT_THING.to_le_bytes());
        plain[2..4].copy_from_slice(&ROOTSELECTACTOR_CS_MAIN_MAC.to_le_bytes());
        assert_eq!(session.on_packet(&plain), PacketOutcome::Ignored);
    }

    #[test]
    fn unknown_selectactor_main_is_ignored() {
        let (mut session, _) = Session::new(7, params(), 0);
        let mut plain = vec![0u8; 337];
        plain[0..2].copy_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        plain[2..4].copy_from_slice(&ROOTSELECTACTOR_SC_MAIN_ENTERCODE.to_le_bytes());
        assert_eq!(session.on_packet(&plain), PacketOutcome::Ignored);
    }

    #[test]
    fn wrong_mac_length_closes_connection() {
        let (mut session, _) = Session::new(7, params(), 0);
        let mut plain = vec![0u8; 336];
        plain[0..2].copy_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        plain[2..4].copy_from_slice(&ROOTSELECTACTOR_CS_MAIN_MAC.to_le_bytes());
        assert_eq!(
            session.on_packet(&plain),
            PacketOutcome::Close(CloseReason::WrongMacLength)
        );
    }

    #[test]
    fn valid_mac_packet_decrypts_fields() {
        let (mut session, _) = Session::new(42, params(), 0);
        let packet = build_mac_packet(42, 1234, 5678, 1);
        match session.on_packet(&packet) {
            PacketOutcome::LoginMac(mac) => {
                assert_eq!(mac.user_id, 1234);
                assert_eq!(mac.actor_id, 5678);
                assert_eq!(mac.qq_flag, 1);
                assert_eq!(mac.body.len(), 333);
                assert_eq!(mac.body[5], 0xA5, "body 已解密回明文");
                assert_eq!(mac.rand_char16.len(), 16);
                assert_eq!(mac.serial_no.len(), 20);
            }
            other => panic!("期望 LoginMac，实际 {:?}", other),
        }
        assert_eq!(session.user_id(), 1234);
        assert_eq!(session.actor_id(), 5678);
        assert_eq!(session.qq_flag(), 1);
        assert_eq!(session.state(), ConnState::Login, "还要等 Vestibule 回包");
    }

    #[test]
    fn wrong_enter_code_produces_garbage_not_a_panic() {
        let (mut session, _) = Session::new(42, params(), 0);
        let packet = build_mac_packet(43, 1234, 5678, 1); // 用别的 enter_code 加密
        match session.on_packet(&packet) {
            PacketOutcome::LoginMac(mac) => {
                assert_ne!(mac.user_id, 1234, "密钥不对就不该解出原值");
                assert_ne!(mac.body[5], 0xA5);
            }
            other => panic!("长度对就该走 LoginMac 分支，实际 {:?}", other),
        }
    }

    #[test]
    fn running_state_splits_root_and_body() {
        let (mut session, _) = Session::new(7, params(), 0);
        session.turn_to_running();
        // root=CMD_ROOT_THING, main=4, payload 3 字节
        let plain = vec![0x05, 0x00, 0x04, 0x00, 0xAA, 0xBB, 0xCC];
        match session.on_packet(&plain) {
            PacketOutcome::DispatchRoot { root, body } => {
                assert_eq!(root, CMD_ROOT_THING);
                assert_eq!(body, vec![0x04, 0x00, 0xAA, 0xBB, 0xCC], "body 已跳过 2 字节");
            }
            other => panic!("期望 DispatchRoot，实际 {:?}", other),
        }
    }

    #[test]
    fn running_state_accepts_one_byte_packet() {
        let (mut session, _) = Session::new(7, params(), 0);
        session.turn_to_running();
        // 只有 root、没有 main：C 会读越界，这里应给出空 body 而不是 panic。
        match session.on_packet(&[0x05, 0x00]) {
            PacketOutcome::DispatchRoot { root, body } => {
                assert_eq!(root, CMD_ROOT_THING);
                assert!(body.is_empty());
            }
            other => panic!("期望 DispatchRoot，实际 {:?}", other),
        }
        assert_eq!(session.on_packet(&[]), PacketOutcome::Ignored);
    }

    #[test]
    fn logout_state_ignores_everything() {
        let (mut session, _) = Session::new(7, params(), 0);
        session.turn_to_logout();
        let mac = build_mac_packet(7, 1, 2, 0);
        assert_eq!(session.on_packet(&mac), PacketOutcome::Ignored);
        assert_eq!(session.on_packet(&[0x05, 0x00, 0x04, 0x00]), PacketOutcome::Ignored);
    }

    #[test]
    fn auto_save_fires_after_150_seconds_only_in_running_state() {
        let (mut session, _) = Session::new(7, params(), 1_000);
        assert!(!session.should_auto_save(200_000), "Login 态不存档");
        session.turn_to_running();
        assert!(!session.should_auto_save(1_000 + AUTO_SAVE_INTERVAL_MS), "刚好 150 秒不算");
        assert!(session.should_auto_save(1_000 + AUTO_SAVE_INTERVAL_MS + 1));
        assert!(!session.should_auto_save(1_000 + AUTO_SAVE_INTERVAL_MS + 2), "触发后重新计时");
    }

    /// 端到端：字节流 -> 切帧 -> 状态机 -> 路由结果。
    #[test]
    fn end_to_end_frame_then_session() {
        use crate::frame::FrameDecoder;

        let (mut session, welcome) = Session::new(42, params(), 0);
        assert_eq!(welcome.len(), 2);

        let mac = build_mac_packet(42, 9, 10, 0);
        // 线格式：[u16 长度][包体]
        let mut stream = Vec::new();
        stream.extend_from_slice(&(mac.len() as u16).to_le_bytes());
        stream.extend_from_slice(&mac);

        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&stream).expect("切帧不应失败");
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].len(), CS_SELECTACTOR_MAC_HEAD_LEN);

        match session.on_packet(&frames[0]) {
            PacketOutcome::LoginMac(mac) => {
                assert_eq!(mac.user_id, 9);
                assert_eq!(mac.actor_id, 10);
            }
            other => panic!("期望 LoginMac，实际 {:?}", other),
        }
        assert!(decoder.pending_len() == 0);
    }
}
