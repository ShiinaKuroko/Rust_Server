//! 技能相关的线格式。
//!
//! ## 证据来源
//!
//! 全部来自前人 hash-pinned 证据（见 docs/HX2/前人恢复工作区-协议与数据.md 第 3.1 节）：
//!
//! - 施法上下文 SUseSkillContext：24 字节，**32 位自然对齐**，不是 pack(1)，
//!   所以 0x12 处有 2 字节 ABI padding。
//! - 动作号 0x1008 立即施法 / 0x100A 准备 / 0x100B 准备攻击 / 0x100C 立即攻击，
//!   以及 SkillClient 专用的 0x400E（与 0x1008 共用同一个 context builder）。
//! - 0x1055 **不是技能**：是 WndMgr 构造的目标选择/取消包，body 是
//!   [selected, UID.low, UID.high]，别塞进技能分发表。
//! - 0x1007 技能表：274 字节固定表，每个地图世代发一次，恢复 24 个已学技能。
//!   **精确的表内布局还没有证据，所以这里只给常量，不猜结构。**
//!
//! ## 距离双闸
//!
//! Base_GunShot 是射程。施法时判 射程 + 2，命中结算时判 射程 * 3 / 2 + 2。
//! 两处都要判，只判一处会出现「能放但打不到」或「打得到但放不出」。

use crate::wire::ACTION_SKILL_CAST;

pub const ACTION_SKILL_CAST_IMMEDIATE: u16 = ACTION_SKILL_CAST;  // 立即施法（主路径）。
pub const ACTION_SKILL_PREPARE: u16 = 0x100A;  // 准备施法。
pub const ACTION_ATTACK_PREPARE: u16 = 0x100B;  // 准备攻击。
pub const ACTION_ATTACK_IMMEDIATE: u16 = 0x100C;  // 立即攻击。
pub const ACTION_SKILL_CLIENT: u16 = 0x400E;  // SkillClient 专用施法号，与 0x1008 共用同一个 context builder。

pub const ACTION_SELECT_TARGET: u16 = 0x1055;  // 目标选择/取消，**不是技能**。

pub const ACTION_SKILL_TABLE: u16 = 0x1007;  // 技能表动作号（274 字节固定表，恢复已学技能）。
pub const SKILL_TABLE_LEN: usize = 274;  // 技能表总长。表内每项的布局尚无证据，因此本模块不提供解析。
pub const SKILL_TABLE_ENTRIES: usize = 24;  // 技能表恢复的技能条数。

pub const SKILL_CONTEXT_LEN: usize = 24;  // 施法上下文的长度：固定 24 字节（含 0x12 处的 2 字节对齐填充）。
pub const SKILL_OFFSET_TARGET_UID: usize = 0x04;  // 目标 UID 在上下文里的偏移。
pub const SKILL_OFFSET_TARGET_TILE: usize = 0x0C;  // 目标坐标在上下文里的偏移。
pub const SKILL_OFFSET_CHECK_ID: usize = 0x10;  // 校验码在上下文里的偏移。
pub const SKILL_OFFSET_EXTERNAL: usize = 0x14;  // 外部动作标志在上下文里的偏移。

/// 一次施法请求的完整上下文。
///
/// 字段顺序与偏移就是客户端 SUseSkillContext 的布局，
/// 序列化结果必须逐字节等于客户端构造出来的那 24 字节。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UseSkillContext {
    pub skill_id: u16,
    pub level: u16,
    pub target_uid: u64,  // 目标 Thing 的 64 位 uid。全 0 表示「对地面放」，此时用 target_tile。
    pub target_x: i16,
    pub target_y: i16,
    pub check_id: u16,
    pub external_action: u32,  // 非 0 表示这是客户端本地预演之外的外部动作。
}

impl UseSkillContext {
    pub fn is_ground_cast(&self) -> bool {  // 是否对地面施法（没有目标实体）。
        self.target_uid == 0
    }

    pub fn encode(&self) -> [u8; SKILL_CONTEXT_LEN] {  // 序列化成 24 字节上下文（不含动作头）。
        let mut out = [0u8; SKILL_CONTEXT_LEN];
        out[0..2].copy_from_slice(&self.skill_id.to_le_bytes());
        out[2..4].copy_from_slice(&self.level.to_le_bytes());
        out[SKILL_OFFSET_TARGET_UID..SKILL_OFFSET_TARGET_UID + 8]
            .copy_from_slice(&self.target_uid.to_le_bytes());
        out[SKILL_OFFSET_TARGET_TILE..SKILL_OFFSET_TARGET_TILE + 2]
            .copy_from_slice(&self.target_x.to_le_bytes());
        out[SKILL_OFFSET_TARGET_TILE + 2..SKILL_OFFSET_TARGET_TILE + 4]
            .copy_from_slice(&self.target_y.to_le_bytes());
        out[SKILL_OFFSET_CHECK_ID..SKILL_OFFSET_CHECK_ID + 2]
            .copy_from_slice(&self.check_id.to_le_bytes());
        // 0x12..0x14 是 ABI 对齐填充，必须留 0。
        out[SKILL_OFFSET_EXTERNAL..SKILL_OFFSET_EXTERNAL + 4]
            .copy_from_slice(&self.external_action.to_le_bytes());
        out
    }

    /// 解析 24 字节上下文。长度不足或对齐填充非 0 都当作畸形包。
    ///
    /// 填充位之所以要校验，是因为它只可能由序列化错误产生；
    /// 真包这里恒为 0，把非 0 当畸形能早点暴露组包 bug。
    pub fn decode(body: &[u8]) -> Option<Self> {
        if body.len() < SKILL_CONTEXT_LEN {
            return None;
        }
        if body[0x12] != 0 || body[0x13] != 0 {
            return None;
        }
        Some(Self {
            skill_id: u16::from_le_bytes([body[0], body[1]]),
            level: u16::from_le_bytes([body[2], body[3]]),
            target_uid: u64::from_le_bytes([
                body[4], body[5], body[6], body[7], body[8], body[9], body[10], body[11],
            ]),
            target_x: i16::from_le_bytes([body[12], body[13]]),
            target_y: i16::from_le_bytes([body[14], body[15]]),
            check_id: u16::from_le_bytes([body[16], body[17]]),
            external_action: u32::from_le_bytes([body[20], body[21], body[22], body[23]]),
        })
    }
}

pub fn cast_reach(gun_shot: i32) -> i32 {  // 施法时的距离闸：射程 + 2。
    gun_shot + 2
}

/// 命中结算时的距离闸：射程 * 3 / 2 + 2。
///
pub fn hit_reach(gun_shot: i32) -> i32 {  // 整数除法，先乘后除，与客户端一致（不要写成 gun_shot + gun_shot / 2，两者在奇数射程上不同）。
    gun_shot * 3 / 2 + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> UseSkillContext {
        UseSkillContext {
            skill_id: 41,
            level: 1,
            target_uid: 0x0002_0001_0000_0003,
            target_x: 152,
            target_y: 287,
            check_id: 7,
            external_action: 0,
        }
    }

    #[test]
    fn context_is_24_bytes_and_fields_land_on_evidence_offsets() {
        let bytes = sample().encode();
        assert_eq!(bytes.len(), 24);
        assert_eq!(&bytes[0..2], &41u16.to_le_bytes());
        assert_eq!(&bytes[2..4], &1u16.to_le_bytes());
        assert_eq!(
            u64::from_le_bytes(bytes[4..12].try_into().unwrap()),
            0x0002_0001_0000_0003
        );
        assert_eq!(i16::from_le_bytes([bytes[12], bytes[13]]), 152);
        assert_eq!(i16::from_le_bytes([bytes[14], bytes[15]]), 287);
        assert_eq!(u16::from_le_bytes([bytes[16], bytes[17]]), 7);
        // 0x12..0x14 必须是对齐填充
        assert_eq!(bytes[0x12], 0);
        assert_eq!(bytes[0x13], 0);
        assert_eq!(u32::from_le_bytes(bytes[20..24].try_into().unwrap()), 0);
    }

    #[test]
    fn context_round_trips() {
        let original = sample();
        let decoded = UseSkillContext::decode(&original.encode()).expect("应当能解");
        assert_eq!(decoded, original);
    }

    #[test]
    fn ground_cast_has_zero_uid() {
        let mut context = sample();
        context.target_uid = 0;
        assert!(context.is_ground_cast());
        let decoded = UseSkillContext::decode(&context.encode()).unwrap();
        assert!(decoded.is_ground_cast());
        assert_eq!((decoded.target_x, decoded.target_y), (152, 287));
    }

    #[test]
    fn rejects_short_body_and_dirty_padding() {
        assert!(UseSkillContext::decode(&[0u8; 23]).is_none());
        let mut bytes = sample().encode();
        bytes[0x12] = 1;
        assert!(UseSkillContext::decode(&bytes).is_none(), "对齐填充非 0 要拒");
    }

    #[test]
    fn reach_gates_are_two_and_three_halves_plus_two() {
        assert_eq!(cast_reach(100), 102);
        assert_eq!(hit_reach(100), 152);
        // 奇数射程：先乘后除，与 gun + gun/2 不同
        assert_eq!(hit_reach(15), 24); // 15*3/2+2 = 22+2
        assert_eq!(cast_reach(15), 17);
    }

    #[test]
    fn action_numbers_match_evidence() {
        assert_eq!(ACTION_SKILL_CAST_IMMEDIATE, 0x1008);
        assert_eq!(ACTION_SKILL_PREPARE, 0x100A);
        assert_eq!(ACTION_ATTACK_PREPARE, 0x100B);
        assert_eq!(ACTION_ATTACK_IMMEDIATE, 0x100C);
        assert_eq!(ACTION_SKILL_CLIENT, 0x400E);
        // 0x1055 是目标选择，不能和技能号混用
        assert_eq!(ACTION_SELECT_TARGET, 0x1055);
        assert_ne!(ACTION_SELECT_TARGET, ACTION_SKILL_CAST_IMMEDIATE);
        assert_eq!(SKILL_TABLE_LEN, 274);
        assert_eq!(SKILL_TABLE_ENTRIES, 24);
    }
}
