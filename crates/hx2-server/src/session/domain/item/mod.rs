//! 物品与装备：实体、账本、容器下发、使用、穿戴、仓库、商店、地面掉落与掉落箱。

pub(crate) mod affix_gen;
pub(crate) mod depot;
pub(crate) mod ground;
pub(crate) mod dropchest;
pub(crate) mod effect;
pub(crate) mod endure;
pub(crate) mod inventory;
pub(crate) mod shop;

pub(crate) use effect::use_consumable;

use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_config::Config;
use hx2_proto::thing::{CMD_ROOT_THING, THING_MAIN_PRIVATE_CONTEXT, THING_MAIN_PUBLIC_CONTEXT};
use hx2_proto::wire::THING_ACTION_HEAD_LEN;
use hx2_proto::equipment::{
    EQUIPMENT_EFFECT_SLOTS, EQUIPMENT_OFFSET_EFFECTS, EQUIPMENT_OFFSET_UNKNOWN_START,
    EQUIPMENT_UNKNOWN_DWORD_COUNT,
};

use crate::session::infra::send_via;
use crate::session::infra::store::{load_goods_book};
use crate::session::AppState;

/// 物品域运行时状态：地面掉落箱与开箱节流，只活一次进程（重启后地上清空）。
pub(crate) struct ItemState {
    /// 地上还没被捡走的掉落箱：实体 id → 盒内容。
    pub(crate) drop_chests: HashMap<i64, ground::DropChest>,
    /// 开箱响应节流：客户端把 0x103B 连发，逐条回「开窗」会让窗口反复重建；
    /// 键 = (角色 id, 盒子 id)，值 = 上次响应时刻。
    pub(crate) box_open_at: HashMap<(i32, i64), Instant>,
    /// 每个在线角色攒下的耐久事件（攻击/受伤/死亡次数），存盘节拍里统一结算。
    /// 每击落库会让 SQLite 成为瓶颈，攒批完全等价（见 domain/item/endure.rs）。
    pub(crate) wear_counters: HashMap<i64, endure::WearCounter>,
}

impl ItemState {
    pub(crate) fn new() -> Self {
        Self {
            drop_chests: HashMap::new(),
            box_open_at: HashMap::new(),
            wear_counters: HashMap::new(),
        }
    }
}

/// 是否把「剩余孔位」下发到装备私有区 0x30。
///
/// 客户端详情页段 21（`WndMgr!sub_1002DCA0`）拿到非 0 才画「剩余 N 个插槽」这一行，
/// 拿到 0 就整段不画。所以这一格**天然就是动态的**：3 孔镶满 = 0 = 不显示，
/// 有孔没镶 = N = 显示「剩余 N 个插槽」。
///
/// 玩家 2026-11-25 定案：孔位本来就是动态的（掉落随机 0~3 孔），必须真往下发。
/// 之前发 0 是因为 mock 装备「3 个凹槽 + 3 颗宝石」自相矛盾，看起来像永远剩 3 孔。
///
/// 真值来自 `OssEquip::slot_count()`（`smelt_level` 低 2 位）；镶嵌一颗宝石 =
/// 低 2 位 −1（N→N−1）+ 往 `wGemID`（`effect_buf` 第 7/8/9 槽）写效果 ID，词条 +1。

/// 联调探针掩码：第 n 位为 1 时，物品私有上下文 body 的 0x2C + 4n 那一格填标记值
/// 0x1000 + 0x2C + 4n。0（默认）= 一格都不填。
///
/// 为什么做成运行时开关：2026-11-24 一次性填满 16 格后，客户端只要把鼠标移到装备上
/// 就会在 WndMgr 的栈保护检查处直接终止（事件日志 0xc0000409 @ WndMgr+0x9CE56）。
/// 已知 WndMgr!sub_10036BB0 会读 body 0x2C 跟模板需求值比大小，其余 15 格没有读取证据，
/// 用逐格开关二分才能定位是哪一格的什么语义把栈写爆。
pub(crate) static FILL_PROBE_MASK: AtomicU32 = AtomicU32::new(0);


/// 设置探针掩码，返回设置前的旧值。
pub(crate) fn set_fill_probe_mask(mask: u32) -> u32 {
    FILL_PROBE_MASK.swap(mask, Ordering::Relaxed)
}

/// 当前探针掩码。
pub(crate) fn fill_probe_mask() -> u32 {
    FILL_PROBE_MASK.load(Ordering::Relaxed)
}
/// 联调探针覆盖表：body 偏移 -> 值，默认空表 = 不覆盖任何字节。
///
/// 与下面的按位掩码相比，这里能填真实语义值，用来问客户端「这一格填什么才画得出来」：
/// 0x2C = 升级等级（第 2 段代码拼 " +N"），0x30 = 剩余插槽数（第 23 段拼「剩余 N 个插槽」并画青孔）。
pub(crate) static FILL_PROBE_VALUES: std::sync::OnceLock<std::sync::Mutex<Vec<(usize, u32)>>> =
    std::sync::OnceLock::new();

pub(crate) fn probe_values_cell() -> &'static std::sync::Mutex<Vec<(usize, u32)>> {
    FILL_PROBE_VALUES.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

/// 设置覆盖表，返回设置前的旧表。
pub(crate) fn set_fill_probe_values(values: Vec<(usize, u32)>) -> Vec<(usize, u32)> {
    let mut guard = match probe_values_cell().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    std::mem::replace(&mut *guard, values)
}

/// 当前覆盖表。
pub(crate) fn fill_probe_values() -> Vec<(usize, u32)> {
    let guard = match probe_values_cell().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.clone()
}



/// 容器子系统消息码：`ROOTTHING_SC_CONTAINER = 7`。
///
/// 客户端发 `(5,7)` 请求时，body 6 字节 = `[u16 operation][u32 container_id]`；
/// 服务端回 `(5,7,4)` 更新包：`[u16 5][u16 7][u16 4][u32 container_id]` + 每条 24 字节
/// `[u32 物品低位][u32 物品高位][u32 槽位][12 字节 0]`。
///
/// 依据：伪服 `container_wire.py`（从 ContainerClient.dll 反出）与
/// `probe.*.stdout.log` 里 "container request operation=5 container_id=1/2"。
pub const THING_SC_CONTAINER: u16 = 7;
// 容器更新子消息号（4）已由 hx2_proto::equipment::CONTAINER_SUB_UPDATE 承担，这里不再重复定义。
// 容器号是协议契约（客户端写死 1=装备栏 / 2=背包），定义在 `hx2_proto::equipment`，
// 这里转发成物品域的名字，域内与 contract 统一从本域取。
pub(crate) use hx2_proto::equipment::{EQUIPMENT_CONTAINER_ID as CONTAINER_EQUIPMENT, INVENTORY_CONTAINER_ID as CONTAINER_INVENTORY};

/// 商店货架容器号（客户端商店窗口固定用 8）。
pub(crate) const SHOP_CONTAINER_ID: u32 = 8;

/// 客户端补丁在 0x1042 包 body[16..20] 写的「窗口状态上报」dword。
///
/// 客户端打开 / 关闭装备栏、仓库窗口时**一个包都不发**（2026-12-03 查了 141 个
/// 服务端日志：容器打开请求 0 条，容器关闭只有 3 条），服务端没有任何办法知道
/// 这些窗口开没开。所以补丁在每次右键时把当前窗口状态捎上来：
///   body[16] 低 7 位 == 0xA4 表示这个字段有效（0xA5 = 装备栏可见，0xA4 = 隐藏）
///   body[16] bit0 = 装备栏（人物面板，窗口 125）可见
/// 只报装备栏、不报仓库：WndMgr 代码洞放不下两次窗口查询（2026-12-08 决定）。
pub const QUICK_PANEL_REPORT_MARK: u8 = 0xA5;



/// 物品实例 UID 的高 32 位：高 16 位是地图号、低 16 位是物件分类。
///
pub(crate) fn goods_uid_high(map_id: i32) -> u32 {  // 分类 4 来自伪服 `equipment_context.py` 的 `EQUIPMENT_THING_CLASS_ID = 4`。
    ((map_id as u32) << 16) | GOODS_THING_CLASS_ID
}

/// 物品私有上下文的头里那个 class 字段：**4**（不是 2）。
///
/// 证据（REA 反编译 ThingClient.dll，ImageBase 0x10000000）：
/// 私有上下文的 class 工厂表在 `.data` 起始 `DAT_10047000`，
/// `CThingFactory::CreateThing`（`0x1000CEF0`）查表结果是：
/// `funcs[0]=0`、`funcs[1]=0x1000D0E0`（内部写 `CHero::vftable`，主角）、`funcs[2]=0`、`funcs[3]=0`、
/// `funcs[4]=0x1000F270`（物品工厂）、`funcs[5..7]=0`。
/// 所以**合法 class 只有 1（主角）和 4（物品）**，2 是空表项 —— 这就是实测报
/// `CreateThing() : dwThingClassID = 2 is Invalid!` 的原因。
pub(crate) const GOODS_THING_CLASS_ID: u32 = 4;

/// 物品私有上下文**数据区**的长度，由客户端按物品大类硬校验，短一字节就建不出来。
///
/// 证据（ThingClient.dll 反编译）：
/// - `CEquipment::OnSetPrivateContext`（`0x10011D50`）：`if (nLen == 0x6C) memcpy(this+0x10, data, 0x6C);`
///   返回 `nLen == 0x6C` —— 装备数据区必须 **108** 字节。
/// - `CMedicament::OnSetPrivateContext`（`0x10014640`）：`if (nLen == 0x29) memcpy(this+0x10, data, 0x29);`
///   —— 药品数据区必须 **41** 字节。
/// - 物品工厂 `0x1000F270` 先要求 `nLen >= 0x10`，再用 `*data`（模板 ID）查物品模板表，
///   按模板 `+0x24` 处的「物品类」分到 `CEquipment / CMedicament / CWarrant / CValuables`，
///   最后调该类的 `+0x1c` 做上面的长度校验。
///
/// 伪服把装备数据区当成 52 字节（`EQUIPMENT_PRIVATE_CONTEXT_SIZE = 0x34`），长度对不上，
/// 所以它的装备一直 `Failed!`。
pub(crate) const EQUIPMENT_CONTEXT_LEN: usize = 0x6C;
pub(crate) const MEDICAMENT_CONTEXT_LEN: usize = 0x29;  // 药品数据区长度，见 `EQUIPMENT_CONTEXT_LEN` 的注释。
/// 凭证 / 元宝的数据区长度，两者都是 36。
///
/// 证据：`CWarrant` vtable 槽 7 → `0x1001C7D0`、`CValuables` vtable 槽 7 →
/// `0x1001BE80`，两个函数体都是 `if (nLen != 36) return 0;`。
pub(crate) const OTHER_CONTEXT_LEN: usize = 36;
pub(crate) const GOODS_RUNTIME_FLAGS: u32 = 0x7FC;  // 物品私有上下文里的运行期标志位，伪服固定 0x7FC。
/// 让客户端画「附加属性（词条）」的那一位。
///
/// 依据 `WndMgr!sub_100399F0` 伪 C：先取 `tooltip[+28]`（物品实例），
/// 走 `实例 -> vtable[6]` 得 `CThingClass`，再 `CThingClass -> vtable[5]` =
/// `(flags & 0x800) != 0`；为 0 就直接跳过整段附加属性循环。
/// `0x7FC` 只覆盖 bit2~bit10，bit11 从来没有发过 —— 这就是
/// 「面板算进了词条、但装备详情页一条都不显示」的原因。
/// 改位之前先确认别处没把这一位当别的语义用。
pub(crate) const GOODS_AFFIX_VISIBLE_FLAG: u32 = 0x800;

/// 物品数据区长度：查 `hx2-config` 的物品表，按「物品类」列选。
///
/// 四张配置表的「物品类」列就是客户端物品工厂的分派键（1 装备 / 2 药品 /
/// 3 凭证 / 4 元宝），四类 vtable 槽 7 校验的长度各不相同，见
/// `EQUIPMENT_CONTEXT_LEN` / `MEDICAMENT_CONTEXT_LEN` / `OTHER_CONTEXT_LEN`。
pub(crate) fn goods_context_len(config: &Config, goods_id: i32) -> usize {
    match config.goods.get(goods_id).map(|prop| prop.class) {
        Some(hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT) => EQUIPMENT_CONTEXT_LEN,
        Some(hx2_proto::goods::CLIENT_GOODS_CLASS_MEDICAMENT) => MEDICAMENT_CONTEXT_LEN,
        // 凭证 / 元宝是 36；配置表里查不到的物品客户端模板表里也没有，
        // 根本建不出来，给最短的合法长度只为不 panic。
        Some(_) | None => OTHER_CONTEXT_LEN,
    }
}


/// 下发一件物品的私有上下文（整包 16 字节头 + 数据区）。
///
/// 布局：`<HHIIHH>` 头 = (5, 1, uid_low, uid_high, class=4, 0)，
/// 数据区 = template_id / stack / flags=0x7FC / 0 / 当前耐久 / 最大耐久 / 补 0 到 108（装备）或 41（药品）。
///
/// **数据区长度必须精确**：客户端 `CEquipment::OnSetPrivateContext` 只接受 108 字节、
/// `CMedicament::OnSetPrivateContext` 只接受 41 字节，长度不等直接返回 0（表现为 `Failed!`）。
pub(crate) fn send_item_context(  // 伪服的 52 字节常量是错的，见 `EQUIPMENT_CONTEXT_LEN` 的注释。
    config: &Config,
    writer: &Sender<Vec<u8>>,
    uid_low: u32,
    uid_high: u32,
    template_id: u32,
    stack: u32,
    smelt_level: u32,
    socket_count: u32,
    cur_endure: u32,
    max_endure: u32,
    effects: &[u8],
    bound_display: bool,
) -> io::Result<()> {
    // 客户端 `WndMgr!sub_100399F0` 画附加属性之前有一道前置判断
    // （`(*(this+28) -> 槽6) -> 槽5 != 0`）：槽 5 判的是 `flags & 0x800`（bit11），
    // 不是 bit1。bit1（原厂名为 `OSS_FLAG_IDENTIFY`）只控制详情页「已绑定」字样，
    // 两位语义不同，都在这里发，别合并。
    let mut runtime_flags = GOODS_RUNTIME_FLAGS | GOODS_AFFIX_VISIBLE_FLAG;
    if bound_display {
        runtime_flags |= u32::from(hx2_proto::goods::OSS_FLAG_IDENTIFY);
    }
    // 数据区长度由物品类决定（装备 108 / 药品 41 / 凭证·元宝 36），查配置表。
    let context_len = goods_context_len(config, template_id as i32);
    let mut packet = Vec::with_capacity(16 + context_len);
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    // 装备走 (5,2) 公共上下文，其余物品仍走 (5,1) 私有上下文。
    //
    // 依据（客户端源码与二进制双向咬合）：
    // - `SrcClient/Game/MsgReceiver.cpp:66/196`：(5,1) 走 OnSetPrivateContext /
    //   CreatePrivateThing，(5,2) 走 OnSetPublicContext / CreatePublicThing，两者报文头相同。
    // - ThingClient.dll 两张工厂分发表里 class 4 恰好指向两个不同工厂：私有表 0x1000F270、
    //   公共表 0x1000F7E0。两者逐指令相同，唯一差别是虚槽 —— 私有调 +0x1C（slot7 =
    //   0x10011D50，只 memcpy 108 字节），公共调 +0x24（slot9 = 0x10011DA0，memcpy 后
    //   循环 10 格把效果对象建到 this+164+4i）。
    // - 装备详情页第 14 段（WndMgr!0x1002D3E0）读的就是这个效果对象数组，而数组只有
    //   slot9 会填 —— 发 (5,1) 时词条一条都画不出来，这是「面板有、详情页没有」的根因。
    //
    // 原厂也是这么发的：`SrcServer/ThingServer/ActorPartEquip.cpp:329` 与
    // `ActorPartPacket.cpp:2826` 都取 `OnGetPublicContext` 装 MULTI 包；客户端
    // `Equipment.cpp:175` 的注释写明私有上下文「仅用于玩家间传送此物品的信息」。
    let context_main = if context_len == EQUIPMENT_CONTEXT_LEN {
        THING_MAIN_PUBLIC_CONTEXT
    } else {
        THING_MAIN_PRIVATE_CONTEXT
    };
    packet.extend_from_slice(&context_main.to_le_bytes());
    packet.extend_from_slice(&uid_low.to_le_bytes());
    packet.extend_from_slice(&uid_high.to_le_bytes());
    packet.extend_from_slice(&(GOODS_THING_CLASS_ID as u16).to_le_bytes());
    packet.extend_from_slice(&0u16.to_le_bytes());
    packet.extend_from_slice(&template_id.to_le_bytes());
    packet.extend_from_slice(&stack.to_le_bytes());
    packet.extend_from_slice(&runtime_flags.to_le_bytes());
    // 0x0C：精炼 / 升级等级（+N）。客户端 CEquipment 的 vtable 槽 3 与槽 30 都读这一格，
    // 原版 +7 装备名字后面的 `+7` 就靠它；填 0 时客户端认为这是白装。
    packet.extend_from_slice(&smelt_level.to_le_bytes());
    packet.extend_from_slice(&cur_endure.to_le_bytes());
    packet.extend_from_slice(&max_endure.to_le_bytes());
    packet.resize(16 + context_len, 0);
    // 0x2C = 升级等级（+N），0x30 = 剩余插槽数。这两格 2026-11-24 联调实证：
    // 填 7/3 后客户端名字出现 +7、详情页出现「剩余 3 个插槽」并画青孔行。
    // 注意 0x0C 那格客户端并不用来拼名字后缀，名字的 +N 只认 0x2C。
    if context_len == EQUIPMENT_CONTEXT_LEN {
        let upgrade = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_UPGRADE_LEVEL;
        let sockets = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_FREE_SOCKETS;
        packet[upgrade..upgrade + 4].copy_from_slice(&smelt_level.to_le_bytes());
        // 0x30 = 剩余孔位（`OssEquip::slot_count()` 减已镶）。客户端详情页段 21
        // 拿到非 0 才画「剩余 N 个插槽」；3 孔镶满 = 0 = 整段不画。
        packet[sockets..sockets + 4].copy_from_slice(&socket_count.to_le_bytes());
    }
    // 装备的附加属性（词条）：客户端 CEquipment::OnSetPrivateContext
    // （ThingClient!0x10011DA0）把 108 字节拷到 this+16 之后，按
    // `*((WORD *)this + i + 20)` 读 10 个效果 ID，换成 body 偏移就是 0x18 + 2*i。
    // i 从 0 到 9 = 制造 0~2 / 更新 3~4 / 精炼 5~6 / 宝石 7~9；卡片槽 10~12 客户端不读。
    if effects.len() >= EQUIPMENT_EFFECT_SLOTS * 2
        && context_len >= EQUIPMENT_OFFSET_EFFECTS + EQUIPMENT_EFFECT_SLOTS * 2
    {
        for index in 0..EQUIPMENT_EFFECT_SLOTS {
            let offset = 16 + EQUIPMENT_OFFSET_EFFECTS + index * 2;
            packet[offset] = effects[index * 2];
            packet[offset + 1] = effects[index * 2 + 1];
        }
    }
    // 2026-11-24 联调探针（高优先级）：按覆盖表把真实语义值写进私有区。
    // 只在 offset >= 0x2C 时生效，绝不碰模板 ID / 数量 / flags / 耐久 / 效果 ID 这些已确认字段。
    if context_len == EQUIPMENT_CONTEXT_LEN {
        for (probe_offset, probe_value) in fill_probe_values() {
            if probe_offset < EQUIPMENT_OFFSET_UNKNOWN_START || probe_offset + 4 > context_len {
                continue;
            }
            let start = 16 + probe_offset;
            if start + 4 > packet.len() {
                continue;
            }
            packet[start..start + 4].copy_from_slice(&probe_value.to_le_bytes());
        }
    }
    // 2026-11-24 联调探针（受 FILL_PROBE_MASK 控制，默认全关）：0x2C~0x6B 这 64 字节原本没有
    // 客户端读取证据，填可识别标记（第 n 个 DWORD = 0x1000 + 0x2C + 4*n）用来问清哪一格被读。
    // 一次性全填会让客户端悬停即崩（WndMgr 栈保护），所以改成逐格开关后要一格一格试。
    let probe_mask = fill_probe_mask();
    if probe_mask != 0
        && context_len == EQUIPMENT_CONTEXT_LEN
        && context_len >= EQUIPMENT_OFFSET_UNKNOWN_START + EQUIPMENT_UNKNOWN_DWORD_COUNT * 4
    {
        for index in 0..EQUIPMENT_UNKNOWN_DWORD_COUNT {
            if probe_mask & (1u32 << index) == 0 {
                continue;
            }
            let value = (0x1000u32 + (EQUIPMENT_OFFSET_UNKNOWN_START + index * 4) as u32).to_le_bytes();
            let offset = 16 + EQUIPMENT_OFFSET_UNKNOWN_START + index * 4;
            packet[offset..offset + 4].copy_from_slice(&value);
        }
    }
    // 联调诊断：装备带词条时把实际发出的字节打出来，
    // 用来区分「服务端没发对」和「客户端收到了但不显示」。
    if context_len == EQUIPMENT_CONTEXT_LEN && effects.iter().any(|byte| *byte != 0) {
        let ids: Vec<u16> = (0..EQUIPMENT_EFFECT_SLOTS)
            .map(|index| u16::from_le_bytes([effects[index * 2], effects[index * 2 + 1]]))
            .filter(|id| *id != 0)
            .collect();
        eprintln!(
            "[装备上下文] 物品 {} uid={:#010X}{:#010X} 包长 {} 效果槽 {:?}",
            template_id,
            uid_high,
            uid_low,
            packet.len(),
            ids
        );
    }
    send_via(writer, &packet)
}

/// 下发一个容器的全部内容：先逐件发物品私有上下文，再发 (5,7,4) 容器记录。
///
/// 顺序有讲究：客户端收到 (5,7,4) 的 uid 后会立刻去自己的物件表里查那件物品，
/// 上下文没先到就会显示空格子（伪服 `send_container_sync_response` 的注释也强调了
pub(crate) fn send_container_contents(  // 「Reply after all referenced world Things exist」）。
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    container_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    // 商店货架不是账本里的容器（商品不存档、每次开窗由 send_shop_goods 现铺），
    // 任何「补发」都只会命中下面的 None 分支、回一整包删除标记，把刚铺好的货清干净。
    // 客户端打开商店窗口后会立刻发 (5,7,5) 来问这个容器有什么 —— 那条请求必须不回，
    // 否则 22 件货在客户端存活不到一帧（2026-12-04 实证：一次点 NPC 会产生两条
    // 36 条记录的 (5,7,4)，第二条全是 uid=0xFFFFFFFF 的删除标记，容器 items 被清空）。
    if container_id == SHOP_CONTAINER_ID {
        return Ok(());
    }
    let map_id = current_map_id(state, actor_id);
    let uid_high = goods_uid_high(map_id);
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let Some(container) = book.container(container_id) else {
        // 这个容器号不在物品账本里（交易栏、地面容器等）：按默认格数把每一格
        // 都发成删除，客户端才不会留着上一次打开时建的对象。
        let capacity = hx2_world::Container::default_capacity(container_id);
        let records: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
            .map(hx2_proto::equipment::ContainerRecord::removal)
            .collect();
        return send_container_update(peer, container_id, &records, writer);
    };
    // 物品上下文只发有物品的格子 —— 空格没有对象可建。
    for (_place, goods) in container.iter() {
        send_goods_context(
            &state.config,
            writer,
            goods.uid.max(1) as u32,
            uid_high,
            goods,
        )?;
    }
    // 记录必须**铺满容量**。客户端 `CContainer::OnUpdate`（`0x10001750`）只处理记录里
    // 出现的 slot，某格这次不在记录里它不会删 —— 本地的旧对象就留在那儿了。
    // 这正是「把装备拖到某格，那格显示成之前放过的药水」的原因：客户端那一格
    // 还挂着更早一次打开的残留对象，而服务端只把「现在有物品的格」发了下去。
    // 空格一律发删除标记 `(MAX, MAX, slot)`，客户端按判据 `(uid_high & uid_low) == 0xFFFFFFFF` 清掉。
    let capacity = container.capacity();
    let records: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
        .map(|slot| match container.get(slot as i32) {
            Some(goods) => hx2_proto::equipment::ContainerRecord {
                uid_low: goods.uid.max(1) as u32,
                uid_high,
                slot,
                lock: 0,
                auxiliary: 0,
                reserved: 0,
            },
            None => hx2_proto::equipment::ContainerRecord::removal(slot),
        })
        .collect();
    send_container_update(peer, container_id, &records, writer)
}


pub(crate) fn current_map_id(state: &Arc<AppState>, actor_id: i32) -> i32 {  // 当前角色所在地图号。物品 uid 的高 32 位要用它（高 16 位地图号、低 16 位物件分类）。
    let Ok(database) = state.database.lock() else {
        return 0;
    };
    hx2_db::actor::load(&database, actor_id)
        .ok()
        .flatten()
        .map(|record| record.lCurMapID as i32)
        .unwrap_or(0)
}

pub(crate) fn send_goods_context(  // 下发一件账本物品的私有上下文（把 Goods 的耐久取出来再调 send_item_context）。
    config: &Config,
    writer: &Sender<Vec<u8>>,
    uid_low: u32,
    uid_high: u32,
    goods: &hx2_world::Goods,
) -> io::Result<()> {
    let (cur_endure, max_endure) = match goods.equip {
        Some(ref equip) => (
            equip.cur_endure().max(0) as u32,
            equip.cur_max_endure().max(0) as u32,
        ),
        None => (0, 0),
    };
    // 附加属性（词条）在装备上：账本里的 effect_buf 是 13 个 u16，客户端只读前 10 个。
    let effect_buffer = match goods.equip {
        Some(ref equip) => equip.effect_buf,
        None => [0u8; hx2_proto::goods::EFFECT_SLOT_MAX * 2],
    };
    let bound_display = match goods.equip {
        Some(ref equip) => equip.is_bound_display(),
        None => false,
    };
    // `OssEquip::smelt_level` 是打包字节：低 2 位凹槽数、高 6 位升级次数，
    // 客户端要的是升级次数（+N），所以取 `update_count()` 而不是原字节。
    let smelt_level = match goods.equip {
        Some(ref equip) => u32::from(equip.update_count()),
        None => 0,
    };
    // 剩余孔位 = `smelt_level` 低 2 位（0..=3），随镶嵌动态变化：每镶一颗宝石
    // 低 2 位 −1、`wGemID` 第 (3 − N) 槽写入效果 ID、词条 +1。
    // 真值始终算出来并传下去，是否写进包里由 `send_item_context` 里的常量决定。
    let socket_count = match goods.equip {
        Some(ref equip) => u32::from(equip.slot_count()),
        None => 0,
    };
    send_item_context(
        config,
        writer,
        uid_low,
        uid_high,
        goods.goods_id.max(0) as u32,
        goods.number.max(0) as u32,
        smelt_level,
        socket_count,
        cur_endure,
        max_endure,
        &effect_buffer,
        bound_display,
    )
}

/// 拖动后把若干格刷给客户端：每格一条记录，表示该格的最终状态。
///
/// 客户端 `CContainer::OnUpdate`（ContainerClient.dll!`0x10001750`）只处理记录里
/// 出现的 slot（不在记录里的格子它不会删），而每条记录要么建对象、要么按
/// `(uid_high & uid_low) == 0xFFFFFFFF` 删对象。所以每格发且只发一条：
/// 有物品就是它的 uid，空着就是删除标记。同一 slot 不能发两条——客户端会把它们
/// 当两次独立更新处理。
///
/// uid 用物品自己的 `Goods::uid`（服务端进程级递增，见 `hx2_world::GoodsUidAllocator`），
/// 不再按格位编码：按格位算的话同一格换内容时 uid 不变，客户端会认为「还是原来那件东西」
/// 只更新 auxiliary，图标就停在上一件物品上。
pub(crate) fn send_slots_after_drag(
    config: &Config,
    peer: &str,
    book: &hx2_world::GoodsBook,
    uid_high: u32,
    container_id: u32,
    slots: &[i32],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let container = book.container(container_id);
    // 物品上下文必须先到：客户端收到记录时立刻去物件表查这件物品。
    for &slot in slots {
        if let Some(goods) = container.and_then(|container| container.get(slot)) {
            send_goods_context(config, writer, goods.uid.max(1) as u32, uid_high, goods)?;
        }
    }
    let mut records: Vec<hx2_proto::equipment::ContainerRecord> = Vec::with_capacity(slots.len());
    for &slot in slots {
        match container.and_then(|container| container.get(slot)) {
            Some(goods) => records.push(hx2_proto::equipment::ContainerRecord {
                uid_low: goods.uid.max(1) as u32,
                uid_high,
                slot: slot as u32,
                lock: 0,
                auxiliary: 0,
                reserved: 0,
            }),
            None => records.push(hx2_proto::equipment::ContainerRecord::removal(slot as u32)),
        }
    }
    send_container_update(peer, container_id, &records, writer)
}

pub(crate) fn send_container_update(
    peer: &str,
    container_id: u32,
    records: &[hx2_proto::equipment::ContainerRecord],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    // 布局：root(5) / action(7) / u16 子消息(4) / u32 容器 id / 24 字节记录 x N。
    // 子消息与容器 id 一起构成 6 字节更新头，由 hx2-proto 统一负责。
    let mut prefix = [0u8; hx2_proto::equipment::CONTAINER_UPDATE_HEADER_LEN];
    prefix[0..2].copy_from_slice(&hx2_proto::equipment::CONTAINER_SUB_UPDATE.to_le_bytes());
    prefix[2..6].copy_from_slice(&container_id.to_le_bytes());
    let body = hx2_proto::equipment::encode_container_update_body(prefix, records);
    let mut packet = Vec::with_capacity(4 + body.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_SC_CONTAINER.to_le_bytes());
    packet.extend_from_slice(&body);
    send_via(writer, &packet)?;
    println!(
        "[{peer}] 场景服 → (5,7,4) 容器 container_id={container_id} 记录数={}",
        records.len()
    );
    Ok(())
}

/** 把物品账本整包写回存档。 */


/// 发 CLEAN_SHOW（0x1067）：本地主角的装备外观快照，80 字节 = 16 行 × 5 字节。
///
/// 行格式 `[template_id:u32][smelt_level:u8]`。依据伪服
/// `hx2server/equipment_appearance.py`（`SHOW_RESOURCE = struct.Struct("<Ib")`、
/// `CLIENT_EQUIPMENT_SLOT_COUNT = 16`）与客户端 `ThingClient.dll` 的 CLEAN_SHOW 解码器；
/// 槽号服务端与客户端一一对应（主武器槽 7 → 客户端槽 7，不是 HX3 的 5）。
///
pub(crate) fn send_clean_show(  // 空装备必须发 16 个零行 —— 这个包是「外观槽整体重置」，不发就保留上一帧外观。
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    thing_uid: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut show = hx2_proto::equipment::CleanShow::empty();
    let mut filled = 0;
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    if let Some(container) = book.container(CONTAINER_EQUIPMENT) {
        for (place, goods) in container.iter() {
            if goods.goods_id <= 0 {
                continue;
            }
            // 外观包第 5 字节是精炼等级（0..=7）：客户端拿它去查装备表的「精炼1~7 颜色」列，
            // 再算 HSL 偏移刷部件调色板。以前写死 0，等于对客户端说「所有装备都是 +0」，
            // 所以模型永远停在基础色。私有上下文那边（EQUIPMENT_OFFSET_SMELT_LEVEL）早就填的
            // update_count()，两处保持一致。
            let upgrade = match goods.equip {
                Some(ref equip) => equip.update_count().min(7) as u8,
                None => 0,
            };
            show.set(place as usize, goods.goods_id as u32, upgrade);
            filled += 1;
        }
    }
    let body = show.encode();
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let Ok(len) = hx2_proto::wire::encode_thing_action(
        thing_uid,
        hx2_proto::equipment::ACTION_CLEAN_SHOW,
        &body,
        &mut packet,
    ) else {
        println!("[{peer}]   CLEAN_SHOW 组包失败，跳过");
        return Ok(());
    };
    packet.truncate(len);
    send_via(writer, &packet)?;
    println!("[{peer}] 场景服 → (5,5) CLEAN_SHOW 0x1067 有装备槽位={filled} 包长={len}");
    Ok(())
}


