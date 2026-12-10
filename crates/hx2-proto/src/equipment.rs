//! 装备与容器相关的线格式。
//!
//! ## 证据来源
//!
//! 全部来自前人 hash-pinned 证据（docs/HX2/前人恢复工作区-协议与数据.md 第 3.2 节，
//! 以及 generated/hx2_container_update_evidence.json、hx2_container_request_evidence.json、
//! hx2_equipment_appearance_evidence.json）。
//!
//! ## 三个独立的东西，别混
//!
//! 1. 容器更新 (5,7,4)：8 字节更新头 + N 条 24 字节记录，服务端下发。
//! 2. 容器开关 (5,7,5) / (5,7,6)：客户端上行，body 只有 4 字节 container id。
//!    **不是 HX3 的 split 语义**，这里没有源容器/源槽位。
//! 3. 装备外观 0x1067：80 字节 = 16 行 x 5 字节，每行 template_id:u32 + smelt_level:u8。
//!    主武器是第 7 行，服务端槽号和客户端槽号一致。
//!
//! ## 已经踩过的坑
//!
//! - 0x1067 的外观引用的 item Thing 必须先创建，否则客户端 210ms 后断开。
//! - 顺序铁律：槽确认 -> 属性重算 -> CLEAN_SHOW。乱序会让客户端显示错。
//! - 容器移动请求里物品 UID 后面那个 DWORD 是 auxiliary/count，不是源槽位。

pub const THING_MAIN_CONTAINER: u16 = 7;  // THING 的容器主消息号。
pub const CONTAINER_SUB_UPDATE: u16 = 4;  // (5,7,4)：容器内容更新（下发）。
pub const CONTAINER_SUB_TAKE_ALL: u16 = 1;  // (5,7,1)：把源容器里的东西整批搬到目标容器（上行）。
/// 「全部拾取」按钮就是这个子消息：payload 8 字节 = `[u32 目标容器][u32 源容器]`。
/// 2026-11-26 实测：点一次发 `02 00 00 00 4C 56 A6 1C`（目标 = 背包 2，源 = 盒子容器号）。
pub const CONTAINER_SUB_OPEN: u16 = 5;  // (5,7,5)：打开容器（上行）。
pub const CONTAINER_SUB_CLOSE: u16 = 6;  // (5,7,6)：关闭容器（上行）。

/// 容器更新包的头部长度：u16 子消息号(4) + u32 容器 id。
///
/// **不是 8**。version.1 ContainerClient.dll 的两段收包把头部吃得很干净：
/// 0x10004760 取走 u16 子消息号，0x100047C0 取走 u32 容器 id，
/// 再把剩下的 nLen - 6 交给 CContainer::OnUpdate（0x10001750），
/// 后者用 nLen / 24 算记录条数并要求 nLen >= 24。
pub const CONTAINER_UPDATE_HEADER_LEN: usize = 6;  // 头部多一个字节，记录就会整体错位。
pub const CONTAINER_RECORD_LEN: usize = 24;  // 一条容器记录的长度。
pub const CONTAINER_RECORD_OFFSET_SLOT: usize = 8;  // 记录里 slot 字段的偏移。
pub const CONTAINER_RECORD_OFFSET_LOCK: usize = 12;  // 记录里 lock 字段的偏移。
pub const CONTAINER_RECORD_OFFSET_AUXILIARY: usize = 16;  // 记录里 auxiliary 字段的偏移（更新包是附加数据，移动请求里是数量）。

pub const CONTAINER_REMOVAL_UID: u32 = 0xFFFF_FFFF;  // 删除一条容器记录时用的哨兵 UID（low 与 high 都是 0xFFFFFFFF）。

pub const EQUIPMENT_CONTAINER_ID: u32 = 1;  // 装备栏容器的固定场景 id（与 thing.rs 的 EQUIPMENT_CONTAINER_ID 一致）。
pub const INVENTORY_CONTAINER_ID: u32 = 2;  // 背包容器的固定场景 id（与 thing.rs 的 INVENTORY_CONTAINER_ID 一致）。

/// 耐久档次变化通知体的长度（`SC_Endure_Change`，pack(1)）。
///
pub const ENDURE_CHANGE_LEN: usize = 3;  // 源码 `Common/DMsgFormat.h:271-281`：`char chPos` + `WORD wEndureRank`。

pub const ACTION_ENDURE: u16 = 106;  // (0x016A) 耐久档次变化通知的 action 号（`MAINACTION_MSGID_ENDURE`）。

/// 编一个耐久档次变化体：格号 1 字节 + 档次 2 字节（小端）。
///
/// 只在**降档**且新档次落进警戒区（`< ENDURE_REMIND` 或归零）时下发；
/// 耐久上限本身不在这个包里，客户端按档次自己画。
pub fn encode_endure_change(slot: u8, rank: u16) -> [u8; ENDURE_CHANGE_LEN] {
    let mut out = [0u8; ENDURE_CHANGE_LEN];
    out[0] = slot;
    out[1..3].copy_from_slice(&rank.to_le_bytes());
    out
}

pub fn decode_endure_change(body: &[u8]) -> Option<(u8, u16)> {  // 解析耐久档次变化体；长度不够返回 None。
    if body.len() < ENDURE_CHANGE_LEN {
        return None;
    }
    Some((body[0], u16::from_le_bytes([body[1], body[2]])))
}

pub const ACTION_CLEAN_SHOW: u16 = 0x1067;  // 装备外观动作号 0x1067。
pub const CLEAN_SHOW_ROWS: usize = 16;  // 外观上下文的行数。
pub const CLEAN_SHOW_ROW_LEN: usize = 5;  // 外观上下文每一行的字节数。
pub const CLEAN_SHOW_LEN: usize = CLEAN_SHOW_ROWS * CLEAN_SHOW_ROW_LEN;  // 外观上下文的总长度（0x50）。
pub const CLEAN_SHOW_MAIN_WEAPON_SLOT: usize = 7;  // 主武器所在的行号。服务端与客户端一致，不需要转换。

/// CEquipment 私有上下文里已知字段的偏移。
///
/// 结构体总长 **108** 字节（不是伪服写的 52）：客户端
/// `CEquipment::OnSetPrivateContext`（ThingClient!0x10011DA0）第一句就是
/// `if (n108 != 108) return 0;`，然后把 108 字节 memcpy 到 `this + 16`。
/// 所以 **body 数据区偏移 = CEquipment 字节偏移 - 0x10**。
///
/// 效果槽的证据在同函数里：`*((WORD *)this + i + 20)`（i = 0..9）就是 10 个效果 ID，
/// 换成 body 偏移 = (20*2) - 0x10 + 2i = **0x18 + 2i**。i 从 0 到 9 正好覆盖
/// 「制造 0~2 / 更新 3~4 / 精炼 5~6 / 宝石 7~9」这 10 个槽，卡片槽 10~12 客户端不读。
pub const EQUIPMENT_OFFSET_TEMPLATE_ID: usize = 0x00;
pub const EQUIPMENT_OFFSET_STACK: usize = 0x04;
pub const EQUIPMENT_OFFSET_FLAGS: usize = 0x08;
/// 精炼 / 升级等级（+N）。
///
/// **待联调确认**：客户端 `CEquipment` 的 vtable 槽 3（`ThingClient!0x10011CD0`）与
/// 槽 30（`0x10012430`）读的都是 `this[7]` = CEquipment 字节 28 = body 偏移 **0x0C**。
/// 这一格我们一向填 0，而原版 +7 装备的名字带 `+7` 后缀，所以假定它是升级次数
/// （`OssEquip::update_count()`，即 `smelt_level >> 2`，不是原始字节）。
/// 若联调发现名字后缀不对，只改这一处常量与填值点。
pub const EQUIPMENT_OFFSET_SMELT_LEVEL: usize = 0x0C;
pub const EQUIPMENT_OFFSET_DURABILITY: usize = 0x10;
pub const EQUIPMENT_OFFSET_DURABILITY_MAX: usize = 0x14;
pub const EQUIPMENT_OFFSET_EFFECTS: usize = 0x18;  // 10 个效果 ID 的起点（每个 u16）。
pub const EQUIPMENT_EFFECT_SLOTS: usize = 10;  // 客户端只读这么多个效果槽。

/// 108 字节里 0x18 之后的 20 字节是 10 个 u16 效果槽，0x2C 到 0x6B 还有 64 字节没有证据。
///
/// 2026-11-24 联调：客户端装备详情页（WndMgr 的 26 段构建器）第 14 段只读效果对象数组，
/// 而效果对象只有 CEquipment 槽 9 会建、工厂却走槽 7，所以词条不显示。为了确认
/// 「0x2C~0x6B 这段私有区有没有被别的 UI 段直接读」，这里在下发时无条件填可识别的
/// 标记值：第 n 个 DWORD（n 从 0 数）= 0x1000 + 0x2C + 4*n。客户端若把某格显示出来，
/// 一眼就能按数值反推偏移。确认无用后删掉这两个常量与 container.rs 的填充循环即可。
/// 升级等级（+N）在私有上下文里的偏移。
///
/// 装备详情页由 26 个小段拼装，第 2 段（`WndMgr!sub_1002C320`）读 `GetPropNum(7)`，
/// 而 `CEquipment::GetPropNum` 的 `case 7` 返回字节 60 = 私有区 **0x2C**；
/// 非 0 时在装备名后面追加 `" +%d"`。2026-11-24 联调实测：填 7 后客户端名字出现 +7。
pub const EQUIPMENT_OFFSET_UPGRADE_LEVEL: usize = 0x2C;
/// 剩余插槽（孔）数在私有上下文里的偏移。
///
/// 第 23 段（`WndMgr!sub_1002DCA0`）读 `GetPropNum(34)` = 字节 64 = 私有区 **0x30**；
/// 非 0 时才拼「剩余 %d 个插槽」并画青色孔位行。2026-11-24 联调实测：填 3 后出现。
pub const EQUIPMENT_OFFSET_FREE_SOCKETS: usize = 0x30;

pub const EQUIPMENT_OFFSET_UNKNOWN_START: usize = 0x2C;
pub const EQUIPMENT_UNKNOWN_DWORD_COUNT: usize = 16;
pub const EQUIPMENT_FLAG_DURABILITY: u32 = 0x7FC;  // 标记「有当前/最大耐久」的 flags 位。
pub const EQUIPMENT_CONTEXT_LEN: usize = 108;  // 私有上下文总长（CEquipment 只认 108）。

/// 容器里的一条记录。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContainerRecord {
    pub uid_low: u32,
    pub uid_high: u32,
    pub slot: u32,
    pub lock: u32,
    pub auxiliary: u32,
    pub reserved: u32,
}

impl ContainerRecord {
    pub fn is_removal(&self) -> bool {  // 是不是一条删除标记。
        self.uid_low == CONTAINER_REMOVAL_UID && self.uid_high == CONTAINER_REMOVAL_UID
    }

    pub fn removal(slot: u32) -> Self {  // 构造一条删除记录。
        Self {
            uid_low: CONTAINER_REMOVAL_UID,
            uid_high: CONTAINER_REMOVAL_UID,
            slot,
            lock: 0,
            auxiliary: 0,
            reserved: 0,
        }
    }

    pub fn encode(&self) -> [u8; CONTAINER_RECORD_LEN] {  // 序列化成 24 字节。
        let mut out = [0u8; CONTAINER_RECORD_LEN];
        out[0..4].copy_from_slice(&self.uid_low.to_le_bytes());
        out[4..8].copy_from_slice(&self.uid_high.to_le_bytes());
        out[CONTAINER_RECORD_OFFSET_SLOT..CONTAINER_RECORD_OFFSET_SLOT + 4]
            .copy_from_slice(&self.slot.to_le_bytes());
        out[CONTAINER_RECORD_OFFSET_LOCK..CONTAINER_RECORD_OFFSET_LOCK + 4]
            .copy_from_slice(&self.lock.to_le_bytes());
        out[CONTAINER_RECORD_OFFSET_AUXILIARY..CONTAINER_RECORD_OFFSET_AUXILIARY + 4]
            .copy_from_slice(&self.auxiliary.to_le_bytes());
        out[20..24].copy_from_slice(&self.reserved.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 解析 24 字节记录。
        if bytes.len() < CONTAINER_RECORD_LEN {
            return None;
        }
        Some(Self {
            uid_low: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            uid_high: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            slot: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            lock: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            auxiliary: u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
            reserved: u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
        })
    }
}

/// 组一个容器更新体（不含 (5,7) 两级消息头）。
///
/// prefix 是 6 字节：u16 CONTAINER_SUB_UPDATE(4) + u32 容器 id。
/// 客户端先判 nLen >= 24 再 nLen / 24，所以空容器就是「只有 6 字节头」。
pub fn encode_container_update_body(prefix: [u8; CONTAINER_UPDATE_HEADER_LEN], records: &[ContainerRecord]) -> Vec<u8> {
    let mut body = Vec::with_capacity(CONTAINER_UPDATE_HEADER_LEN + records.len() * CONTAINER_RECORD_LEN);
    body.extend_from_slice(&prefix);
    for record in records {
        body.extend_from_slice(&record.encode());
    }
    body
}

/// 解析容器更新体，返回头部 8 字节与记录列表。
///
pub fn decode_container_update_body(body: &[u8]) -> Option<([u8; CONTAINER_UPDATE_HEADER_LEN], Vec<ContainerRecord>)> {  // 与客户端一致：去掉 6 字节头后长度必须整除 24；一条记录都没有也算合法（空容器）。
    if body.len() < CONTAINER_UPDATE_HEADER_LEN {
        return None;
    }
    let payload = &body[CONTAINER_UPDATE_HEADER_LEN..];
    if payload.len() % CONTAINER_RECORD_LEN != 0 {
        return None;
    }
    let mut prefix = [0u8; CONTAINER_UPDATE_HEADER_LEN];
    prefix.copy_from_slice(&body[..CONTAINER_UPDATE_HEADER_LEN]);
    let records = payload
        .chunks_exact(CONTAINER_RECORD_LEN)
        .filter_map(ContainerRecord::decode)
        .collect();
    Some((prefix, records))
}

pub fn decode_container_id(body: &[u8]) -> Option<u32> {  // 解客户端打开的容器 id（body 恰好 4 字节）。
    if body.len() != 4 {
        return None;
    }
    Some(u32::from_le_bytes([body[0], body[1], body[2], body[3]]))
}

/// (5,7,0)：客户端请求把一个物品从源容器搬到目标容器（移动 / 堆叠 / 拆分三合一）。
///
/// 证据：version.1 `ContainerClient.dll` 的 `CContainer::AddGoods` 在 0x10001540，
/// 组包后调 0x10001E70 发 msgId 0、长度 32；构造器 0x10002F10 清 7 个 DWORD（28 字节），
/// 字段写入顺序为：目标容器 id -> 目标槽位 -> 物品 UID -> 数量 -> 源容器 id -> 源槽位。
/// 末 4 字节客户端未显式赋值（构造器只清 28），服务端忽略。
///
/// 与 2009 源码 `SContainerAddGoodsContext`（22 字节）不是同一版：
/// version.1 把源/目标容器 id 都收进同一条请求，并多了数量字段。
pub const CONTAINER_SUB_MOVE: u16 = 0;
/// (5,7,2)：客户端请求把某个物品从它当前所在容器移除。
///
/// 证据：`ContainerClient.dll` 0x10001650 取 `pGoods->GetContainer()->GetID()`、
/// `pGoods->GetLocation()`、`pGoods->GetUID()` 后发 msgId 2、长度 16。
pub const CONTAINER_SUB_REMOVE: u16 = 2;

pub const CONTAINER_MOVE_REQUEST_LEN: usize = 32;  // 移动请求的线长（version.1 实测 32，有效字段 28）。
pub const CONTAINER_REMOVE_REQUEST_LEN: usize = 16;  // 移除请求的线长。

/// 客户端移动/添加物品请求。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContainerMoveRequest {
    pub target_container_id: u32,
    pub target_location: i32,
    pub uid_low: u32,
    pub uid_high: u32,
    pub number: i32,
    pub source_container_id: u32,
    pub source_location: i32,
}

impl ContainerMoveRequest {
    pub fn uid(&self) -> i64 {  // 物品的 64 位 UID。
        ((self.uid_high as i64) << 32) | self.uid_low as i64
    }

    pub fn encode(&self) -> [u8; CONTAINER_MOVE_REQUEST_LEN] {  // 序列化成 32 字节（末 4 字节补 0，与客户端一致）。
        let mut out = [0u8; CONTAINER_MOVE_REQUEST_LEN];
        out[0..4].copy_from_slice(&self.target_container_id.to_le_bytes());
        out[4..8].copy_from_slice(&self.target_location.to_le_bytes());
        out[8..12].copy_from_slice(&self.uid_low.to_le_bytes());
        out[12..16].copy_from_slice(&self.uid_high.to_le_bytes());
        out[16..20].copy_from_slice(&self.number.to_le_bytes());
        out[20..24].copy_from_slice(&self.source_container_id.to_le_bytes());
        out[24..28].copy_from_slice(&self.source_location.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 解析 client 发来的移动请求（接受 28 或 32 字节两种尾巴）。
        if bytes.len() < 28 {
            return None;
        }
        Some(Self {
            target_container_id: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            target_location: i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            uid_low: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            uid_high: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            number: i32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
            source_container_id: u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
            source_location: i32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]),
        })
    }
}

/// 客户端移除物品请求。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContainerRemoveRequest {
    pub uid_low: u32,
    pub uid_high: u32,
    pub source_container_id: u32,
    pub source_location: i32,
}

impl ContainerRemoveRequest {
    pub fn uid(&self) -> i64 {  // 物品的 64 位 UID。
        ((self.uid_high as i64) << 32) | self.uid_low as i64
    }

    pub fn encode(&self) -> [u8; CONTAINER_REMOVE_REQUEST_LEN] {  // 序列化成 16 字节。
        let mut out = [0u8; CONTAINER_REMOVE_REQUEST_LEN];
        out[0..4].copy_from_slice(&self.uid_low.to_le_bytes());
        out[4..8].copy_from_slice(&self.uid_high.to_le_bytes());
        out[8..12].copy_from_slice(&self.source_container_id.to_le_bytes());
        out[12..16].copy_from_slice(&self.source_location.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 解析 client 发来的移除请求。
        if bytes.len() < CONTAINER_REMOVE_REQUEST_LEN {
            return None;
        }
        Some(Self {
            uid_low: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            uid_high: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            source_container_id: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            source_location: i32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
        })
    }
}

/// 一行的外观：模板 ID + 熔炼等级。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CleanShowRow {
    pub template_id: u32,
    pub smelt_level: u8,
}

impl CleanShowRow {
    pub fn empty() -> Self {  // 空槽位（template_id = 0）。
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.template_id == 0
    }
}

/// 0x1067 的完整外观上下文：16 行。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CleanShow {
    pub rows: [CleanShowRow; CLEAN_SHOW_ROWS],
}

impl CleanShow {
    pub fn empty() -> Self {  // 全空外观（16 个零行）。空装备时必须发这个，不能不发。
        Self::default()
    }

    pub fn set(&mut self, slot: usize, template_id: u32, smelt_level: u8) {  // 设置某一槽位。槽号超出 16 或被忽略。
        if slot < CLEAN_SHOW_ROWS {
            self.rows[slot] = CleanShowRow {
                template_id,
                smelt_level,
            };
        }
    }

    pub fn get(&self, slot: usize) -> Option<CleanShowRow> {  // 读某一槽位。
        self.rows.get(slot).copied()
    }

    pub fn main_weapon(&self) -> CleanShowRow {  // 主武器行。
        self.rows[CLEAN_SHOW_MAIN_WEAPON_SLOT]
    }

    pub fn encode(&self) -> [u8; CLEAN_SHOW_LEN] {  // 序列化成 80 字节。
        let mut out = [0u8; CLEAN_SHOW_LEN];
        for (index, row) in self.rows.iter().enumerate() {
            let base = index * CLEAN_SHOW_ROW_LEN;
            out[base..base + 4].copy_from_slice(&row.template_id.to_le_bytes());
            out[base + 4] = row.smelt_level;
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 解析 80 字节。
        if bytes.len() < CLEAN_SHOW_LEN {
            return None;
        }
        let mut rows = [CleanShowRow::default(); CLEAN_SHOW_ROWS];
        for (index, row) in rows.iter_mut().enumerate() {
            let base = index * CLEAN_SHOW_ROW_LEN;
            row.template_id = u32::from_le_bytes([
                bytes[base],
                bytes[base + 1],
                bytes[base + 2],
                bytes[base + 3],
            ]);
            row.smelt_level = bytes[base + 4];
        }
        Some(Self { rows })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn endure_change_is_three_bytes_little_endian() {
        let body = super::encode_endure_change(7, 100);
        assert_eq!(body, [7, 100, 0]);
        assert_eq!(super::decode_endure_change(&body), Some((7, 100)));
        let zero = super::encode_endure_change(15, 0);
        assert_eq!(zero, [15, 0, 0]);
        assert_eq!(super::decode_endure_change(&zero), Some((15, 0)));
        assert_eq!(super::decode_endure_change(&[1, 2]), None);
    }

    use super::*;

    #[test]
    fn container_record_is_24_bytes_with_evidence_offsets() {
        let record = ContainerRecord {
            uid_low: 0x1122_3344,
            uid_high: 0x5566_7788,
            slot: 5,
            lock: 1,
            auxiliary: 99,
            reserved: 0,
        };
        let bytes = record.encode();
        assert_eq!(bytes.len(), 24);
        assert_eq!(&bytes[0..4], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &0x5566_7788u32.to_le_bytes());
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 5);
        assert_eq!(u32::from_le_bytes(bytes[12..16].try_into().unwrap()), 1);
        // 物品 UID 后面这个字段是 auxiliary/count，不是源槽位
        assert_eq!(u32::from_le_bytes(bytes[16..20].try_into().unwrap()), 99);
        assert_eq!(ContainerRecord::decode(&bytes), Some(record));
    }

    #[test]
    fn removal_record_uses_all_ones_uid() {
        let record = ContainerRecord::removal(3);
        assert!(record.is_removal());
        let bytes = record.encode();
        assert_eq!(&bytes[0..4], &[0xFF; 4]);
        assert_eq!(&bytes[4..8], &[0xFF; 4]);
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 3);
        assert!(!ContainerRecord::default().is_removal());
    }

    #[test]
    fn update_body_is_header_plus_whole_records() {
        let records = [
            ContainerRecord {
                uid_low: 1,
                uid_high: 0,
                slot: 0,
                lock: 0,
                auxiliary: 0,
                reserved: 0,
            },
            ContainerRecord::removal(1),
        ];
        let body = encode_container_update_body([4, 0, 1, 0, 0, 0], &records);
        // 客户端用 (nLen - 6) / 24 算条数，所以必须整除
        assert_eq!(body.len(), CONTAINER_UPDATE_HEADER_LEN + 2 * CONTAINER_RECORD_LEN);
        assert_eq!((body.len() - CONTAINER_UPDATE_HEADER_LEN) % CONTAINER_RECORD_LEN, 0);

        let (prefix, decoded) = decode_container_update_body(&body).expect("应当能解");
        assert_eq!(prefix[0], 4);
        assert_eq!(decoded.len(), 2);
        assert!(!decoded[0].is_removal());
        assert!(decoded[1].is_removal());
    }

    #[test]
    fn update_body_rejects_short_and_unaligned() {
        assert!(decode_container_update_body(&[0u8; 23]).is_none());
        let mut body = vec![0u8; CONTAINER_UPDATE_HEADER_LEN + CONTAINER_RECORD_LEN];
        body.push(0);
        assert!(decode_container_update_body(&body).is_none(), "除不尽 24 要拒");
    }

    #[test]
    fn container_id_is_exactly_four_bytes() {
        assert_eq!(decode_container_id(&1u32.to_le_bytes()), Some(1));
        assert_eq!(decode_container_id(&[1, 0, 0]), None);
        assert_eq!(decode_container_id(&[1, 0, 0, 0, 0]), None);
    }

    #[test]
    fn clean_show_is_eighty_bytes_sixteen_rows_of_five() {
        assert_eq!(CLEAN_SHOW_LEN, 80);
        assert_eq!(CLEAN_SHOW_ROWS, 16);
        assert_eq!(CLEAN_SHOW_ROW_LEN, 5);

        let mut show = CleanShow::empty();
        show.set(CLEAN_SHOW_MAIN_WEAPON_SLOT, 1234, 7);
        let bytes = show.encode();
        assert_eq!(bytes.len(), 80);
        // 第 7 行起点 = 7 * 5 = 35
        let base = CLEAN_SHOW_MAIN_WEAPON_SLOT * CLEAN_SHOW_ROW_LEN;
        assert_eq!(base, 35);
        assert_eq!(u32::from_le_bytes(bytes[base..base + 4].try_into().unwrap()), 1234);
        assert_eq!(bytes[base + 4], 7);
        assert_eq!(show.main_weapon().template_id, 1234);
        assert_eq!(CleanShow::decode(&bytes), Some(show));
    }

    #[test]
    fn clean_show_empty_is_all_zero() {
        let bytes = CleanShow::empty().encode();
        assert_eq!(bytes, [0u8; 80]);
        // 空槽位不能被当成有装备
        let show = CleanShow::decode(&bytes).unwrap();
        assert!(show.get(0).unwrap().is_empty());
        assert!(show.main_weapon().is_empty());
    }

    #[test]
    fn clean_show_ignores_out_of_range_slot() {
        let mut show = CleanShow::empty();
        show.set(16, 999, 1);
        show.set(usize::MAX, 999, 1);
        assert_eq!(show.get(16), None);
        assert!(show.encode().iter().all(|byte| *byte == 0));
    }

    #[test]
    fn clean_show_rejects_short_body() {
        assert!(CleanShow::decode(&[0u8; 79]).is_none());
        assert!(CleanShow::decode(&[0u8; 80]).is_some());
    }

    #[test]
    fn container_message_numbers_match_evidence() {
        assert_eq!(THING_MAIN_CONTAINER, 7);
        assert_eq!(CONTAINER_SUB_UPDATE, 4);
        assert_eq!(CONTAINER_SUB_MOVE, 0);
        assert_eq!(CONTAINER_SUB_REMOVE, 2);
        assert_eq!(CONTAINER_SUB_OPEN, 5);
        assert_eq!(CONTAINER_SUB_CLOSE, 6);
        assert_eq!(ACTION_CLEAN_SHOW, 0x1067);
        // 不是原厂的 CSC_CLEAN_SHOW 0x011E
        assert_ne!(ACTION_CLEAN_SHOW, crate::msgid::msgid::CSC_CLEAN_SHOW);
    }

    #[test]
    fn move_request_round_trips_at_field_offsets() {
        let request = ContainerMoveRequest {
            target_container_id: 2,
            target_location: 7,
            uid_low: 0x1122_3344,
            uid_high: 0x5566_7788,
            number: 3,
            source_container_id: 1,
            source_location: 5,
        };
        let bytes = request.encode();
        assert_eq!(bytes.len(), CONTAINER_MOVE_REQUEST_LEN);
        assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(bytes[4..8].try_into().unwrap()), 7);
        // 服务端只看前 28 字节，末 4 字节客户端未赋值，必须容忍任意值
        assert_eq!(ContainerMoveRequest::decode(&bytes), Some(request));
        assert_eq!(request.uid(), 0x5566_7788_1122_3344u64 as i64);

        let mut short = bytes[..28].to_vec();
        short.extend_from_slice(&[0xEE; 4]);
        assert_eq!(ContainerMoveRequest::decode(&short), Some(request));
        assert_eq!(ContainerMoveRequest::decode(&bytes[..27]), None);
    }

    #[test]
    fn remove_request_round_trips_and_carries_source_slot() {
        let request = ContainerRemoveRequest {
            uid_low: 0xAAAA_BBBB,
            uid_high: 0xCCCC_DDDD,
            source_container_id: 2,
            source_location: 11,
        };
        let bytes = request.encode();
        assert_eq!(bytes.len(), CONTAINER_REMOVE_REQUEST_LEN);
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(bytes[12..16].try_into().unwrap()), 11);
        assert_eq!(ContainerRemoveRequest::decode(&bytes), Some(request));
        assert_eq!(ContainerRemoveRequest::decode(&bytes[..15]), None);
    }
}
