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
//! - 0x1007 技能表：520 字节固定表（`SkillClient!sub_10007150` 严格校验 `n520 == 520`），
//!   前 260 字节为 65 项 × `[u16 skill_id][u16 level]`（槽 A），
//!   后 260 字节为 65 项 × `[u16 skill_id][u16 use_count]`（槽 B）。
//!
//! ## 距离双闸
//!
//! Base_GunShot 是射程。施法时判 射程 + 2，命中结算时判 射程 * 3 / 2 + 2。
//! 两处都要判，只判一处会出现「能放但打不到」或「打得到但放不出」。

use crate::wire::ACTION_SKILL_CAST;

pub const ACTION_SKILL_CAST_IMMEDIATE: u16 = ACTION_SKILL_CAST;  // 立即施法（主路径）；下行 0x1008 为蓄气完成通知。
pub const ACTION_SKILL_PRE_OVER: u16 = 0x1008;  // 下行：蓄气完成通知（SkillClient!sub_10007350 -> sub_1000D030，32 字节，校验 +20 的 check_id）。
pub const ACTION_SKILL_BREAK: u16 = 0x1009;  // 下行：打断蓄气（SkillClient!sub_10007450 -> sub_1000D0A0，2 字节 [u16 check_id]）。
pub const ACTION_SKILL_PREPARE: u16 = 0x100A;  // 上行：开始蓄气准备。
pub const ACTION_ATTACK_PREPARE: u16 = 0x100B;  // 上行：蓄气完成后的正式释放（SkillClient!sub_1000C690，与 0x100C 一样走执行）。
pub const ACTION_ATTACK_IMMEDIATE: u16 = 0x100C;  // 上行：无蓄气立即释放。
pub const ACTION_SKILL_PREPARE_CAST: u16 = 0x100D;  // 下行：蓄气准备动画（ThingClient!sub_10017160，32 字节）。
pub const ACTION_SKILL_CAST_EFFECT: u16 = 0x100E;  // 下行：施法动画与技能光效（ThingClient!sub_100172A0，32 字节）。
pub const ACTION_CURE: u16 = 0x1014;  // 下行：治疗飘字（ThingClient!sub_10017540，严格 18 字节）。
pub const ACTION_SKILL_FAIL: u16 = 0x1017;  // 下行：技能确认/失败（SkillClient!sub_100073C0，严格 6 字节，fail_code=0 表示成功解锁）。
pub const ACTION_CHANGE_LOC_FOR_SKILL: u16 = 0x1018;  // 下行：技能冲锋位移（ThingClient!sub_10016F50，>= 4 字节 `[i16 x][i16 y]`）。
pub const ACTION_SKILL_CLIENT: u16 = 0x400E;  // SkillClient 专用施法号，与 0x1008 共用同一个 context builder。

pub const ACTION_SELECT_TARGET: u16 = 0x1055;  // 目标选择/取消，**不是技能**。

pub const SKILL_CAST_EFFECT_LEN: usize = 32;
pub const CURE_EFFECT_LEN: usize = 18;
pub const SKILL_FAIL_LEN: usize = 6;
pub const CHANGE_LOC_FOR_SKILL_LEN: usize = 4;

/// 编码 `0x1017` 技能确认/失败应答（严格 6 字节：`[u16 check_id][i32 fail_code]`）。
///
/// 证据：`SkillClient!sub_100073C0` 严格校验 `n6 == 6`，再交给 `sub_1000C910` 核对 `check_id`；
/// `fail_code == 0` 解锁并播本地 `0x400E` 攻击动作与冷却。
pub fn encode_skill_fail(check_id: u16, fail_code: i32) -> [u8; SKILL_FAIL_LEN] {
    let mut out = [0u8; SKILL_FAIL_LEN];
    out[0..2].copy_from_slice(&check_id.to_le_bytes());
    out[2..6].copy_from_slice(&fail_code.to_le_bytes());
    out
}

/// 编码 `0x1018` 技能冲锋位移（4 字节：`[i16 x][i16 y]`）。
///
/// 证据：`ThingClient!sub_10016F50` 校验 `n4 >= 4` 后调用 `sub_10019B00` 派发 `CrtCmdChangeLocForSkill(25)`。
pub fn encode_change_loc_for_skill(x: i16, y: i16) -> [u8; CHANGE_LOC_FOR_SKILL_LEN] {
    let mut out = [0u8; CHANGE_LOC_FOR_SKILL_LEN];
    out[0..2].copy_from_slice(&x.to_le_bytes());
    out[2..4].copy_from_slice(&y.to_le_bytes());
    out
}

/// 编码 `0x100D` / `0x100E` 施法动画与光效上下文（32 字节）。
///
/// 证据：`ThingClient!sub_10017160` 与 `sub_100172A0` 严格校验 `n32 == 32`，
/// 且以 `(*(v+12) & *(v+8)) != -1` 判定是否有目标；无目标必须写 `u64::MAX`。
pub fn encode_skill_cast_effect(
    skill_id: u16,
    level: u16,
    target_uid: Option<u64>,
    target_x: i16,
    target_y: i16,
    check_id: u16,
) -> [u8; SKILL_CAST_EFFECT_LEN] {
    let mut out = [0u8; SKILL_CAST_EFFECT_LEN];
    out[0..2].copy_from_slice(&skill_id.to_le_bytes());
    out[2..4].copy_from_slice(&level.to_le_bytes());
    out[8..16].copy_from_slice(&target_uid.unwrap_or(u64::MAX).to_le_bytes());
    out[16..18].copy_from_slice(&target_x.to_le_bytes());
    out[18..20].copy_from_slice(&target_y.to_le_bytes());
    out[20..22].copy_from_slice(&check_id.to_le_bytes());
    out
}

/// 编码 `0x1014` 治疗飘字上下文（严格 18 字节）。
///
/// 证据：`ThingClient!sub_10017540` 严格校验 `n18 == 18`，
/// `(*v & *(v+4)) != -1` 判定施法者是否存在，`+14..18` 处为治疗量正值。
pub fn encode_cure_effect(
    healer_uid: Option<u64>,
    skill_id: u16,
    amount: i32,
) -> [u8; CURE_EFFECT_LEN] {
    let mut out = [0u8; CURE_EFFECT_LEN];
    out[0..8].copy_from_slice(&healer_uid.unwrap_or(u64::MAX).to_le_bytes());
    out[8..10].copy_from_slice(&skill_id.to_le_bytes());
    out[14..18].copy_from_slice(&amount.max(0).to_le_bytes());
    out
}

pub const ACTION_SKILL_TABLE: u16 = 0x1007;  // 技能表动作号（SkillClient!sub_10007150 严格校验 520 字节）。
pub const ACTION_TRAIN_SYNC: u16 = 0x106F;   // 下行：神魔修验同步（空载荷 0B，ThingClient!sub_10004900）。
pub const ACTION_SKILL_V2: u16 = 0x1070;     // 双向：神魔 SkillV2 加点（2B）或重置全覆写（0xFFFF + 260B）。
pub const SKILL_TABLE_SLOTS: usize = 65;  // 每列固定 65 项 × 4 字节 = 260 字节。
pub const SKILL_TABLE_COLUMN_LEN: usize = SKILL_TABLE_SLOTS * 4;  // 260 字节。
pub const SKILL_TABLE_LEN: usize = SKILL_TABLE_COLUMN_LEN * 2;  // 520 字节 = V1 + V2。
pub const SKILL_V2_EMPTY_ID: u16 = 0xFFFF; // SkillV2 ID=0 有效（刀专精魔），空槽必须填 0xFFFF。

/// 编码 `0x1007` 技能全表（520 字节）：
/// - 前 260B（槽 A）：65 项 × `[u16 skill_v1_id][u16 level]`
/// - 后 260B（槽 B）：65 项 × `[u16 skill_v2_id][u16 level]`（空槽填 `0xFFFF`）。
pub fn encode_skill_table_with_v2(
    v1_entries: &[(u16, u16)],
    v2_entries: &[(u16, u16)],
) -> [u8; SKILL_TABLE_LEN] {
    let mut out = [0u8; SKILL_TABLE_LEN];
    for (index, &(skill_id, level)) in v1_entries.iter().take(SKILL_TABLE_SLOTS).enumerate() {
        if skill_id == 0 || level == 0 {
            continue;
        }
        let off = index * 4;
        out[off..off + 2].copy_from_slice(&skill_id.to_le_bytes());
        out[off + 2..off + 4].copy_from_slice(&level.to_le_bytes());
    }
    write_skill_v2_column(
        &mut out[SKILL_TABLE_COLUMN_LEN..SKILL_TABLE_LEN],
        v2_entries,
    );
    out
}

/// 兼容旧调用：仅填 V1 槽，后半区用 `0xFFFF` 空槽哨兵填充（避免误命中 ID=0）。
pub fn encode_skill_table(entries: &[(u16, u16, u16)]) -> [u8; SKILL_TABLE_LEN] {
    let v1: Vec<(u16, u16)> = entries.iter().map(|&(id, lv, _)| (id, lv)).collect();
    encode_skill_table_with_v2(&v1, &[])
}

/// 编码 `0x1070` 单条 SkillV2 升级确认（2 字节 `[u16 skill_v2_id]`）。
pub fn encode_skill_v2_upgrade(skill_v2_id: u16) -> [u8; 2] {
    skill_v2_id.to_le_bytes()
}

/// 编码 `0x1070` SkillV2 全量覆写（262 字节：`[u16 0xFFFF][260B V2 数组]`）。
pub fn encode_skill_v2_reset(v2_entries: &[(u16, u16)]) -> [u8; 2 + SKILL_TABLE_COLUMN_LEN] {
    let mut out = [0u8; 2 + SKILL_TABLE_COLUMN_LEN];
    out[0..2].copy_from_slice(&SKILL_V2_EMPTY_ID.to_le_bytes());
    write_skill_v2_column(&mut out[2..], v2_entries);
    out
}

fn write_skill_v2_column(dst: &mut [u8], v2_entries: &[(u16, u16)]) {
    for index in 0..SKILL_TABLE_SLOTS {
        let off = index * 4;
        if let Some(&(skill_id, level)) = v2_entries.get(index) {
            dst[off..off + 2].copy_from_slice(&skill_id.to_le_bytes());
            dst[off + 2..off + 4].copy_from_slice(&level.to_le_bytes());
        } else {
            dst[off..off + 2].copy_from_slice(&SKILL_V2_EMPTY_ID.to_le_bytes());
            dst[off + 2..off + 4].copy_from_slice(&0u16.to_le_bytes());
        }
    }
}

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
        assert_eq!(ACTION_SKILL_PREPARE_CAST, 0x100D);
        assert_eq!(ACTION_SKILL_CAST_EFFECT, 0x100E);
        assert_eq!(ACTION_CURE, 0x1014);
        assert_eq!(ACTION_SKILL_FAIL, 0x1017);
        assert_eq!(ACTION_CHANGE_LOC_FOR_SKILL, 0x1018);
        assert_eq!(ACTION_SKILL_CLIENT, 0x400E);
        // 0x1055 是目标选择，不能和技能号混用
        assert_eq!(ACTION_SELECT_TARGET, 0x1055);
        assert_ne!(ACTION_SELECT_TARGET, ACTION_SKILL_CAST_IMMEDIATE);
        assert_eq!(SKILL_TABLE_LEN, 520);
        assert_eq!(SKILL_TABLE_SLOTS, 65);
        assert_eq!(SKILL_TABLE_COLUMN_LEN, 260);
    }

    #[test]
    fn encode_skill_cast_effect_matches_32_byte_layout() {
        let with_target = encode_skill_cast_effect(18, 3, Some(0x0002_0001_0000_0005), 112, 224, 9);
        assert_eq!(with_target.len(), 32);
        assert_eq!(u16::from_le_bytes([with_target[0], with_target[1]]), 18);
        assert_eq!(u16::from_le_bytes([with_target[2], with_target[3]]), 3);
        assert_eq!(u32::from_le_bytes(with_target[4..8].try_into().unwrap()), 0);
        assert_eq!(
            u64::from_le_bytes(with_target[8..16].try_into().unwrap()),
            0x0002_0001_0000_0005
        );
        assert_eq!(i16::from_le_bytes([with_target[16], with_target[17]]), 112);
        assert_eq!(i16::from_le_bytes([with_target[18], with_target[19]]), 224);
        assert_eq!(u16::from_le_bytes([with_target[20], with_target[21]]), 9);
        assert!(with_target[22..32].iter().all(|&b| b == 0));

        let no_target = encode_skill_cast_effect(21, 1, None, 10, 20, 0);
        assert_eq!(u64::from_le_bytes(no_target[8..16].try_into().unwrap()), u64::MAX);
    }

    #[test]
    fn encode_cure_effect_matches_18_byte_layout() {
        let bytes = encode_cure_effect(Some(13), 36, 420);
        assert_eq!(bytes.len(), 18);
        assert_eq!(u64::from_le_bytes(bytes[0..8].try_into().unwrap()), 13);
        assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 36);
        assert!(bytes[10..14].iter().all(|&b| b == 0));
        assert_eq!(i32::from_le_bytes(bytes[14..18].try_into().unwrap()), 420);

        let anonymous = encode_cure_effect(None, 36, -5);
        assert_eq!(u64::from_le_bytes(anonymous[0..8].try_into().unwrap()), u64::MAX);
        assert_eq!(i32::from_le_bytes(anonymous[14..18].try_into().unwrap()), 0);
    }

    #[test]
    fn encode_skill_table_layout_matches_skill_client_520_bytes() {
        let bytes = encode_skill_table_with_v2(&[(41, 1), (14, 3)], &[(0, 2), (151, 1)]);
        assert_eq!(bytes.len(), 520);
        // 槽 A：0..260 -> V1 [skill_id, level]
        assert_eq!(u16::from_le_bytes([bytes[0], bytes[1]]), 41);
        assert_eq!(u16::from_le_bytes([bytes[2], bytes[3]]), 1);
        assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 14);
        assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]), 3);
        assert!(bytes[8..260].iter().all(|&b| b == 0));
        // 槽 B：260..520 -> V2 [skill_id, level]，ID=0 有效，空槽必须填 0xFFFF
        assert_eq!(u16::from_le_bytes([bytes[260], bytes[261]]), 0);
        assert_eq!(u16::from_le_bytes([bytes[262], bytes[263]]), 2);
        assert_eq!(u16::from_le_bytes([bytes[264], bytes[265]]), 151);
        assert_eq!(u16::from_le_bytes([bytes[266], bytes[267]]), 1);
        assert_eq!(u16::from_le_bytes([bytes[268], bytes[269]]), SKILL_V2_EMPTY_ID);
        assert_eq!(u16::from_le_bytes([bytes[270], bytes[271]]), 0);

        let up = encode_skill_v2_upgrade(18);
        assert_eq!(up, 18u16.to_le_bytes());
        let reset = encode_skill_v2_reset(&[(0, 0)]);
        assert_eq!(reset.len(), 262);
        assert_eq!(u16::from_le_bytes([reset[0], reset[1]]), SKILL_V2_EMPTY_ID);
        assert_eq!(u16::from_le_bytes([reset[2], reset[3]]), 0);
        assert_eq!(u16::from_le_bytes([reset[6], reset[7]]), SKILL_V2_EMPTY_ID);
        assert_eq!(ACTION_TRAIN_SYNC, 0x106F);
        assert_eq!(ACTION_SKILL_V2, 0x1070);
    }

    #[test]
    fn encode_skill_fail_and_change_loc_match_layouts() {
        let ack = encode_skill_fail(269, 0);
        assert_eq!(ack.len(), 6);
        assert_eq!(u16::from_le_bytes([ack[0], ack[1]]), 269);
        assert_eq!(i32::from_le_bytes([ack[2], ack[3], ack[4], ack[5]]), 0);

        let loc = encode_change_loc_for_skill(169, 349);
        assert_eq!(loc.len(), 4);
        assert_eq!(i16::from_le_bytes([loc[0], loc[1]]), 169);
        assert_eq!(i16::from_le_bytes([loc[2], loc[3]]), 349);
    }
}
