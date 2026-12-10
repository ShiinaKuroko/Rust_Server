//! 容器与物品：装备栏/背包、物品上下文、拖拽、耐久落库。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use super::*;
use super::session_state::OpenInteraction;
use hx2_proto::equipment::{
    EQUIPMENT_EFFECT_SLOTS, EQUIPMENT_OFFSET_EFFECTS, EQUIPMENT_OFFSET_UNKNOWN_START,
    EQUIPMENT_UNKNOWN_DWORD_COUNT,
};
use std::sync::atomic::{AtomicU32, Ordering};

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
pub(crate) const EQUIPMENT_SEND_FREE_SOCKETS: bool = true;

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

fn probe_values_cell() -> &'static std::sync::Mutex<Vec<(usize, u32)>> {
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
pub const CONTAINER_EQUIPMENT: u32 = 1;  // 装备栏容器 ID。
pub const CONTAINER_INVENTORY: u32 = 2;  // 背包容器 ID。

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
const GOODS_THING_CLASS_ID: u32 = 4;  // `CreateThing() : dwThingClassID = 2 is Invalid!` 的原因。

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
const EQUIPMENT_CONTEXT_LEN: usize = 0x6C;  // 伪服的 `EQUIPMENT_PRIVATE_CONTEXT_SIZE = 0x34`（52 字节）长度不匹配，所以一直 `Failed!`。
const MEDICAMENT_CONTEXT_LEN: usize = 0x29;  // 药品数据区长度，见 `EQUIPMENT_CONTEXT_LEN` 的注释。
/// 凭证 / 元宝的数据区长度，两者都是 36。
///
/// 证据：`CWarrant` vtable 槽 7 → `0x1001C7D0`、`CValuables` vtable 槽 7 →
/// `0x1001BE80`，两个函数体都是 `if (nLen != 36) return 0;`。
const OTHER_CONTEXT_LEN: usize = 36;
const GOODS_RUNTIME_FLAGS: u32 = 0x7FC;  // 物品私有上下文里的运行期标志位，伪服固定 0x7FC。
/// 让客户端画「附加属性（词条）」的那一位。
///
/// 依据 `WndMgr!sub_100399F0` 伪 C：先取 `tooltip[+28]`（物品实例），
/// 走 `实例 -> vtable[6]` 得 `CThingClass`，再 `CThingClass -> vtable[5]` =
/// `(flags & 0x800) != 0`；为 0 就直接跳过整段附加属性循环。
/// `0x7FC` 只覆盖 bit2~bit10，bit11 从来没有发过 —— 这就是
/// 「面板算进了词条、但装备详情页一条都不显示」的原因。
/// 改位之前先确认别处没把这一位当别的语义用。
const GOODS_AFFIX_VISIBLE_FLAG: u32 = 0x800;

/// 物品数据区长度：查 `hx2-config` 的物品表，按「物品类」列选。
///
/// 四张配置表的「物品类」列就是客户端物品工厂的分派键（1 装备 / 2 药品 /
/// 3 凭证 / 4 元宝），四类 vtable 槽 7 校验的长度各不相同，见
pub(super) fn goods_context_len(config: &Config, goods_id: i32) -> usize {  // `EQUIPMENT_CONTEXT_LEN` / `MEDICAMENT_CONTEXT_LEN` / `OTHER_CONTEXT_LEN`。
    match config.goods.get(goods_id).map(|prop| prop.class) {
        Some(hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT) => EQUIPMENT_CONTEXT_LEN,
        Some(hx2_proto::goods::CLIENT_GOODS_CLASS_MEDICAMENT) => MEDICAMENT_CONTEXT_LEN,
        // 凭证 / 元宝是 36；配置表里查不到的物品客户端模板表里也没有，
        // 根本建不出来，给最短的合法长度只为不 panic。
        Some(_) | None => OTHER_CONTEXT_LEN,
    }
}

/// 取一个角色的全部物品（按容器、格子排序）。
///
/// 直接吐存档契约 `SGoodsGet_GetSet`（97 字节），不再另造一份字段子集：
/// 存档列与协议结构本来就是同一组字段，多一份 Record 只会多一处「改一半」的分叉。
pub(super) fn load_actor_goods(state: &Arc<AppState>, actor_id: i32) -> Vec<SGoodsGet_GetSet> {
    let Ok(database) = state.database.lock() else {
        return Vec::new();
    };
    hx2_db::goods::load_all(&database, actor_id).unwrap_or_default()
}

/// 把一个角色的物品读成账本：存档行 + 配置表模板 → `GoodsBook`。
///
pub(crate) fn load_goods_book(state: &Arc<AppState>, actor_id: i32) -> hx2_world::GoodsBook {  // 下发和将来的增删都走同一个账本，避免「下发读的是原始行、修改算的是另一套」。
    let rows = load_actor_goods(state, actor_id);
    hx2_world::GoodsBook::from_records(actor_id, &rows, &state.config.goods)
}

/// 下发一件物品的私有上下文（整包 16 字节头 + 数据区）。
///
/// 布局：`<HHIIHH>` 头 = (5, 1, uid_low, uid_high, class=4, 0)，
/// 数据区 = template_id / stack / flags=0x7FC / 0 / 当前耐久 / 最大耐久 / 补 0 到 108（装备）或 41（药品）。
///
/// **数据区长度必须精确**：客户端 `CEquipment::OnSetPrivateContext` 只接受 108 字节、
/// `CMedicament::OnSetPrivateContext` 只接受 41 字节，长度不等直接返回 0（表现为 `Failed!`）。
pub(super) fn send_item_context(  // 伪服的 52 字节常量是错的，见 `EQUIPMENT_CONTEXT_LEN` 的注释。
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
        // 0x30 = 剩余孔位。传入的是真值（`OssEquip::slot_count()`），是否下发由常量控制：
        // false 时写 0，客户端段 21 整段不画；改成 true 即恢复「剩余 N 个插槽」。
        let free_sockets = if EQUIPMENT_SEND_FREE_SOCKETS { socket_count } else { 0 };
        packet[sockets..sockets + 4].copy_from_slice(&free_sockets.to_le_bytes());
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
    if container_id == super::shop::SHOP_CONTAINER_ID {
        return Ok(());
    }
    let map_id = current_map_id(state, actor_id);
    let uid_high = goods_uid_high(map_id);
    let book = load_goods_book(state, actor_id);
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

/// 按「盒内物品的 uid 低位」找掉落盒。
///
/// 客户端打开盒子后会自己发一条 `(5,7,5)` 容器请求，**容器号用的就是盒里那件物品的
/// uid 低位** —— 它把盒内物品当成一个容器（2026-11-26 日志实证：两个盒子分别请求
/// `3658499961` / `1565357064`，与盒内物品 uid 完全一致）。
fn find_drop_chest_by_item_uid(
    state: &Arc<AppState>,
    item_uid_low: u32,
) -> Option<(i64, DropChest)> {
    let chests = state.drop_chests.lock().ok()?;
    match_drop_chest(&chests, item_uid_low)
}

/// `find_drop_chest_by_item_uid` 的纯逻辑部分，抽出来是为了能单测。
///
/// 返回 (盒子 id, 盒内容)：拾取时要靠盒子 id 把它从世界里摘掉。
fn match_drop_chest(
    chests: &std::collections::HashMap<i64, DropChest>,
    item_uid_low: u32,
) -> Option<(i64, DropChest)> {
    chests
        .iter()
        .find(|(_, chest)| chest.items.iter().any(|item| item.uid_low == item_uid_low))
        .map(|(box_id, chest)| (*box_id, chest.clone()))
}

/// 把掉落盒的内容当成一个容器下发：第 0 格 = 盒里那件物品，其余格全发删除标记。
///
/// 客户端拿容器号（= 盒内物品 uid）去问内容时，如果回的是「全空容器」，它建出来的
/// 就是个空容器，拾取窗口那边查到了容器但里面没东西，判定「没数据」把自己藏起来
/// —— 这正是窗口一直不弹的原因（2026-11-26）。
fn send_drop_chest_container(
    peer: &str,
    container_id: u32,
    chest: &DropChest,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let capacity = hx2_world::Container::default_capacity(container_id);
    let mut records = Vec::with_capacity(capacity as usize);
    // 一格一条记录，后面的格子全部发删除标记（客户端不清空会残留上一次的对象）。
    for (slot, item) in chest.items.iter().enumerate() {
        records.push(hx2_proto::equipment::ContainerRecord {
            uid_low: item.uid_low,
            uid_high: item.uid_high,
            slot: slot as u32,
            lock: 0,
            auxiliary: 0,
            reserved: 0,
        });
    }
    for slot in chest.items.len() as u32..capacity {
        records.push(hx2_proto::equipment::ContainerRecord::removal(slot));
    }
    let summary: Vec<String> = chest
        .items
        .iter()
        .map(|item| format!("物品{}x{}", item.goods_id, item.number))
        .collect();
    println!(
        "[{peer}] 场景服 → 盒子容器 container_id={container_id} 共 {} 格：{}",
        chest.items.len(),
        summary.join(" ")
    );
    send_container_update(peer, container_id, &records, writer)
}

pub(super) fn current_map_id(state: &Arc<AppState>, actor_id: i32) -> i32 {  // 当前角色所在地图号。物品 uid 的高 32 位要用它（高 16 位地图号、低 16 位物件分类）。
    let Ok(database) = state.database.lock() else {
        return 0;
    };
    actor::load(&database, actor_id)
        .ok()
        .flatten()
        .map(|record| record.lCurMapID as i32)
        .unwrap_or(0)
}

pub(super) fn send_goods_context(  // 下发一件账本物品的私有上下文（把 Goods 的耐久取出来再调 send_item_context）。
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
pub(super) fn send_slots_after_drag(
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

pub(super) fn send_container_update(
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
pub(crate) fn persist_goods_book(
    state: &Arc<AppState>,
    actor_id: i32,
    book: &hx2_world::GoodsBook,
) {
    let records = book.to_records();
    let Ok(mut database) = state.database.lock() else {
        println!("[goods] 数据库锁不可用，actor {actor_id} 的物品本次不落盘");
        return;
    };
    match hx2_db::goods::replace_all(&mut database, actor_id, &records) {
        Ok(count) => println!("[goods] actor {actor_id} 落盘 {count} 件"),
        Err(error) => println!("[goods] actor {actor_id} 落盘失败: {error}"),
    }
}


/// 右键使用背包物品（0x1042）。
///
/// 第一阶段只做「点得动」：把那一格的数量减一（最后一瓶就清空），再把该格重新下发，
/// 用户立刻能看到数字变化，证明右键链路通了。
///
/// 物品效果（回血/回蓝/BUFF）**不在这里做** —— 那是后面统一的「物品效果框架」的事，
/// 靠 `MedicamentReact.res` 的 reacttype/reactstate 数据驱动。
/// 给 2180 件物品各写一条分支是这个项目最不能犯的错。
pub(crate) fn use_goods_item(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    // 角色的世界实体 id。骑乘道具要拿它当 `0x105F` / `0x1060` 动作头的 uid，
    // 所以从调用方传进来，不在函数里再查一遍。
    thing_id: ThingId,
    body: &[u8],
    interaction: Option<OpenInteraction>,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if body.len() < 20 {
        println!(
            "[{peer}]   右键使用物品长度异常：期望 20 实际 {} body={:02X?}",
            body.len(),
            body
        );
        return Ok(());
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    // 穿戴专用魔数：客户端 WndMgr.dll 的补丁在右键背包物品时会额外发一条 0x1042，
    // 把 body 的 +8 字段（正常是常量 16）写成 0xDEAD。
    // 药走原路径已经消耗过一次，这条补充包绝不能再扣数量；
    // 装备走原路径被客户端吃掉了，只有这条补充包会到服务端。
    const WEAR_ONLY_MAGIC: u32 = 0xDEAD;
    let wear_only = body.len() >= 12
        && u32::from_le_bytes([body[8], body[9], body[10], body[11]]) == WEAR_ONLY_MAGIC;
    let actor_id = actor_id as i32;
    // 补丁包的「快速交互」扩展：body 24 字节，末尾带容器号、格位和魔数 0xDEAD。
    // 原版右键链路只对背包物品有效；仓库 / 商店格子右键客户端一个包都不发
    // （2026-12-03 日志实证），所以让同一条包按「当前开着哪个窗口」分流。
    const QUICK_INTERACT_MAGIC: u32 = 0xDEAD;
    // 旧格式（depot 调试副本的 sc_wear 补丁还在用）：body 24 字节，body[16..20]=0xDEAD，
    // 容器号/格位由补丁直接填在 body[8..16]。
    let old_quick = body.len() >= 24
        && u32::from_le_bytes([body[16], body[17], body[18], body[19]]) == QUICK_INTERACT_MAGIC
        && interaction.is_some();
    // 新格式（窗口状态上报补丁 v4）：body 24 字节，body[16] 低 7 位=0xA4 表示
    // 字段有效（0xA5=装备栏窗口 125 可见、0xA4=隐藏）；容器号/格位字段仍是真实值，
    // 但格位一律按 uid 反查——2026-12-04 四快照实验定案装备栏=窗口 125。
    let new_quick = body.len() >= 22
        && body[16] & 0xFE == QUICK_PANEL_REPORT_MARK & 0xFE
        && interaction.is_some();
    if old_quick || new_quick {
        let (quick_container, quick_place) = if old_quick {
            (
                u32::from_le_bytes([body[8], body[9], body[10], body[11]]),
                i32::from_le_bytes([body[12], body[13], body[14], body[15]]),
            )
        } else {
            // 为什么要客户端上报窗口状态：装备栏是纯 UI 窗口，客户端打开/关闭它
            // 一个包都不发（2026-12-03 查了 141 个日志，容器打开 0 条、容器关闭
            // 只有 3 条），服务端没有任何办法推断它开没开。
            let mut book = load_goods_book(state, actor_id);
            let Some(found) = book
                .find(uid_low as i64)
                .map(|(container, place, _)| (container, place))
            else {
                println!("[{peer}]   快速交互 → uid={uid_low:08X} 不在物品账本里，忽略");
                return Ok(());
            };
            found
        };
        let equipment_panel_open = if body.len() >= 22
            && body[16] & 0xFE == QUICK_PANEL_REPORT_MARK & 0xFE
        {
            Some(body[16] & 1 != 0)
        } else {
            None
        };
        return handle_quick_interaction(
            state,
            world_state,
            peer,
            actor_id,
            interaction,
            equipment_panel_open,
            quick_container,
            quick_place,
            uid_low,
            writer,
        );
    }
    let mut book = load_goods_book(state, actor_id);
    // uid 是服务端进程级分配的（见 GoodsUidAllocator），只能按 uid 反查，不能按格位算。
    let found = book.find(uid_low as i64).map(|(container, place, _)| (container, place));
    let Some((container_id, place)) = found else {
        println!("[{peer}]   右键使用物品 → uid={uid_low:08X} 不在物品账本里");
        return Ok(());
    };
    if container_id != CONTAINER_INVENTORY && container_id != CONTAINER_EQUIPMENT {
        println!("[{peer}]   右键使用物品 → 容器{container_id} 既不是背包也不是装备栏，跳过");
        return Ok(());
    }
    let Some(goods) = book
        .container(container_id)
        .and_then(|container| container.get(place))
        .cloned()
    else {
        println!("[{peer}]   右键使用物品 → 容器{container_id} 格位{place} 是空的");
        return Ok(());
    };
    // 骑乘道具，两类语义完全不同：
    //
    //   - 灵笛（14026）：永久凭证。右键 = 召唤 / 收回切换，**不扣数量**。
    //   - 灵珠（14031..14150）：消耗品。右键 = 解封成坐骑，**成功才扣 1 个**；
    //     职业不符 / 等级不够 / 已有坐骑都算失败，灵珠原样留着。
    //
    // 放在装备判定之前，是因为它们「不可叠放」——再往下走会被当成装备拒绝。
    if let Some(kind) = super::ride::classify_ride_item(i64::from(goods.goods_id)) {
        match kind {
            super::ride::RideItemKind::Whistle => {
                let riding_now = world_state.riding.contains_key(&thing_id.0);
                let outcome = if riding_now {
                    super::ride::ride_down(
                        state,
                        world_state,
                        peer,
                        thing_id,
                        actor_id as u32,
                        writer,
                    )
                    .map(|()| "下骑")
                } else {
                    super::ride::ride_up(
                        state,
                        world_state,
                        peer,
                        thing_id,
                        actor_id as u32,
                        writer,
                    )
                    .map(|_| "上骑")
                };
                match outcome {
                    Ok(action) => println!(
                        "[{peer}]   右键{}（{}）→ {action}",
                        kind.name(),
                        goods.goods_id
                    ),
                    Err(error) => println!(
                        "[{peer}]   右键{}（{}）失败: {error}",
                        kind.name(),
                        goods.goods_id
                    ),
                }
                return Ok(());
            }
            super::ride::RideItemKind::Orb => {
                let unsealed = super::ride::unseal_mount(
                    state,
                    peer,
                    actor_id as u32,
                    i64::from(goods.goods_id),
                    writer,
                );
                match unsealed {
                    Ok(true) => {
                        let remaining = goods.number - 1;
                        if remaining > 0 {
                            if let Some(item) = book
                                .container_mut(container_id)
                                .and_then(|container| container.get_mut(place))
                            {
                                item.set_number(remaining);
                            }
                        } else if let Some(container) = book.container_mut(container_id) {
                            container.remove(place);
                        }
                        persist_goods_book(state, actor_id, &book);
                        let book = load_goods_book(state, actor_id);
                        let uid_high = goods_uid_high(current_map_id(state, actor_id));
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            container_id,
                            &[place],
                            writer,
                        )?;
                        println!(
                            "[{peer}]   灵珠 {} 解封成功，扣到 {} 个",
                            goods.goods_id, remaining
                        );
                    }
                    Ok(false) => println!(
                        "[{peer}]   灵珠 {} 没解封成功，道具保留",
                        goods.goods_id
                    ),
                    Err(error) => println!(
                        "[{peer}]   解封灵珠 {} 出错: {error}",
                        goods.goods_id
                    ),
                }
                return Ok(());
            }
        }
    }
    // 右键**已穿戴**的装备 = 卸到背包空格（用户 2026-11-23 定下的两条需求之一）。
    if container_id == CONTAINER_EQUIPMENT {
        return unequip_to_bag(
            state,
            world_state,
            peer,
            actor_id,
            &mut book,
            place,
            &goods,
            writer,
        );
    }
    // 装备：右键 = 穿到对应装备栏格位；那格已有装备就互换（旧件回背包这一格）。
    //
    // 槽位来自配置表「可装备位置1/2/3」（`Equipment.cse` 的列 29/30/31）：
    // 三个位置里第一个 >= 0 的就是它该进的格位（实测 1900 皮褂 = 2、1902 石刀 = 7）。
    // 一件装备写三个位置是给「戒指/项链」这类能戴两个环的留的，先只用第一个。
    // 补充包只负责穿戴/卸下：到这里说明它不是装备（药品或杂物），
    // 原路径已经处理过，直接返回，避免数量被扣第二次。
    if wear_only {
        println!(
            "[{peer}]   右键使用物品（穿戴补充包）→ 物品{} 不是装备，跳过消耗",
            goods.goods_id
        );
        return Ok(());
    }
    if !goods.can_pile() {
        let is_equipment = state
            .config
            .goods
            .get(goods.goods_id)
            .is_some_and(|prop| prop.class == hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT);
        if is_equipment {
            return wear_from_bag(
                state,
                world_state,
                peer,
                actor_id,
                &mut book,
                place,
                &goods,
                false,
                writer,
            );
        }
        println!(
            "[{peer}]   右键使用物品 → 物品{} 不可叠放也不是装备，跳过",
            goods.goods_id
        );
        return Ok(());
    }
    // 消耗品：先按作用表结算（回血 / 回蓝 / 挂状态），处理不了就**不扣数量**。
    //
    // 放在扣数量之前是有意的：状态包与属性包要先发出去，客户端先看到血涨、图标亮，
    // 再收到格子里的数字变少。顺序反了会闪一下旧血量。
    if !super::item_effect::use_consumable(
        state,
        world_state,
        peer,
        actor_id,
        goods.goods_id,
        crate::actor_runtime::now_ms(),
        writer,
    )? {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 的作用还没实现，本次不消耗",
            goods.goods_id
        );
        return Ok(());
    }
    let remaining = goods.number - 1;
    if remaining > 0 {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 数量 {} → {remaining}",
            goods.goods_id, goods.number
        );
    } else {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 数量 {} → 用完清格",
            goods.goods_id, goods.number
        );
    }
    if remaining > 0 {
        if let Some(item) = book
            .container_mut(CONTAINER_INVENTORY)
            .and_then(|container| container.get_mut(place))
        {
            item.set_number(remaining);
        }
    } else if let Some(container) = book.container_mut(CONTAINER_INVENTORY) {
        container.remove(place);
    }
    persist_goods_book(state, actor_id, &book);
    // 落盘后重新载入：账本 uid 是内容指纹（stable_goods_uid），而拖拽拆分出的
    // 新物品用的是自增 uid（1、2、3…）。不重载就会把自增 uid 发给客户端，
    // 之后它拿这个 uid 找不到东西（右键用物品就是按 uid 找）。
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[place],
        writer,
    )?;
    Ok(())
}

/// 按背包格位穿装备（GM `wear` 命令用）。
///
/// 右键穿戴走不到这里：客户端右键**装备**不发 0x1042，服务端收不到事件。
/// 这里把「取账本 → 取该格 → 调 wear_from_bag」三步补上，让 GM 能手动穿。
pub(crate) fn wear_from_bag_by_place(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    bag_place: i32,
    force: bool,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut book = load_goods_book(state, actor_id);
    let Some(goods) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.get(bag_place))
        .cloned()
    else {
        println!("[{peer}]   GM 穿戴 → 背包格位{bag_place} 是空的");
        return Ok(());
    };
    wear_from_bag(
        state,
        world_state,
        peer,
        actor_id,
        &mut book,
        bag_place,
        &goods,
        force,
        writer,
    )
}

/// 右键背包里的装备 → 穿到对应装备栏格位（该格有装备就互换）。
///
/// 复用账本已有的 `drag`：它对「目标格有东西」的实现就是交换，正好等于「替换装备」。
/// 位置来自 `EquipProp.positions`（`Equipment.cse` 的「可装备位置1/2/3」）。
///
/// 刷新三件事：背包那一格、装备栏那一格、**还有 `CLEAN_SHOW`** ——
/// 客户端 `CContainer::OnUpdate` 只重建格子里的物件，不碰人物模型，
/// 少了 CLEAN_SHOW 就会「属性穿上了但外观还是原来的」（2026-11-23 用户实测报过）。
/// 这件装备现在能不能穿：等级不够 / 职业不符都算不能。
///
/// 表里的「使用职业」：0 通用、1~4 四职业、5 是那件 109 级神器（见 EquipProp::job_allowed）。
/// 查不到配置（GM 造的测试物品等）时放行，别把调试路也堵死。
fn wear_block_reason(
    state: &Arc<AppState>,
    actor_id: i32,
    goods: &hx2_world::Goods,
) -> Option<String> {
    let prop = state.config.goods.get(goods.goods_id)?;
    let equip = prop.equip.as_ref()?;
    let database = state.database.lock().ok()?;
    let record = actor::load(&database, actor_id).ok().flatten()?;
    let level = u32::from(record.lExploitLevel).max(1);
    let job = u32::from(record.lCampID).max(1);
    if u32::from(prop.level) > level {
        return Some(format!("需要等级 {}（当前 {}）", prop.level, level));
    }
    if !equip.job_allowed(job) {
        return Some(format!("需要职业 {}（当前 {}）", equip.required_job, job));
    }
    None
}

fn wear_from_bag(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    force: bool,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(prop) = state.config.goods.get(goods.goods_id) else {
        println!("[{peer}]   右键穿戴 → 物品{} 在配置表里查不到", goods.goods_id);
        return Ok(());
    };
    let Some(equip) = prop.equip.as_ref() else {
        println!("[{peer}]   右键穿戴 → 物品{} 没有装备属性", goods.goods_id);
        return Ok(());
    };
    // 职业 / 等级限制（用户 2026-11-26 要求）：不满足就把背包那一格原样刷回去，
    // 客户端收到同一个物品记录就不会把它挪走。`force` 只给 GM 用。
    if !force {
        if let Some(reason) = wear_block_reason(state, actor_id, goods) {
            println!("[{peer}]   右键穿戴被拒 → 物品{} {reason}", goods.goods_id);
            let book = load_goods_book(state, actor_id);
            let uid_high = goods_uid_high(current_map_id(state, actor_id));
            return send_slots_after_drag(
                &state.config,
                peer,
                &book,
                uid_high,
                CONTAINER_INVENTORY,
                &[bag_place],
                writer,
            );
        }
    }
    // 「可装备位置1/2/3」三列里有效的那几个就是可选槽位。
    // 单槽位装备（头盔只认 0）只有一个有效值；戒指认 6 和 9、武魂认 5 和 10，是两个。
    let slots: Vec<i32> = equip
        .positions
        .iter()
        .copied()
        .filter(|position| *position >= 0)
        .map(i32::from)
        .collect();
    let Some(&first_slot) = slots.first() else {
        println!("[{peer}]   右键穿戴 → 物品{} 没有可装备位置", goods.goods_id);
        return Ok(());
    };
    // 双槽位规则（用户 2026-11-23 提的需求）：
    //   第一次点 → 穿第一个空槽；第一个满了再点 → 穿第二个空槽；
    //   两个都满了才落在第一个槽上，靠 drag 的交换语义完成替换。
    let target = slots
        .iter()
        .copied()
        .find(|slot| {
            book.container(CONTAINER_EQUIPMENT)
                .and_then(|container| container.get(*slot))
                .is_none()
        })
        .unwrap_or(first_slot);
    match book.drag(
        CONTAINER_INVENTORY,
        bag_place,
        CONTAINER_EQUIPMENT,
        target,
        goods.number,
    ) {
        Ok(kind) => println!(
            "[{peer}]   右键穿戴 → 物品{} 背包{bag_place} → 装备栏{target}（{kind:?}）",
            goods.goods_id
        ),
        Err(error) => {
            println!(
                "[{peer}]   右键穿戴失败 → 物品{} 背包{bag_place} → 装备栏{target}: {error:?}",
                goods.goods_id
            );
            return Ok(());
        }
    }
    persist_goods_book(state, actor_id, book);
    // 落盘后重载：账本里的自增 uid 不能直接发给客户端（见 `use_goods_item` 的同款注释）。
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_EQUIPMENT,
        &[target],
        writer,
    )?;
    send_clean_show(state, peer, actor_id, i64::from(actor_id), writer)?;
    // 装备变了面板必须重算：只发外观的话属性面板还是旧数字。
    replay_hero_context(state, world_state, peer, actor_id, writer)?;
    Ok(())
}

/// 右键装备栏里的装备 → 卸到背包第一个空格。
///
/// 需求（2026-11-23 用户拍板）：右键已经穿戴的装备 = 卸下到背包。
/// 客户端侧补丁让右键装备也发 0x1042，服务端这里按「物品在容器 1」分流到卸下。

fn handle_quick_interaction(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    interaction: Option<OpenInteraction>,
    equipment_panel_open: Option<bool>,
    container_id: u32,
    place: i32,
    uid_low: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if place < 0 {
        return Ok(());
    }
    let mut book = load_goods_book(state, actor_id);
    // 装备栏里的东西：右键永远是「脱下回背包」，跟开的是仓库还是商店无关。
    // 2026-12-03 实测踩坑：不加这条时，仓库开着右键装备栏会被当成「存入」丢掉，
    // 用户看到的现象是「点一下装备就没了」。
    if container_id == CONTAINER_EQUIPMENT {
        let Some(goods) = book
            .container(CONTAINER_EQUIPMENT)
            .and_then(|container| container.get(place))
            .cloned()
        else {
            return Ok(());
        };
        return unequip_to_bag(state, world_state, peer, actor_id, &mut book, place, &goods, writer);
    }
    // 背包装备的右键语义看「装备栏窗口开没开」（用户 2026-12-03 定下的规则）：
    //   装备栏开着   = 用户在整理人物面板 → 穿上 / 替换
    //   装备栏没开   = 用户在仓库/商店干活 → 交给下面的窗口分流（存进仓库 / 卖给商人）
    // 旧客户端不上报窗口状态（None）时保持老行为「永远穿」，免得旧补丁突然开始存装备。
    if container_id == CONTAINER_INVENTORY {
        if let Some(goods) = book
            .container(CONTAINER_INVENTORY)
            .and_then(|container| container.get(place))
            .cloned()
        {
            let is_equipment = state
                .config
                .goods
                .get(goods.goods_id)
                .is_some_and(|prop| prop.class == hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT);
            let should_wear = equipment_panel_open.unwrap_or(true);
            if is_equipment && should_wear {
                return wear_from_bag(
                    state,
                    world_state,
                    peer,
                    actor_id,
                    &mut book,
                    place,
                    &goods,
                    false,
                    writer,
                );
            }
            if is_equipment {
                println!(
                    "[{peer}]   快速交互 → 背包装备{} 但装备栏没开，按当前窗口分流",
                    goods.goods_id
                );
            }
        }
    }
    // 其余才按「当前开着哪个窗口」分流：药品 / 材料才是可存可卖的东西。
    let depot_first = super::interact::DEPOT_CONTAINER_ID_BASE;
    let depot_last = depot_first + super::interact::DEPOT_MAX_LEVEL;
    match interaction {
        Some(OpenInteraction::Depot) if container_id == CONTAINER_INVENTORY => {
            let Some(goods) = book
                .container(CONTAINER_INVENTORY)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(());
            };
            deposit_goods_to_depot(state, peer, actor_id, &mut book, place, &goods, writer)
        }
        Some(OpenInteraction::Depot) if (depot_first..depot_last).contains(&container_id) => {
            let Some(goods) = book
                .container(container_id)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(());
            };
            take_goods_from_depot(state, peer, actor_id, &mut book, container_id, place, &goods, writer)
        }
        Some(OpenInteraction::Shop) if container_id == CONTAINER_INVENTORY => {
            let Some(goods) = book
                .container(CONTAINER_INVENTORY)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(());
            };
            sell_goods_to_shop(state, peer, actor_id, &mut book, place, &goods, writer)
        }
        Some(OpenInteraction::Shop) if container_id == super::shop::SHOP_CONTAINER_ID => {
            buy_goods_from_shop(state, peer, actor_id, &mut book, place, uid_low, writer)
        }
        Some(_) => {
            println!(
                "[{peer}]   快速交互 → 容器{container_id} 不符合当前窗口语义，忽略（uid={uid_low:08X} 格位{place}）"
            );
            Ok(())
        }
        None => Ok(()),
    }
}

fn deposit_goods_to_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let depot_first = super::interact::DEPOT_CONTAINER_ID_BASE;
    let depot_last = depot_first + super::interact::DEPOT_MAX_LEVEL;
    let target = (depot_first..depot_last).find_map(|container_id| {
        book.container(container_id)
            .and_then(|container| container.find_empty())
            .map(|place| (container_id, place))
    });
    let Some((depot_container, depot_place)) = target else {
        println!(
            "[{peer}]   右键存入 → 仓库 {depot_first}..{depot_last} 全满，物品{} 留在背包",
            goods.goods_id
        );
        super::interact::send_sys_notice(peer, "仓库已满，存不下了", writer)?;
        return Ok(());
    };
    if let Err(error) = book.drag(
        CONTAINER_INVENTORY,
        bag_place,
        depot_container,
        depot_place,
        goods.number,
    ) {
        println!(
            "[{peer}]   右键存入失败 → 物品{} 背包{bag_place} → 仓库{depot_container}:{depot_place}: {error:?}",
            goods.goods_id
        );
        return Ok(());
    }
    persist_goods_book(state, actor_id, book);
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        depot_container,
        &[depot_place],
        writer,
    )?;
    println!(
        "[{peer}]   右键存入 → 物品{} 背包{bag_place} → 仓库{depot_container}:{depot_place}",
        goods.goods_id
    );
    Ok(())
}

fn take_goods_from_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    depot_container: u32,
    depot_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(bag_place) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.find_empty())
    else {
        println!(
            "[{peer}]   右键取出 → 背包已满，物品{} 留在仓库",
            goods.goods_id
        );
        super::interact::send_sys_notice(peer, "背包已满，取不出来了", writer)?;
        return Ok(());
    };
    if let Err(error) = book.drag(
        depot_container,
        depot_place,
        CONTAINER_INVENTORY,
        bag_place,
        goods.number,
    ) {
        println!(
            "[{peer}]   右键取出失败 → 物品{} 仓库{depot_container}:{depot_place} → 背包{bag_place}: {error:?}",
            goods.goods_id
        );
        return Ok(());
    }
    persist_goods_book(state, actor_id, book);
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        depot_container,
        &[depot_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    println!(
        "[{peer}]   右键取出 → 物品{} 仓库{depot_container}:{depot_place} → 背包{bag_place}",
        goods.goods_id
    );
    Ok(())
}

fn sell_goods_to_shop(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(prop) = state.config.goods.get(goods.goods_id) else {
        println!("[{peer}]   右键出售 → 物品{} 不在配置表里", goods.goods_id);
        return Ok(());
    };
    let unit = i64::from(prop.sell_price);
    if unit <= 0 {
        println!(
            "[{peer}]   右键出售 → 物品{} 没有回收价，商人不收",
            goods.goods_id
        );
        super::interact::send_sys_notice(peer, "这件东西商人不收", writer)?;
        return Ok(());
    }
    let total = unit * i64::from(goods.number.max(1));
    if book.take(CONTAINER_INVENTORY, bag_place).is_none() {
        println!("[{peer}]   右键出售 → 背包{bag_place} 是空的");
        return Ok(());
    }
    persist_goods_book(state, actor_id, book);
    let held_after = add_held_money(state, actor_id, total);
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    println!(
        "[{peer}]   右键出售 → 物品{} ×{} 卖了 {total} 文，身上现有 {held_after} 文",
        goods.goods_id, goods.number
    );
    super::interact::send_sys_notice(
        peer,
        &format!("卖出 {} 件，得到 {} 文", goods.number, total),
        writer,
    )?;
    Ok(())
}

fn buy_goods_from_shop(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    place: i32,
    uid_low: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    // 商品不进物品账本，只能从 uid 反解模板：低 10 位格号、中间 14 位模板 ID
    // （编码见 shop.rs 的 shop_goods_uid）。
    let goods_id = ((uid_low >> 10) & 0x3FFF) as i32;
    if (place as u32 & 0x3FF) != (uid_low & 0x3FF) {
        println!(
            "[{peer}]   右键购买 → 格位 {place} 与 uid={uid_low:08X} 对不上，忽略"
        );
        return Ok(());
    }
    let Some(prop) = state.config.goods.get(goods_id) else {
        println!("[{peer}]   右键购买 → 商品模板 {goods_id} 不在配置表里");
        return Ok(());
    };
    let unit = i64::from(prop.buy_price);
    if unit <= 0 {
        println!("[{peer}]   右键购买 → 商品 {goods_id} 没有买价");
        return Ok(());
    }
    let held_before = {
        let Ok(database) = state.database.lock() else {
            return Ok(());
        };
        match hx2_db::actor::load(&database, actor_id) {
            Ok(Some(record)) => hx2_actor::ActorData::from_record(record).held_money(),
            _ => 0,
        }
    };
    if held_before < unit {
        println!(
            "[{peer}]   右键购买 → 商品 {goods_id} 要 {unit} 文，身上只有 {held_before} 文"
        );
        super::interact::send_sys_notice(peer, "钱不够", writer)?;
        return Ok(());
    }
    let placed = match book.add(CONTAINER_INVENTORY, goods_id, 1, &state.config.goods) {
        Ok(placed) => placed,
        Err(error) => {
            println!("[{peer}]   右键购买 → 商品 {goods_id} 放不进背包: {error:?}");
            super::interact::send_sys_notice(peer, "背包放不下了", writer)?;
            return Ok(());
        }
    };
    if placed.is_empty() {
        super::interact::send_sys_notice(peer, "背包放不下了", writer)?;
        return Ok(());
    }
    persist_goods_book(state, actor_id, book);
    let held_after = add_held_money(state, actor_id, -unit);
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    let slots: Vec<i32> = placed.iter().map(|(slot, _uid)| *slot).collect();
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &slots,
        writer,
    )?;
    println!(
        "[{peer}]   右键购买 → 商品 {goods_id} 花 {unit} 文，身上剩 {held_after} 文，落袋格位 {slots:?}"
    );
    Ok(())
}

/// 改身上的钱并落盘，返回改完的数额。没钱/没角色时返回原值。
fn add_held_money(state: &Arc<AppState>, actor_id: i32, delta: i64) -> i64 {
    let Ok(database) = state.database.lock() else {
        return 0;
    };
    let Ok(Some(record)) = hx2_db::actor::load(&database, actor_id) else {
        return 0;
    };
    let mut data = hx2_actor::ActorData::from_record(record);
    data.add_held_money(delta, &state.levels);
    let held_after = data.held_money();
    if let Err(error) = hx2_db::actor::save(&database, data.record()) {
        println!("[goods] actor {actor_id} 改钱失败: {error}");
    }
    held_after
}


fn unequip_to_bag(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    equip_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(empty) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.find_empty())
    else {
        println!("[{peer}]   右键卸下 → 背包已满，物品{} 留在装备栏", goods.goods_id);
        return Ok(());
    };
    match book.drag(
        CONTAINER_EQUIPMENT,
        equip_place,
        CONTAINER_INVENTORY,
        empty,
        goods.number,
    ) {
        Ok(kind) => println!(
            "[{peer}]   右键卸下 → 物品{} 装备栏{equip_place} → 背包{empty}（{kind:?}）",
            goods.goods_id
        ),
        Err(error) => {
            println!(
                "[{peer}]   右键卸下失败 → 物品{} 装备栏{equip_place} → 背包{empty}: {error:?}",
                goods.goods_id
            );
            return Ok(());
        }
    }
    persist_goods_book(state, actor_id, book);
    let book = load_goods_book(state, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_EQUIPMENT,
        &[equip_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[empty],
        writer,
    )?;
    send_clean_show(state, peer, actor_id, i64::from(actor_id), writer)?;
    // 同 wear_from_bag：脱下装备也要重算面板，否则数值停在旧值。
    replay_hero_context(state, world_state, peer, actor_id, writer)?;
    Ok(())
}

/// 丢弃物品最多多少格（参考源码 `CAction_Actor_ThrowGoods_CSC::OnAction` 的
/// `AccountSpace(ptTile, pActor->GetLoc()) > 16` → 「距离太远, 无法丢弃物品!」）。
///
/// 原厂给的是 16 格，但 16 格等于半个屏幕，玩家点到屏幕另一头也能扔东西。
/// 2026-11-27 用户要求：**最多 3 格，而且超距时不拒绝** —— 自动把落点收到 3 格内
/// 最近的一个空格上，别让玩家点了半天没反应（m18190 第 3 条）。
const DROP_MAX_DISTANCE: i16 = 3;

/// 在 `desired` 附近找一个没被实体占用的地面格。
///
/// 玩家丢东西的落点由客户端给，可能正好压在怪物 / 掉落箱 / 别的玩家身上；
/// 直接落上去会和已有实体重合，客户端把两个东西画在一起。从 `desired` 开始按
/// 半径逐圈外扩（同圈内先 x 后 y），但**不超出玩家周围 `DROP_MAX_DISTANCE` 格** ——
/// 找空位是为了不重叠，不是为了让东西飞得更远。全占满就退回 `desired`，
/// 宁可重叠也别让物品凭空消失。
fn find_free_ground_tile(
    world_state: &WorldState,
    player_x: i16,
    player_y: i16,
    desired_x: i16,
    desired_y: i16,
) -> (i16, i16) {
    let occupied: Vec<(i16, i16)> = world_state
        .world
        .all_things()
        .map(|thing| (thing.tile.x, thing.tile.y))
        .collect();
    for radius in 0..=DROP_MAX_DISTANCE {
        for offset_x in -radius..=radius {
            for offset_y in -radius..=radius {
                if offset_x.abs().max(offset_y.abs()) != radius {
                    continue;
                }
                let candidate = (
                    desired_x.saturating_add(offset_x),
                    desired_y.saturating_add(offset_y),
                );
                if (candidate.0 - player_x).abs().max((candidate.1 - player_y).abs())
                    > DROP_MAX_DISTANCE
                {
                    continue;
                }
                if !occupied.contains(&candidate) {
                    return candidate;
                }
            }
        }
    }
    (desired_x, desired_y)
}

/// 掉落盒里物品补发私有上下文时给的耐久。
///
/// 客户端 4x6 拾取列表里的物品也是走 CEquipment / CMedicament 那套私有上下文建的，
/// 耐久给 0 会显示成已损坏；给满分和 GM 发放物品时的取值一致。
const DROP_CHEST_ITEM_ENDURE: u32 = 1000;

/// 掉落盒的星星光效资源 ID（`SBoxResID.dwResIDStar`）。
///
/// 62 = 客户端 `bmp.fsp` 里的「箱子闪光01」，用户 2026-11-24 逐个渲染确认过。
/// 之前这里填 0 等于不闪，地上那堆东西完全没有「可以捡」的提示。
const BOX_RES_ID_STAR: i32 = 62;

/// 在世界里生成一只掉落盒，并记下「里面装的是什么」。
///
/// 丢弃物品（`drop_goods_to_ground`）和 GM 指令 `drop` 共用这一段：建 class 6 的
/// CBox、进世界、广播、进 `drop_chests` 账。成功返回盒子 id，进世界失败返回 None。
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    owner_actor_id: i32,
    items: Vec<DropItem>,
    tile_x: i16,
    tile_y: i16,
    writer: &Sender<Vec<u8>>,
) -> Option<i64> {
    let map_id = current_map_id(state, owner_actor_id);
    let goods_class = items
        .first()
        .and_then(|item| state.config.goods.get(item.goods_id))
        .map(|goods| goods.class)
        .unwrap_or(0);
    let chest_id = allocate_drop_chest_id();
    // 每一格都要有自己稳定的 uid：
    // - `uid_low == 0` 表示调用方没有现成的物品 uid（GM 凭空生成），用盒子序号 + 格号
    //   派生一个；客户端要靠它建物品对象，必须唯一且不随重发变。
    // - `uid_high == 0` 会让客户端的 FindThing / CreateItem 直接失败（uid 高半为 0
    //   在它眼里不是合法物品），表现为「盒子能开、列表全空」，所以补成 (map<<16)|4。
    let mut resolved: Vec<DropItem> = Vec::with_capacity(items.len());
    for mut item in items {
        if item.uid_low == 0 {
            // 一格一个全局唯一号：绝不能用 chest_id + index 派生（会与相邻盒子撞号，
            // 客户端按 uid 建容器对象，撞号就串内容 —— 见 allocate_ground_item_uid 注释）。
            item.uid_low = allocate_ground_item_uid();
        }
        if item.uid_high == 0 {
            item.uid_high = goods_uid_high(map_id);
        }
        resolved.push(item);
    }
    if resolved.is_empty() {
        println!("[{peer}]   掉落箱没有内容，不生成");
        return None;
    }
    let res_id_box = drop_box_res_id(goods_class);
    // 72 字节数据区里 +0x24 的 8 字节是 `SBoxResID { dwResIDBox, dwResIDStar }`
    // （图 ID + 星星 ID），不是物品 uid —— 证据见 `hx2-world/src/thing.rs` 的
    // `BOX_RES_ID_BOX_OFFSET` 勘误与 `ground.rs` 顶部注释。
    let thing = hx2_world::Thing::ground_box(
        ThingId(chest_id),
        map_id,
        hx2_proto::types::POINTS::new(tile_x, tile_y),
        res_id_box,
        BOX_RES_ID_STAR,
        // 这里**故意不填**「盒内物品列表」（`None` = 件数 0）。
        // 2026-11-24 实测：件数填 1 之后客户端收到的盒子再也点不动（右键根本不发
        // 0x103B，服务端日志里一条都没有）。盒内内容改走网络通道（`open_drop_chest`
        // 的 subtype 2 + 物品私有上下文）。
        None,
        false,
    );
    match world_state.world.enter(thing) {
        Ok(outcome) => {
            // 自己也要收一份（me 是发给自己的公共现场包）；announce 只发给周围。
            let _ = send_via(writer, &outcome.me);
            for broadcast in &outcome.announce {
                let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                state.registry.send_many(&recipients, &broadcast.packet);
            }
        }
        Err(error) => {
            println!("[{peer}]   掉落箱进世界失败 {error:?}");
            return None;
        }
    }
    if let Ok(mut chests) = state.drop_chests.lock() {
        chests.insert(
            chest_id,
            DropChest {
                owner_actor_id,
                map_id,
                items: resolved,
                dropped_at: std::time::Instant::now(),
            },
        );
    }
    Some(chest_id)
}

/// 右键把物品丢到地上（上行 0x1044）。
///
/// body 16 字节 = `[8 字节物品 uid][u16 x][u16 y][u32 容器号]`，比参考源码的
/// `CS_THROWGOODS_CONTEXT`（20 字节）少了 `nPos`，所以格位只能拿 uid 在账本里反查。
///
/// 落地物是 **CBox 地面盒**（version.1 的 class 6，见 `hx2-world/src/thing.rs`），
/// 不是物品实体；盒子里装的就是这件物品自己的 uid —— 客户端建盒子时按它去
/// 自己的物品表找对象（`sub_1000BC50` 的 `[CThingFactory + 44](19, &uid, 8)`），
/// 找不到就让工厂返回 0、盒子建不出来。
///
/// 顺序上**先让盒子上线、再清背包格**：客户端要先有物品对象才能建盒子，
/// 先清格会让对象在盒子到达之前就被释放。
pub(crate) fn drop_goods_to_ground(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if body.len() < 16 {
        println!(
            "[{peer}]   丢弃物品长度异常：期望 16 实际 {} body={:02X?}",
            body.len(),
            body
        );
        return Ok(());
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let tile_x = u16::from_le_bytes([body[8], body[9]]) as i16;
    let tile_y = u16::from_le_bytes([body[10], body[11]]) as i16;
    let requested_container = u32::from_le_bytes([body[12], body[13], body[14], body[15]]);

    let mut book = load_goods_book(state, actor_id);
    let Some((container, place, goods)) = book.find(uid_low as i64) else {
        println!(
            "[{peer}]   丢弃物品：uid=0x{uid_low:08X} 不在账本里，忽略"
        );
        return Ok(());
    };
    if container != CONTAINER_INVENTORY && container != CONTAINER_EQUIPMENT {
        println!(
            "[{peer}]   丢弃物品：容器 {container} 不支持丢弃（只有装备栏/背包可丢）"
        );
        return Ok(());
    }
    if requested_container != 0 && requested_container != container {
        println!(
            "[{peer}]   丢弃物品：上行容器号 {requested_container} 与账本 {container} 不符，按账本处理"
        );
    }

    // 距离校验：从世界里的玩家实体取当前坐标，不读库（库里是上次存盘的位置）。
    let Some((player_x, player_y)) = world_state
        .world
        .all_things()
        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
        .map(|thing| (thing.tile.x, thing.tile.y))
    else {
        println!("[{peer}]   丢弃物品：角色不在世界里，忽略");
        return Ok(());
    };
    // 落点收敛：客户端可能把物品丢到屏幕另一头。按用户 2026-11-27 的要求，
    // 超过 3 格不拒绝，而是沿「玩家 → 目标」方向把落点拉回到 3 格处，
    // 再在那附近找一个没被占的格子，保证物品真的落地（否则玩家以为丢出去了）。
    let mut drop_x = tile_x;
    let mut drop_y = tile_y;
    let span = (tile_x - player_x).abs().max((tile_y - player_y).abs());
    if span > DROP_MAX_DISTANCE {
        let delta_x = i32::from(tile_x) - i32::from(player_x);
        let delta_y = i32::from(tile_y) - i32::from(player_y);
        let ratio = f32::from(DROP_MAX_DISTANCE) / f32::from(span);
        drop_x = (i32::from(player_x) + (delta_x as f32 * ratio).round() as i32) as i16;
        drop_y = (i32::from(player_y) + (delta_y as f32 * ratio).round() as i32) as i16;
        println!(
            "[{peer}]   丢弃物品：{span} 格超过 {DROP_MAX_DISTANCE} 格上限，落点收回到 ({drop_x},{drop_y})"
        );
    }
    let (drop_x, drop_y) = find_free_ground_tile(world_state, player_x, player_y, drop_x, drop_y);

    let map_id = current_map_id(state, actor_id);
    let goods_id = goods.goods_id;
    let number = goods.number;
    let uid_high = goods_uid_high(map_id);
    // 绑定物品（客户端「已绑定」字样 = lFlag bit1）丢弃不掉地上，直接销毁。
    // 用户 2026-11-26 要求：客户端弹「该物品不能丢弃, 要销毁吗?」，点「是」就凭空消失。
    // 客户端判据在 `WndMgr!sub_1005A210`（bit3=1 且 bit1=0 且 bit0=0），这里只认 bit1。
    if goods        .equip        .as_ref()        .is_some_and(|equip| equip.is_bound_display())    {
        book.take(container, place);
        persist_goods_book(state, actor_id, &book);
        let book = load_goods_book(state, actor_id);
        send_slots_after_drag(&state.config, peer, &book, uid_high, container, &[place], writer)?;
        println!("[{peer}]   丢弃绑定物品 → 物品{goods_id}x{number} 直接销毁（不掉地上）");
        return Ok(());
    }


    // 落地物 = class 6 的 CBox，建盒 + 进世界 + 记账都交给 spawn_drop_chest
    // （GM 指令 `drop` 也走同一条路，见 gm_handler）。
    let Some(chest_id) = spawn_drop_chest(
        state,
        world_state,
        peer,
        actor_id,
        vec![DropItem {
            goods_id,
            number,
            uid_low,
            uid_high,
            equip: goods.equip.clone(),
        }],
        drop_x,
        drop_y,
        writer,
    ) else {
        println!("[{peer}]   丢弃物品：掉落箱进世界失败，物品留在背包");
        return Ok(());
    };
    // 箱子已经上线，现在才清背包格 —— 反过来会让箱子指向一件已经不存在的物品。
    book.take(container, place);
    persist_goods_book(state, actor_id, &book);
    let book = load_goods_book(state, actor_id);
    send_slots_after_drag(&state.config, peer, &book, uid_high, container, &[place], writer)?;
    println!(
        "[{peer}]   丢弃物品 → 物品{goods_id}x{number} 从容器{container}格{place} 落到掉落箱 #{chest_id:08X}（({drop_x},{drop_y})）"
    );
    Ok(())
}
/// 处理客户端上行的 (5,7) 容器请求。
///
/// 上行布局：root(5) / action(7) / u16 子消息号 / payload。子消息号见
/// `hx2_proto::equipment`（version.1 实测：0 移动、2 移除、5 打开、6 关闭）。
pub(super) fn handle_container_request(  // 1 和 7 的语义还没有证据，只记日志不动作。
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    use hx2_proto::equipment::{
        decode_container_id, ContainerMoveRequest, ContainerRemoveRequest, CONTAINER_SUB_CLOSE,
        CONTAINER_SUB_MOVE, CONTAINER_SUB_OPEN, CONTAINER_SUB_REMOVE, CONTAINER_SUB_TAKE_ALL,
    };
    if body.len() < 2 {
        println!("[{peer}]   容器请求短于 2 字节，丢弃");
        return Ok(());
    }
    let sub = u16::from_le_bytes([body[0], body[1]]);
    let payload = &body[2..];
    match sub {
        CONTAINER_SUB_OPEN => {
            let Some(container_id) = decode_container_id(payload) else {
                println!("[{peer}]   容器打开请求 payload {} 字节，不是 4，丢弃", payload.len());
                return Ok(());
            };
            if container_id == 0 {
                // 客户端在容器 id 还没同步上时会先发 0，两个主容器都铺一遍。
                send_container_contents(state, peer, actor_id, CONTAINER_EQUIPMENT, writer)?;
                return send_container_contents(state, peer, actor_id, CONTAINER_INVENTORY, writer);
            }
            // 盒子容器：客户端拿盒内物品的 uid 当容器号来问内容，命中掉落盒就回
            // 「第 0 格 = 这件物品」，否则它会拿到一个空容器、拾取窗口判定无数据。
            if let Some((_box_id, chest)) = find_drop_chest_by_item_uid(state, container_id) {
                return send_drop_chest_container(peer, container_id, &chest, writer);
            }
            send_container_contents(state, peer, actor_id, container_id, writer)
        }
        CONTAINER_SUB_CLOSE => {
            println!(
                "[{peer}]   容器关闭 {}",
                decode_container_id(payload).unwrap_or(0)
            );
            Ok(())
        }
        CONTAINER_SUB_MOVE => {
            let Some(request) = ContainerMoveRequest::decode(payload) else {
                println!(
                    "[{peer}]   容器移动请求 payload {} 字节，不足 28，丢弃",
                    payload.len()
                );
                return Ok(());
            };
            println!(
                "[{peer}]   容器移动 uid={:#x} {}:{} -> {}:{} 数量={}",
                request.uid(),
                request.source_container_id,
                request.source_location,
                request.target_container_id,
                request.target_location,
                request.number
            );
            if request.number <= 0 {
                println!("[{peer}]   移动数量 {} 非正，拒绝", request.number);
                return Ok(());
            }
            // 「单个拾取」在客户端就是一个普通拖拽：把格子从盒子容器拖到背包。
            // 盒子容器不在物品账本里（它是掉落盒虚拟出来的），所以必须在查账本之前
            // 拦下来，否则只会撞上「源格是空的」然后无限重发。
            // （2026-11-26 日志：`容器移动 uid=0x800045d4d75bb 1565357499:0 -> 2:15 数量=1`）
            if let Some((box_id, _chest)) =
                find_drop_chest_by_item_uid(state, request.source_container_id)
            {
                println!(
                    "[{peer}]   从掉落盒容器 {} 拾取（盒子 #{box_id:016X}）",
                    request.source_container_id
                );
                // 先把客户端手里那个盒子容器清空：盒子捡走后它不该再显示任何东西。
                let capacity =
                    hx2_world::Container::default_capacity(request.source_container_id);
                let cleared: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
                    .map(hx2_proto::equipment::ContainerRecord::removal)
                    .collect();
                send_container_update(peer, request.source_container_id, &cleared, writer)?;
                return pick_up_drop_chest(state, world_state, peer, actor_id, box_id, writer);
            }
            let mut book = load_goods_book(state, actor_id);
            // 定位只按「客户端说的源格位」：服务端账本一个格只有一件东西，格位就够。
            // uid 不能拿来做判据 —— 它是物品身份指纹（见 `stable_goods_uid`），
            // 物品每换一次格就会变，客户端手里常常还是上一轮的旧值。比 uid 会让
            // 一半拖动被误判成「物品不存在」而整包重发（36 条记录 + 全部物品上下文），
            // 玩家看到的就是「拖一下卡一下」。
            let source_exists = book
                .container(request.source_container_id)
                .and_then(|container| container.get(request.source_location))
                .is_some();
            if !source_exists {
                println!(
                    "[{peer}]   移动请求 源格 {}:{} 是空的，重发源容器",
                    request.source_container_id, request.source_location
                );
                return send_container_contents(
                    state,
                    peer,
                    actor_id,
                    request.source_container_id,
                    writer,
                );
            }
            let source_container = request.source_container_id;
            let target_container = request.target_container_id;
            let source_slot = request.source_location;
            let target_slot = request.target_location;
            // 拖进装备栏 = 右键穿戴的另一种走法，限制必须一致（用户 2026-11-26 要求）。
            // 拒绝时把被拖的源格原样刷回去，客户端收到的记录没变就不会把物品挪走。
            if target_container == CONTAINER_EQUIPMENT {
                let claimed = book
                    .container(source_container)
                    .and_then(|container| container.get(source_slot))
                    .cloned();
                if let Some(claimed) = claimed {
                    if let Some(reason) = wear_block_reason(state, actor_id, &claimed) {
                        println!(
                            "[{peer}]   拖拽穿戴被拒 → 物品{} {reason}",
                            claimed.goods_id
                        );
                        return send_container_contents(
                            state,
                            peer,
                            actor_id,
                            source_container,
                            writer,
                        );
                    }
                }
            }
            // 一条移动请求覆盖四种语义：目标空 → 移动/拆分；目标同类可叠 → 叠加；
            // 其它 → 对调。判定只在服务端做一次（客户端发什么都不能替它决定）。
            match book.drag(
                source_container,
                source_slot,
                target_container,
                target_slot,
                request.number,
            ) {
                Ok(kind) => {
                    println!(
                        "[{peer}]   拖动 {kind:?} {source_container}:{source_slot} -> {target_container}:{target_slot}"
                    );
                    persist_goods_book(state, actor_id, &book);
                    // 落盘后重新载入：账本 uid 是内容指纹（stable_goods_uid），而拖拽拆分出的
                    // 新物品用的是自增 uid（1、2、3…）。不重载就会把自增 uid 发给客户端，
                    // 之后它拿这个 uid 找不到东西（右键用物品就是按 uid 找）。
                    let book = load_goods_book(state, actor_id);
                    let uid_high = goods_uid_high(current_map_id(state, actor_id));
                    // 每格一条记录，理由见 send_slots_after_drag 的注释。
                    // 同容器合成一个包（伪服 inventory.py:316 也是这么做的），
                    // 跨容器只能分两个包 —— 记录里没有容器号，不能混发。
                    if source_container == target_container {
                        let mut slots = vec![source_slot, target_slot];
                        slots.dedup();
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            source_container,
                            &slots,
                            writer,
                        )?;
                    } else {
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            source_container,
                            &[source_slot],
                            writer,
                        )?;
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            target_container,
                            &[target_slot],
                            writer,
                        )?;
                    }
                    // 装备栏变动要重发外观快照：CLEAN_SHOW 是「整体重置」语义，不发的话
                    // 客户端保留上一帧外观 —— 脱下装备人物模型还穿着，就是这个原因。
                    if source_container == CONTAINER_EQUIPMENT
                        || target_container == CONTAINER_EQUIPMENT
                    {
                        send_clean_show(state, peer, actor_id, actor_id as i64, writer)?;
                        // 装备变了，面板必须重算：物攻/物防的区间是「五维单值 +
                        // Σ装备 min/max」撑开的，只重发外观的话属性面板还是旧数字。
                        replay_hero_context(state, world_state, peer, actor_id, writer)?;
                    }
                    Ok(())
                }
                Err(error) => {
                    println!("[{peer}]   拖动失败: {}", error.describe());
                    Ok(())
                }
            }
        }
        CONTAINER_SUB_REMOVE => {
            let Some(request) = ContainerRemoveRequest::decode(payload) else {
                println!(
                    "[{peer}]   容器移除请求 payload {} 字节，不足 16，丢弃",
                    payload.len()
                );
                return Ok(());
            };
            println!(
                "[{peer}]   容器移除 uid={:#x} {}:{}",
                request.uid(),
                request.source_container_id,
                request.source_location
            );
            let mut book = load_goods_book(state, actor_id);
            // 定位只按「客户端说的源格位」，理由同移动分支：uid 是物品身份指纹，
            // 物品换过格就会变，拿它当判据会让一半请求被误判成「物品不存在」。
            let source_exists = book
                .container(request.source_container_id)
                .and_then(|container| container.get(request.source_location))
                .is_some();
            if !source_exists {
                println!(
                    "[{peer}]   移除请求 源格 {}:{} 是空的，重发源容器",
                    request.source_container_id, request.source_location
                );
                return send_container_contents(
                    state,
                    peer,
                    actor_id,
                    request.source_container_id,
                    writer,
                );
            }
            match book.take(request.source_container_id, request.source_location) {
                Some(goods) => {
                    println!(
                        "[{peer}]   已移除 {} x{}",
                        goods.goods_id, goods.number
                    );
                    persist_goods_book(state, actor_id, &book);
                    // 这里走全量重发：`send_container_contents` 自己会重新载入账本，
                    // uid 天然是落盘后的内容指纹，不需要在本地再 reload 一次。
                    send_container_contents(
                        state,
                        peer,
                        actor_id,
                        request.source_container_id,
                        writer,
                    )?;
                    // 从装备栏移除同样要重发外观，不然人物模型还挂着脱下来的装备。
                    if request.source_container_id == CONTAINER_EQUIPMENT {
                        send_clean_show(state, peer, actor_id, actor_id as i64, writer)?;
                        replay_hero_context(state, world_state, peer, actor_id, writer)?;
                    }
                    Ok(())
                }
                None => {
                    println!("[{peer}]   源格没有物品，移除无效");
                    Ok(())
                }
            }
        }
        CONTAINER_SUB_TAKE_ALL => {
            // 「全部拾取」：payload = [u32 目标容器][u32 源容器]。
            // 目前只有一种源容器有内容 —— 掉落盒虚拟容器，所以就是整盒捡走。
            if payload.len() != 8 {
                println!(
                    "[{peer}]   全部拾取 payload {} 字节，不是 8，丢弃",
                    payload.len()
                );
                return Ok(());
            }
            let target_container = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
            let source_container = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            println!(
                "[{peer}]   全部拾取 源容器 {source_container} -> 目标容器 {target_container}"
            );
            let Some((box_id, _chest)) = find_drop_chest_by_item_uid(state, source_container) else {
                println!(
                    "[{peer}]   全部拾取：源容器 {source_container} 不是掉落盒，暂不处理"
                );
                return Ok(());
            };
            let capacity = hx2_world::Container::default_capacity(source_container);
            let cleared: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
                .map(hx2_proto::equipment::ContainerRecord::removal)
                .collect();
            send_container_update(peer, source_container, &cleared, writer)?;
            pick_up_drop_chest(state, world_state, peer, actor_id, box_id, writer)
        }
        other => {
            println!(
                "[{peer}]   容器子消息 {other} 未实现，payload {} 字节 {}",
                payload.len(),
                hex_preview(payload, 32)
            );
            Ok(())
        }
    }
}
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
    let book = load_goods_book(state, actor_id);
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

/// 掉落盒没人理的存活上限（用户 2026-11-26 要求地面掉落有计时）。
pub(crate) const DROP_CHEST_LIFETIME: std::time::Duration = std::time::Duration::from_secs(300);

/// 清掉超时的掉落盒。
///
/// 计时从落地开始，被打开就重置（见 `open_drop_chest`）。广播销毁包给所有在线玩家
/// 而不是只给邻居：这条路径没有「发起者」，在线数 ≤ 6，8 字节一条不值得按地图过滤。
pub(crate) fn tick_drop_chests(state: &Arc<AppState>, world_state: &mut WorldState) {
    let now = std::time::Instant::now();
    let expired: Vec<i64> = match state.drop_chests.lock() {
        Ok(chests) => chests
            .iter()
            .filter(|(_, chest)| now.duration_since(chest.dropped_at) >= DROP_CHEST_LIFETIME)
            .map(|(id, _)| *id)
            .collect(),
        Err(_) => return,
    };
    for chest_id in expired {
        if let Ok(mut chests) = state.drop_chests.lock() {
            chests.remove(&chest_id);
        }
        let mut destroy = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN];
        let Ok(len) = hx2_proto::wire::encode_thing_destroy(chest_id, &mut destroy) else {
            continue;
        };
        destroy.truncate(len);
        if let Err(error) = world_state.world.leave(ThingId(chest_id)) {
            println!("   掉落盒 {chest_id:08X} 超时移出世界失败 {error:?}");
        }
        let players: Vec<i64> = world_state.actors.keys().copied().collect();
        state.registry.send_many(&players, &destroy);
        println!("   掉落盒 {chest_id:08X} 超过 {DROP_CHEST_LIFETIME:?} 没人捡，已清除");
    }
}

/// 拾取一只掉落箱：把里面的东西放回背包，再从世界里删掉箱子。
///
/// 触发点是客户端点地上的箱子发出的普通攻击（上行 `0x1008`）——
/// `combat::handle_client_skill` 解析出目标 uid 之后先来这里查一次，命中就不走战斗。
///
/// 背包满时箱子原样留着（不删、不落地），东西不会凭空蒸发。
/// 客户端点了地上的掉落盒（上行 0x103B），给它弹 4x6 拾取列表。
///
/// 上行 body = [8 字节盒子 uid][u32 1]（CBox::sub_1000B750，slot24）。
///
/// 下行同样是 action 0x103B，但 body 是 [u32 子类型][载荷]——客户端在
/// CBox::slot26（sub_1000B9C0）里按第一个 u32 分支：
/// - 1 → sub_1000BDB0(参数)：打开窗口 135（CTreasureWnd，4x6 物品格）
/// - 2 → sub_1000BE70(列表, 长度)：[u32 数量] + 每件 8 字节 [uid 低][uid 高]
/// - 3 → sub_1000C0F0()：关闭窗口
/// - 4 → sub_1000C340()：列表内容变更
///
/// 所以顺序是「先补物品私有上下文 → 再 2 填列表 → 最后 1 开窗」：
/// 填列表那条会在所有物品对象都建好后自己再开一次窗，但那一步只在物品对象
/// 建成功时执行；把 1 放最后，能保证窗口一定打开。盒子里的东西用丢弃那一刻
/// 记账的 uid（见 DropChest::uid_low），不用重新分配 —— 客户端按这个 uid 建对象。
pub(crate) fn open_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    box_uid: i64,
    subtype: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let _ = world_state;
    // 上行 body = [8 字节盒子 uid][u32 子类型]：1 = 请求打开（CBox::slot24 / sub_1000B750），
    // 3 = 请求关闭（slot25 / sub_1000B890）。
    //
    // 之前不分子类型、一律回「开窗」，于是「客户端要关 → 我们又开」死循环，
    // 客户端被高频包刷到交互失灵（用户 2026-11-24 实测「直接无法交互」）。
    if subtype != 1 && subtype != 3 {
        println!("[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} 暂不处理");
        return Ok(());
    }
    if subtype == 3 {
        // 客户端点一次盒子会连发「1（开）」和「3（关）」，两条几乎同时到。
        //
        // 2026-11-25 探针实测：早先这里「3 清除防抖记录」，于是客户端每帧发的
        // 「1」都能突破防抖重新回三包 —— 点一次盒子服务端发出 45 条私有上下文，
        // 客户端收包队列瞬间溢出，只有 2 条进了分发。表现就是窗口不开。
        //
        // 现在 3 什么都不做（既不清记录也不回包）：开窗节奏完全由 subtype 1 的
        // 时间窗控制，客户端连发再多也只回一次。
        return Ok(());
    }
    // 防抖：客户端会把 subtype 1 连发（鼠标停在盒子上每帧一条）。
    // 每回一次「填列表」客户端就会重建一次 CTreasureWnd（sub_1000BE70 先清列表），
    // 表现就是窗口一直闪。所以这里改成「打开状态」而非短时防抖：
    // 客户端发 subtype 3（关闭）时才清标记（见上面的 subtype==3 分支），
    // 另留 60 秒兜底，防止玩家不关窗直接走开导致这个盒子永久打不开。
    // 2 秒窗口：客户端停在盒子上每帧重发 subtype 1，只认第一次；
    // 玩家隔两秒再点仍然能重开（早先设 60 秒会让「关掉再点」失效）。
    const BOX_OPEN_TTL: std::time::Duration = std::time::Duration::from_secs(2);
    {
        let now = std::time::Instant::now();
        let Ok(mut opens) = state.box_open_at.lock() else {
            return Ok(());
        };
        if let Some(last) = opens.get(&(actor_id, box_uid)) {
            if now.duration_since(*last) < BOX_OPEN_TTL {
                return Ok(());
            }
        }
        opens.insert((actor_id, box_uid), now);
    }
    let contents = state
        .drop_chests
        .lock()
        .ok()
        .and_then(|chests| chests.get(&box_uid).cloned());
    let Some(chest) = contents else {
        println!(
            "[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} → 服务端没有这个盒子（actor {actor_id}）"
        );
        return Ok(());
    };
    // 有人来看 = 停止计时，否则玩家正在看拾取列表，盒子到点带着列表一起消失。
    if let Ok(mut chests) = state.drop_chests.lock() {
        if let Some(stored) = chests.get_mut(&box_uid) {
            stored.dropped_at = std::time::Instant::now();
        }
    }
    let summary: Vec<String> = chest
        .items
        .iter()
        .map(|item| format!("物品{}x{}", item.goods_id, item.number))
        .collect();
    println!(
        "[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} → 里面 {} 格：{}（actor {actor_id}）",
        chest.items.len(),
        summary.join(" ")
    );

    // 下行整包 = SC_THING_HEAD(4) + 盒子 uid(8) + sub_msgid(2) + body（THING_ACTION_HEAD_LEN=14）。
    //
    // **body 前 8 字节必须再带一遍盒子 uid**（2026-11-24 运行时探针实测）：
    // 客户端 CCreatureAction_Creature_OpenBox_CSC（sub_10017A90）的第一件事是
    //   v5 = (*a1+16)(a1, &v4);          // 取 data —— 拿到的是 body，**不含** 14 字节头
    //   v1 = *v5; v2 = v5[1]; v5 += 2;   // body 前 8 字节 = uid
    //   v3 = find(v1, v2);               // 查不到就整包丢弃
    // 也就是说头里那 8 字节 uid 这个 receiver 根本不看。
    //
    // 曾经（错误地）把 body 里的 uid 删掉、只留 [u32 子类型][u32 参数]，结果客户端
    // 把子类型 1 当成 uid 低位，find(1, 0) 永远查不到 → 每条包都被丢弃 → 窗口不开。
    // 运行时探针实测：接收器进入 10 次、find 调用 10 次、最后一次 uid=(1, 0)。
    //
    // 正确 body 布局：body = [u32 uid_low][u32 uid_high][u32 子类型][子类型参数]，
    // 找到对象后 v5 += 2 / v4 -= 8，剩余部分原样转给 CBox::slot26（vtable+104）。

    // 顺序是「先把东西备好，最后开窗」：
    //
    // 1) 先补物品私有上下文。`CBox::sub_1000BE70`（填列表）拿到 uid 后先去本地
    //    物品表查对象，查不到就自己 `CreateItem` —— 但那条路径只塞了 uid、没塞模板，
    //    建出来是空壳，`v16` 仍是 0，于是它连窗口都不开，只把盒子状态置成「已打开」。
    //    玩家看到的就是「点一下没反应，之后再也点不动」（2026-11-24 用户实测）。
    // 诊断开关（2026-11-24 22:20）：先只发开窗这一条。
    // 历史上只有这一条包时客户端真的把窗口弹出来过；后来加了「私有上下文 + 填列表」
    // 之后就再也开不出来。用这个开关分辨是哪一条把开窗挡掉的，定位完删掉。
    // 固定执行：先私有上下文（让客户端建出真物品对象），再填列表（subtype 2）。
    // 填列表处理完客户端会自己显示窗口 135 —— 见 sub_1000BE70 尾部 0xC093: push 3; push 135; slot3。
    {
        // 装备必须走 (5,2) 公共上下文：只有这条路径客户端才会建出效果对象，
        // (5,1) 只 memcpy 108 字节 —— 拾取窗口里的词条就是空的（和装备栏那次同一个坑）。
        // 每一格都要建物品对象：`CBox::sub_1000BE70`（填列表）拿到 uid 后先去本地
        // 物品表查，查不到就自己 `CreateItem` —— 那条路径只塞了 uid、没塞模板，
        // 建出来是空壳，于是它连窗口都不开。所以这里逐格发物品上下文。
        for item in &chest.items {
            // 装备必须走 (5,2) 公共上下文：只有这条路径客户端才会建出效果对象，
            // (5,1) 只 memcpy 108 字节 —— 拾取窗口里的词条就是空的（和装备栏那次同一个坑）。
            let rebuilt = item.equip.clone().and_then(|equip| {
                state.config.goods.get(item.goods_id).map(|prop| {
                    let mut goods = hx2_world::Goods::from_prop(
                        i64::from(item.uid_low),
                        prop,
                        item.number.max(1),
                    );
                    goods.equip = Some(equip);
                    goods
                })
            });
            match rebuilt {
                Some(goods) => {
                    println!(
                        "[{peer}] 场景服 → (5,2) 盒子物品公共上下文 uid={:08X}{:08X} 模板={} 数量={}",
                        item.uid_high, item.uid_low, item.goods_id, item.number
                    );
                    send_goods_context(&state.config, writer, item.uid_low, item.uid_high, &goods)?;
                }
                None => {
                    println!(
                        "[{peer}] 场景服 → (5,1) 盒子物品私有上下文 uid={:08X}{:08X} 模板={} 数量={}",
                        item.uid_high, item.uid_low, item.goods_id, item.number
                    );
                    send_item_context(
                        &state.config,
                        writer,
                        item.uid_low,
                        item.uid_high,
                        item.goods_id.max(0) as u32,
                        item.number.max(0) as u32,
                        0,
                        0,
                        DROP_CHEST_ITEM_ENDURE,
                        DROP_CHEST_ITEM_ENDURE,
                        &[0u8; hx2_proto::goods::EFFECT_SLOT_MAX * 2],
                        false,
                    )?;
                }
            }
        }

        // 1.5) 开窗请求（子类型 1）：客户端 CBox::sub_1000BDB0 干两件事——
        //   把盒子自身状态 this+17 置 1（之后 CBox::sub_1000AF20 才会发「关闭」=3），
        //   再给窗口管理器发一次动作 2。后者在 CTreasureWnd 的 switch 映射表里落
        //   default 空分支，所以它本身开不了窗口，但「状态置 1」是客户端认不认这个
        //   盒子已打开的依据，缺了它客户端只会一直重发 1、永不发 3。
        let mut open_body = Vec::with_capacity(16);
        open_body.extend_from_slice(&(box_uid as u32).to_le_bytes());
        open_body.extend_from_slice(&((box_uid >> 32) as u32).to_le_bytes());
        open_body.extend_from_slice(&1u32.to_le_bytes());
        open_body.extend_from_slice(&0u32.to_le_bytes());
        send_box_action(peer, box_uid, &open_body, writer)?;

        // 1.6) 主动把「盒子容器」推一遍。
        //
        // 客户端填列表（subtype 2）处理完会立刻给窗口 135 发消息 3 显示，
        // 紧接着 case 99 拿盒内物品的 uid 去容器管理器查（`CContainerMgr` slot2）；
        // 而它自己那条「打开容器 <物品uid>」的请求要等网络往返才回来，
        // 那时查必然是空的 → 窗口当场隐藏。先推一次，让它本地先有容器。
        // 容器号用**第一格**物品的 uid：客户端填列表尾部传给窗口的消息 3 里那个
        // uid 取自「第一个成功建出对象的物品」（sub_1000BE70 的 `if (!last) last = found`），
        // 窗口 case 99 又拿它去容器管理器查，所以两边必须对得上。
        if let Some(first) = chest.items.first() {
            send_drop_chest_container(peer, first.uid_low, &chest, writer)?;
        }

        // 2) 填列表：body = [u32 2][u32 件数] + 每件 [uid 低][uid 高]。
        //    一只掉落盒目前只装一件物品（丢弃时按件建盒）。
        // body = [u32 盒子 uid_low][u32 盒子 uid_high][u32 2][u32 件数][每件 8 字节 uid]。
        // 前 8 字节是 receiver 用来找盒子对象的，子类型 2 从第 9 字节开始。
        let mut fill_body = Vec::with_capacity(16 + chest.items.len() * 8);
        fill_body.extend_from_slice(&(box_uid as u32).to_le_bytes());
        fill_body.extend_from_slice(&((box_uid >> 32) as u32).to_le_bytes());
        fill_body.extend_from_slice(&2u32.to_le_bytes());
        fill_body.extend_from_slice(&(chest.items.len() as u32).to_le_bytes());
        for item in &chest.items {
            fill_body.extend_from_slice(&item.uid_low.to_le_bytes());
            fill_body.extend_from_slice(&item.uid_high.to_le_bytes());
        }
        send_box_action(peer, box_uid, &fill_body, writer)?;
    }

    // 不再发 subtype 1：它走到 `sub_1000BDB0` 后给窗口 135 发的是动作 2，
    // 而 CTreasureWnd 的 switch 映射表里 2 落到 default 空分支（0x1007AA10[2]=5），
    // 做了也没用。窗口显示完全由上面那条 subtype 2（填列表）触发。
    Ok(())
}

/// 发一条 action 0x103B 的盒子交互包。
fn send_box_action(
    peer: &str,
    box_uid: i64,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let Ok(len) = hx2_proto::wire::encode_thing_action(
        box_uid,
        super::ACTION_OPEN_BOX,
        body,
        &mut packet,
    ) else {
        println!("[{peer}]   掉落盒交互组包失败，跳过");
        return Ok(());
    };
    packet.truncate(len);
    send_via(writer, &packet)?;
    // body = [u32 uid_low][u32 uid_high][u32 子类型][...]，子类型在偏移 8。
    let subtype = body
        .get(8..12)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .unwrap_or(u32::MAX);
    println!("[{peer}] 场景服 → (5,5) 0x103B 盒子交互 子类型={subtype} 包长={len}");
    Ok(())
}

pub(crate) fn pick_up_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    chest_id: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(chest) = state
        .drop_chests
        .lock()
        .ok()
        .and_then(|mut chests| chests.remove(&chest_id))
    else {
        return Ok(());
    };

    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    let mut book = load_goods_book(state, actor_id);
    // 逐格往背包里放：可叠加的一格放 `pile_max` 件，装备这类一格 1 件。
    // 背包满了放不下的格留在盒子里，箱子不销毁 —— 不能让东西凭空蒸发
    // （用户 2026-11-27：`超过上限之后，剩余的不会留在盒子里，而是直接消失了`）。
    let mut remaining: Vec<DropItem> = Vec::new();
    let mut placed_all: Vec<(i32, i64)> = Vec::new();
    let mut taken_summary: Vec<String> = Vec::new();
    for item in &chest.items {
        match book.add_counted(
            CONTAINER_INVENTORY,
            item.goods_id,
            item.number,
            &state.config.goods,
        ) {
            Ok((placed, left)) => {
                // 装备的个体数据（词条 / 精炼 / 宝石 / 卡片都在 `effect_buf` 里）不走 add：
                // `add` 只按 `goods_id` 造一件白板，所以捡回来之后把丢掉那一刻抄下来的
                // 73 字节贴回新物品上。不贴的话用户会看到「丢一次、捡回来词条没了」。
                if let Some(equip) = item.equip.clone() {
                    if let Some((place, _)) = placed.first() {
                        if let Some(goods) = book
                            .container_mut(CONTAINER_INVENTORY)
                            .and_then(|container| container.get_mut(*place))
                        {
                            goods.equip = Some(equip);
                        }
                    }
                }
                placed_all.extend(placed);
                if left > 0 {
                    let mut rest = item.clone();
                    rest.number = left;
                    // 个体数据只有一份（`OssEquip` 摘录的是丢掉那一刻的状态），跟着第一件走了。
                    rest.equip = None;
                    remaining.push(rest);
                }
                taken_summary.push(format!("物品{}x{}", item.goods_id, item.number - left));
            }
            Err(error) => {
                // 这一格完全放不下：原样留在盒子里。
                println!(
                    "[{peer}]   拾取：物品{} 放不进背包（{error:?}），留在箱子",
                    item.goods_id
                );
                remaining.push(item.clone());
            }
        }
    }
    if placed_all.is_empty() {
        // 一件都没放进去：箱子原样放回去。
        if let Ok(mut chests) = state.drop_chests.lock() {
            chests.insert(chest_id, chest);
        }
        println!("[{peer}]   拾取失败：背包放不下，箱子 #{chest_id:08X} 留着");
        return Ok(());
    }
    persist_goods_book(state, actor_id, &book);
    // 落库后重载：add 分出来的是临时 uid，客户端要的是稳定 uid。
    let book = load_goods_book(state, actor_id);
    for (place, _uid) in &placed_all {
        send_slots_after_drag(
            &state.config,
            peer,
            &book,
            uid_high,
            CONTAINER_INVENTORY,
            &[*place],
            writer,
        )?;
    }
    if !remaining.is_empty() {
        // 拿走一部分，剩下的（数量或整格）留在盒子里继续能捡。
        let mut rest = chest.clone();
        rest.items = remaining;
        rest.dropped_at = std::time::Instant::now();
        let left_summary: Vec<String> = rest
            .items
            .iter()
            .map(|item| format!("物品{}x{}", item.goods_id, item.number))
            .collect();
        let left_container_id = rest.items.last().map(|item| item.uid_low);
        if let Ok(mut chests) = state.drop_chests.lock() {
            chests.insert(chest_id, rest.clone());
        }
        // 客户端那个 4×6 窗口还是旧内容，得重推一遍容器，否则捡走的那几格还显示着。
        if let Some(container_id) = left_container_id {
            send_drop_chest_container(peer, container_id, &rest, writer)?;
        }
        println!(
            "[{peer}]   拾取 → 从箱子 #{chest_id:08X} 拿走 {}，还剩 {}",
            taken_summary.join(" "),
            left_summary.join(" ")
        );
        return Ok(());
    }
    // 全部拿完 → 从世界里删掉箱子。`leave` 的广播只发给邻居（detach 之后自己不在
    // 九宫格里），所以自己这一份要单独发，否则点完箱子屏幕上还留着影子。
    let mut destroy = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN];
    let len = hx2_proto::wire::encode_thing_destroy(chest_id, &mut destroy)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "销毁包编码失败"))?;
    destroy.truncate(len);
    send_via(writer, &destroy)?;
    match world_state.world.leave(ThingId(chest_id)) {
        Ok(broadcasts) => {
            for broadcast in broadcasts {
                let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                state.registry.send_many(&recipients, &broadcast.packet);
            }
        }
        Err(error) => println!("[{peer}]   拾取：箱子 {chest_id:08X} 移出世界失败 {error:?}"),
    }
    println!(
        "[{peer}]   拾取 → 箱子 #{chest_id:08X} 清空，拿走 {}，落位 {placed_all:?}",
        taken_summary.join(" ")
    );
    Ok(())
}

/// 走到掉落物旁边（切比雪夫距离 ≤ 1）就把它捡走。
///
/// 客户端对场景里的怪物/NPC 右键不发任何上行包，所以拾取没法挂在「点击」上，
/// 只能由服务端在移动到达时判断。一次移动可能跨过好几个箱子，全部拾取。
pub(crate) fn pick_up_nearby_drop_chests(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    tile: hx2_proto::types::POINTS,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let map_id = current_map_id(state, actor_id);
    // 先只挑出「同一张图、离得够近」的箱子 id，避免在锁里动世界状态。
    let nearby: Vec<i64> = {
        let Ok(chests) = state.drop_chests.lock() else {
            return Ok(());
        };
        chests
            .iter()
            .filter(|(_, chest)| chest.map_id == map_id)
            .filter(|(id, _)| {
                world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == ThingId(**id))
                    .map(|thing| {
                        (thing.tile.x - tile.x).abs().max((thing.tile.y - tile.y).abs()) <= 1
                    })
                    .unwrap_or(false)
            })
            .map(|(id, _)| *id)
            .collect()
    };
    for chest_id in nearby {
        pick_up_drop_chest(state, world_state, peer, actor_id, chest_id, writer)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chest(box_id: i64, goods_id: i32, uid_low: u32) -> (i64, DropChest) {
        (
            box_id,
            DropChest::single(1, 8, goods_id, 1, uid_low, 0x0008_0004, None),
        )
    }

    /// 客户端拿盒内物品的 uid 当容器号来查内容，必须能按这个 uid 找回盒子。
    #[test]
    fn match_drop_chest_finds_the_chest_holding_that_item() {
        let chests: std::collections::HashMap<i64, DropChest> =
            [chest(0x0600_0001, 2000, 0xDA10_4779), chest(0x0600_0002, 1856, 0x5D4D_7408)]
                .into_iter()
                .collect();

        let (box_id, found) = match_drop_chest(&chests, 0xDA10_4779).expect("盒子 1 必须命中");
        assert_eq!(box_id, 0x0600_0001, "拾取时要靠这个 id 把盒子从世界里摘掉");
        assert_eq!(found.items[0].goods_id, 2000);
        let (box_id, other) = match_drop_chest(&chests, 0x5D4D_7408).expect("盒子 2 必须命中");
        assert_eq!(box_id, 0x0600_0002);
        assert_eq!(other.items[0].goods_id, 1856);
    }

    /// 不是盒子物品的容器号（背包 1、仓库 2、随便一个数）不能被误判成盒子。
    #[test]
    fn match_drop_chest_ignores_non_box_container_ids() {
        let chests: std::collections::HashMap<i64, DropChest> =
            [chest(0x0600_0001, 2000, 0xDA10_4779)].into_iter().collect();

        assert!(match_drop_chest(&chests, 1).is_none());
        assert!(match_drop_chest(&chests, 2).is_none());
        assert!(match_drop_chest(&chests, 0x1234_5678).is_none());
    }
}
