//! 选角阶段的角色记录：(1,2) TURNSELECT 的 body 里每条角色 450 字节。
//!
//! 这个结构不在 C 源码里——Common/DLoginServerMsg.h 的 SSActorInfo 是 284 字节，
//! 那是原厂格式；version.1 客户端把它撑到 450。布局由两路证据交叉坐实：
//!
//! 1. 客户端反汇编（Controller.dll）：
//!    - sub_10001420：sub_10001B50(v5, 450, 3, sub_10001A10) 一条 450 字节，
//!      sub_1003B670(v5, 0, 1350) 清零 450×3，sub_1003B0F0(v5, a1 + 12, n0xC - 12)
//!      说明记录紧跟在 12 字节头后面。
//!    - sub_10001670：sub_10034720(a2 + 316, *(_WORD *)(a2 + 444)) ——
//!      把「+316 处的 IP 字符串 + +444 处的端口」送进建连函数，两个偏移由此钉死。
//!    - sub_1000BE20 case 2：*(body + 8) == 0x1A（版本号 26），
//!      v5 = 450 * *(body + 4)，n0xC = v5 + 12，其后是公告文本。
//!
//! 2. 前人伪服 hx2stub（已跑通）hx2_protocol_probe.py:789 build_actor_list_payload：
//!    给出其余字段——名字 32 字节、+0x20 角色 ID、+0x24 性别、+0x28 等级减一、
//!    +0x2C 脸、+0x30 职业、+0x3C 起 32 个 u32 外观模型、+0x13C IP[128]、
//!    +0x1BC 端口、末尾封号标志。
//!    它那条记录是 0x1C4 = 452 字节（配的是另一个客户端版本），我们这条是 450：
//!    0..=443 两边锚点完全一致，差异只在末尾 2 字节。
//!
//! 450 = 末尾封号字段占 446..449 四个字节（伪服那边是 448..451）。

use crate::wire::WireError;

pub const ACTOR_RECORD_SIZE: usize = 450;  // 一条角色记录的字节长度。客户端按这个步长切数组，错一个字节后面全错位。
pub const TURN_SELECT_HEADER_LEN: usize = 12;  // TURNSELECT 在记录之前的头：user_id(4) + 角色数(4) + 版本号(4)。
pub const CLIENT_PROTOCOL_VERSION: u32 = 26;  // 客户端要求的协议版本号，sub_1000BE20 里 *(v23 + 8) == 0x1A 否则弹版本错误框。

pub const NAME_OFFSET: usize = 0x00;  // 名字字段 32 字节（保留 1 字节给 NUL）。
pub const NAME_LEN: usize = 32;
pub const ACTOR_ID_OFFSET: usize = 0x20;
pub const SEX_OFFSET: usize = 0x24;
pub const DISPLAY_LEVEL_OFFSET: usize = 0x28;  // 客户端显示等级时会加一，所以这里存的是「等级 - 1」。
pub const FACE_OFFSET: usize = 0x2C;
pub const PROFESSION_OFFSET: usize = 0x30;
pub const APPEARANCE_OFFSET: usize = 0x3C;  // 外观模型：32 个 u32。
pub const APPEARANCE_PARTS: usize = 32;
pub const APPEARANCE_LEN: usize = APPEARANCE_PARTS * 4;
pub const SERVER_IP_OFFSET: usize = 0x13C;  // 场景服地址，客户端拿它建第二条 TCP 连接。
pub const SERVER_IP_LEN: usize = 128;
pub const PORT_OFFSET: usize = 0x1BC;  // 场景服端口，sub_10001670 读的就是这个 WORD。
pub const FLAG_OFFSET: usize = 0x1BE;  // 封号/可用标志，0 表示正常。
pub const FLAG_LEN: usize = 4;

/// 下发给客户端的一条角色记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorRecord {
    pub name: Vec<u8>,  // 角色名，GBK 原始字节（不做 UTF-8 转换），超过 31 字节会被截断。
    pub actor_id: u32,
    /// 性别：1 男 / 2 女 —— 就是客户端建角包 +0x20 的原样编码，不要转成 0/1。
    ///
    /// 反证：`Scp/ActorHeadRes.cse` 里 lSex 只有 1/2 两个取值，而「职业 1 + lSex 1」
    /// 的头像索引是 21..24，正好对上 `session.rs::default_face_index` 注释里的
    pub sex: u32,  // 「战士 男 21..24 / 女 1..4」。客户端拿它建预览模型时会自己加 0x0C。
    pub level: u32,  // 角色真实等级。编码时写 level - 1，因为客户端显示时会加一。
    pub face: u32,
    pub profession: u32,  // 职业。原厂 SSActorCreateContext 没有这个字段，是 version.1 加的。
    pub appearance: [u32; APPEARANCE_PARTS],  // 32 个外观部件资源号，客户端按部件拼预览模型。
    pub server_ip: Vec<u8>,  // 场景服 IP 字符串，超过 127 字节会被截断。
    pub port: u16,
    pub flag: u32,  // 0 正常；非 0 客户端会把这条记录当不可用。
}

impl ActorRecord {
    /// 从数据库的角色摘要转一条记录。
    ///
    /// AppearRes（88 字节，来自 DCreatureProp.h）在这里只取前 32 个 u32 当作
    /// 外观部件号——伪服同样把部件模型号直接摆在 +0x3C，两者语义一致。
    pub fn from_brief(
        brief: &crate::contracts_db::SActorGet_GetSet,
        server_ip: &str,
        port: u16,
    ) -> Self {
        let mut appearance = [0u32; APPEARANCE_PARTS];
        for (index, slot) in appearance.iter_mut().enumerate() {
            let base = index * 4;
            if base + 4 <= brief.AppearRes.len() {
                *slot = u32::from_le_bytes([
                    brief.AppearRes[base],
                    brief.AppearRes[base + 1],
                    brief.AppearRes[base + 2],
                    brief.AppearRes[base + 3],
                ]);
            }
        }
        let name_end = brief
            .szName
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(brief.szName.len());
        Self {
            name: brief.szName[..name_end].to_vec(),
            actor_id: brief.lActorID as u32,
            sex: brief.lSex as u32,
            level: brief.lExploitLevel as u32,
            face: brief.lFaceID as u32,
            profession: brief.lCampID as u32,
            appearance,
            server_ip: server_ip.as_bytes().to_vec(),
            port,
            flag: brief.lFlag as u32,
        }
    }

    pub fn encode(&self, out: &mut [u8; ACTOR_RECORD_SIZE]) {  // 编到 450 字节定长缓冲。
        out.fill(0);
        write_trimmed(out, NAME_OFFSET, NAME_LEN, &self.name);
        write_u32(out, ACTOR_ID_OFFSET, self.actor_id);
        write_u32(out, SEX_OFFSET, self.sex);
        // 客户端显示时 +1；0 级角色存 0 而不是下溢成 u32::MAX。
        write_u32(out, DISPLAY_LEVEL_OFFSET, self.level.saturating_sub(1));
        write_u32(out, FACE_OFFSET, self.face);
        write_u32(out, PROFESSION_OFFSET, self.profession);
        for (index, part) in self.appearance.iter().enumerate() {
            write_u32(out, APPEARANCE_OFFSET + index * 4, *part);
        }
        write_trimmed(out, SERVER_IP_OFFSET, SERVER_IP_LEN, &self.server_ip);
        out[PORT_OFFSET..PORT_OFFSET + 2].copy_from_slice(&self.port.to_le_bytes());
        out[FLAG_OFFSET..FLAG_OFFSET + FLAG_LEN].copy_from_slice(&self.flag.to_le_bytes());
    }
}

/// 组 ROOTLOGIN_SC_MAIN_TURNSELECT 的完整包体（含 root + main 头）。
///
/// notice 是记录之后剩下的公告文本，客户端算 n0xC = 450 * count + 12，
/// 之后剩多少字节就当公告读，所以这里原样贴上去。
pub fn encode_turn_select(
    user_id: u32,
    records: &[ActorRecord],
    notice: &[u8],
) -> Result<Vec<u8>, WireError> {
    encode_actor_list(1, 2, user_id, records, notice)
}

/// 组任意 (root, main) 的角色列表包体（含 4 字节头）。
///
/// 登录成功后回 `(1,2)` TURNSELECT；建角/删角/选角失败重发回 `(2,1)` SELECT。
/// 两种 body 布局完全相同（12 字节头 + 450×N + 公告），只有头两个 WORD 不同。
/// 参考实现 SrcLogin/LoginServer/LoginUser.cpp:586 用 wMainMsg 参数区分：
/// 登录流程传 ROOTLOGIN_SC_MAIN_TURNSELECT，选角流程传 ROOTSELECTACTOR_SC_MAIN_SELECT。
pub fn encode_actor_list(
    root: u16,
    main_action: u16,
    user_id: u32,
    records: &[ActorRecord],
    notice: &[u8],
) -> Result<Vec<u8>, WireError> {
    if records.len() > 3 {
        // 客户端 sub_10001420 里 n3 <= 0 || n3 > 3 就走报错分支。
        return Err(WireError::TooManyActors);
    }
    let mut body = Vec::with_capacity(
        4 + TURN_SELECT_HEADER_LEN + records.len() * ACTOR_RECORD_SIZE + notice.len(),
    );
    body.extend_from_slice(&root.to_le_bytes());
    body.extend_from_slice(&main_action.to_le_bytes());
    body.extend_from_slice(&user_id.to_le_bytes());
    body.extend_from_slice(&(records.len() as u32).to_le_bytes());
    body.extend_from_slice(&CLIENT_PROTOCOL_VERSION.to_le_bytes());
    for record in records {
        let mut buffer = [0u8; ACTOR_RECORD_SIZE];
        record.encode(&mut buffer);
        body.extend_from_slice(&buffer);
    }
    body.extend_from_slice(notice);
    Ok(body)
}

/// 组一条 (1,3) 登录失败包：body 是错误码。
///
pub fn encode_login_failure(error_code: u32) -> Vec<u8> {  // 客户端 sub_1000BE20 case 3 里 n4 == 4 时取 *(v23 + 4) + 1 当错误码弹提示。
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&1u16.to_le_bytes());
    body.extend_from_slice(&3u16.to_le_bytes());
    body.extend_from_slice(&error_code.to_le_bytes());
    body
}

fn write_u32(out: &mut [u8; ACTOR_RECORD_SIZE], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn write_trimmed(out: &mut [u8; ACTOR_RECORD_SIZE], offset: usize, length: usize, value: &[u8]) {  // 写一个定长 NUL 结尾字段，超长截断（保留最后一个字节给 NUL）。
    let usable = length.saturating_sub(1);
    let take = value.len().min(usable);
    out[offset..offset + take].copy_from_slice(&value[..take]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ActorRecord {
        ActorRecord {
            name: vec![0xD6, 0xD0, 0xCE, 0xC4], // GBK 中文
            actor_id: 7,
            sex: 1,
            level: 21,
            face: 29,
            profession: 2,
            appearance: [0u32; APPEARANCE_PARTS],
            server_ip: b"127.0.0.1".to_vec(),
            port: 6101,
            flag: 0,
        }
    }

    #[test]
    fn record_is_450_bytes_and_fields_land_on_known_offsets() {
        let mut buffer = [0u8; ACTOR_RECORD_SIZE];
        sample().encode(&mut buffer);
        assert_eq!(buffer.len(), 450);

        assert_eq!(
            &buffer[NAME_OFFSET..NAME_OFFSET + 4],
            &[0xD6, 0xD0, 0xCE, 0xC4]
        );
        assert_eq!(buffer[NAME_OFFSET + 4], 0, "名字后必须留 NUL");
        assert_eq!(read_u32(&buffer, ACTOR_ID_OFFSET), 7);
        assert_eq!(read_u32(&buffer, SEX_OFFSET), 1);
        // 等级 21 存成 20，客户端显示时加回 21
        assert_eq!(read_u32(&buffer, DISPLAY_LEVEL_OFFSET), 20);
        assert_eq!(read_u32(&buffer, FACE_OFFSET), 29);
        assert_eq!(read_u32(&buffer, PROFESSION_OFFSET), 2);
        // 两个被客户端反汇编钉死的偏移
        assert_eq!(SERVER_IP_OFFSET, 316);
        assert_eq!(&buffer[SERVER_IP_OFFSET..SERVER_IP_OFFSET + 9], b"127.0.0.1");
        assert_eq!(PORT_OFFSET, 444);
        assert_eq!(read_u16(&buffer, PORT_OFFSET), 6101);
    }

    #[test]
    fn appearance_sits_between_profession_and_ip() {
        let mut record = sample();
        record.appearance[0] = 0x1111_1111;
        record.appearance[31] = 0x2222_2222;
        let mut buffer = [0u8; ACTOR_RECORD_SIZE];
        record.encode(&mut buffer);
        assert_eq!(APPEARANCE_OFFSET, 60);
        assert_eq!(read_u32(&buffer, 60), 0x1111_1111);
        assert_eq!(read_u32(&buffer, 60 + 31 * 4), 0x2222_2222);
        // 外观 32 个 u32 从 +0x3C 排到 +0xBC；+0xBC..+0x13C 是客户端没读的未知区，
        // 所以外观区末尾是 188，不是紧贴 316 的 IP 区。
        assert_eq!(APPEARANCE_OFFSET + APPEARANCE_LEN, 188);
        assert!(APPEARANCE_OFFSET + APPEARANCE_LEN < SERVER_IP_OFFSET);
    }

    #[test]
    fn zero_level_does_not_underflow() {
        let mut record = sample();
        record.level = 0;
        let mut buffer = [0u8; ACTOR_RECORD_SIZE];
        record.encode(&mut buffer);
        assert_eq!(read_u32(&buffer, DISPLAY_LEVEL_OFFSET), 0);
    }

    #[test]
    fn long_name_and_ip_are_trimmed_not_overflowed() {
        let mut record = sample();
        record.name = vec![b'A'; 100];
        record.server_ip = vec![b'9'; 300];
        let mut buffer = [0u8; ACTOR_RECORD_SIZE];
        record.encode(&mut buffer);
        assert_eq!(buffer[NAME_OFFSET + 31], 0);
        assert_eq!(buffer[SERVER_IP_OFFSET + 127], 0, "IP 区末尾必须留 NUL");
        // +0x13C 起 128 字节正好顶到 +0x1BC 的端口；超长 IP 被截断后端口照常写。
        assert_eq!(read_u16(&buffer, PORT_OFFSET), 6101);
    }

    #[test]
    fn turn_select_body_is_header_plus_records_plus_notice() {
        let records = vec![sample(), sample()];
        let notice = b"hello";
        let body = encode_turn_select(9, &records, notice).unwrap();
        assert_eq!(&body[0..2], &[1, 0]);
        assert_eq!(&body[2..4], &[2, 0]);
        assert_eq!(read_u32(&body, 4), 9);
        assert_eq!(read_u32(&body, 8), 2);
        assert_eq!(read_u32(&body, 12), 26);
        assert_eq!(body.len(), 4 + 12 + 2 * 450 + notice.len());
    }

    #[test]
    fn rejects_more_than_three_actors() {
        let records = vec![sample(), sample(), sample(), sample()];
        assert_eq!(
            encode_turn_select(1, &records, b""),
            Err(WireError::TooManyActors)
        );
    }

    fn read_u32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    fn read_u16(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }
}
