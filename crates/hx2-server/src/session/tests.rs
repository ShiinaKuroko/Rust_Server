use super::*;

use crate::session::domain::actor::starter::{
    debug_equipment, parse_gm_create_mode, DEBUG_ACCOUNT_LEVEL, DEBUG_EQUIP_SMELT_LEVEL,
};
use crate::session::contract::select::appearance_from_equipment;
use crate::session::domain::item::{CONTAINER_EQUIPMENT, CONTAINER_INVENTORY, THING_SC_CONTAINER};
use crate::session::domain::world::movement::{
    handle_move_mode, next_walk_style, walk_style_speed_level, WALK_STYLE_RUN, WALK_STYLE_SIT,
    WALK_STYLE_WALK,
};
use crate::session::domain::world::scene_enter::{enter_world, leave_world};
use crate::session::domain::world::world_tick::tick;
use hx2_proto::thing::THING_MAIN_PRIVATE_CONTEXT;
use std::path::Path;
use std::sync::Arc;

fn real_config() -> Config {  // 单测跑在 crate 目录下，真实脚本目录在 ../../data/Scp。
    let directory = Path::new("../../data/Scp");
    // 缺配置表直接失败，不许静默跳过——跳过等于这条测试假装通过（审查 P2-10）。
    assert!(
        directory.is_dir(),
        r#"单测依赖真实配置表 server/data/Scp（相对 crate 目录的 ../../data/Scp），当前不在。
修复：先跑 python tools/rustgen/gen_contracts.py 之外的表导入脚本，或在完整工作区里跑测试；
如果这是 CI，请把 server/data/Scp 一起打包，别裁掉——裁掉后这 5 条测试会红（这是故意的）。"#
    );
    Config::load(directory).expect("配置表必须能读出来")
}

/// 取一个包的前 4 字节，即 `(root, main_action)`，用来断言「到底发了哪条包」。
fn head(packet: &[u8]) -> (u16, u16) {
    assert!(packet.len() >= 4, "包短于 4 字节，没有动作头");
    (
        u16::from_le_bytes([packet[0], packet[1]]),
        u16::from_le_bytes([packet[2], packet[3]]),
    )
}

/// 装备的私有上下文必须是 108 字节，10 个效果槽落在 `0x18 + 2i`。
///
/// 客户端 `CEquipment::OnSetPrivateContext`（`ThingClient!0x10011DA0`）第一句就是
/// `if ( n108 != 108 ) return 0;` —— 长度不对整件丢掉，词条一条都进不去，
/// 详情页就只剩客户端自己从 `Equipment.cse` 查得到的名字、档次、防御、耐久。
#[test]
fn equipment_context_carries_effect_slots_at_0x18() {
    let config = real_config();
    for goods_id in [11, 40, 190, 1827, 1207, 247, 1856] {
        assert_eq!(
            crate::session::domain::item::goods_context_len(&config, goods_id),
            108,
            "物品 {goods_id} 应该是装备类，数据区 108 字节"
        );
    }
    let (writer, reader) = std::sync::mpsc::channel();
    let effects: Vec<u8> = (0u8..26).collect();
    crate::session::domain::item::send_item_context(
        &config, &writer, 7, 8, 247, 1, 7, 3, 1000, 1000, &effects, true,
    )
    .expect("发装备上下文");
    let packet = reader.try_recv().expect("必须收到包");
    assert_eq!(packet.len(), 16 + 108, "整包 = 16 字节头 + 108 数据区");
    // 带绑定字样的装备必须把 `OSS_FLAG_IDENTIFY` 带出去，否则客户端不显示「已绑定」。
    let flags = u32::from_le_bytes([packet[24], packet[25], packet[26], packet[27]]);
    assert_ne!(flags & 0x2, 0, "flags 的「已绑定」位必须为 1");
    // 画「附加属性（词条）」的闸门是 bit11（`CThingClass` vtable 槽 5 = `(flags & 0x800) != 0`）。
    // 这一位漏发过很久：面板算进了词条，但详情页一条都画不出来。
    assert_ne!(flags & 0x800, 0, "flags 的词条可见位（bit11）必须为 1");
    // 精炼 / 升级等级落在 body 0x0C（包内 16 + 0x0C = 28）。
    assert_eq!(
        u32::from_le_bytes([packet[28], packet[29], packet[30], packet[31]]),
        7,
        "0x0C 必须是升级次数"
    );
    // 名字后缀 `+N` 与「剩余 N 个插槽」用的是另外两格（2026-11-24 联调实证）。
    let upgrade = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_UPGRADE_LEVEL;
    assert_eq!(
        u32::from_le_bytes([packet[upgrade], packet[upgrade + 1], packet[upgrade + 2], packet[upgrade + 3]]),
        7,
        "0x2C 是升级等级，客户端靠它画 +7 名字后缀"
    );
    // 0x30 = 剩余插槽数，真值来自 `OssEquip::slot_count()`（传进来的 3）。
    // 客户端段 21 在拿到 0 时整段不画，所以「3 孔镶满」天然就是「不显示」。
    let sockets = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_FREE_SOCKETS;
    assert_eq!(
        u32::from_le_bytes([packet[sockets], packet[sockets + 1], packet[sockets + 2], packet[sockets + 3]]),
        3,
        "0x30 必须是剩余孔位真值，客户端据此画「剩余 N 个插槽」"
    );
    for index in 0..10usize {
        let offset = 16 + 0x18 + index * 2;
        let expected = [effects[index * 2], effects[index * 2 + 1]];
        assert_eq!(&packet[offset..offset + 2], &expected[..], "第 {index} 个效果槽");
    }
}

/// 调试装备的 `+7` 打包字节必须被 `OssEquip` 的访问器解回「7 次升级 / 3 个凹槽」。
///
/// 这个字节最终走 `OssEquip::update_count()` 落到物品私有上下文的 body 0x0C
/// （`EQUIPMENT_OFFSET_SMELT_LEVEL`），客户端靠它给装备名加 `+7`；解错一位就成白装。
#[test]
fn debug_equipment_smelt_level_packs_seven_updates() {
    let mut equip = hx2_proto::goods::OssEquip::default();
    equip.smelt_level = DEBUG_EQUIP_SMELT_LEVEL;
    assert_eq!(equip.update_count(), 7, "升级次数（+N）");
    assert_eq!(equip.slot_count(), 3, "凹槽数");
}

/// 联调号的装备清单必须和真实物品表、装备容器对得上：
/// 每件都在表里、都是装备、位置落在 16 格以内、该件的 `可装备位置` 确实收这个格子。
#[test]
fn debug_equipment_fits_the_real_table_and_container() {
    let config = real_config();
    for career in 1..=4u32 {
        let slots = debug_equipment(career);
        assert!(slots.len() >= 11, "职业 {career} 只有 {} 件", slots.len());
        for (place, goods_id) in slots {
            assert!(place < 16, "位置 {place} 超出 16 格装备容器");
            let prop = config
                .goods
                .get(goods_id)
                .unwrap_or_else(|| panic!("物品 {goods_id} 不在物品表里"));
            let equip = prop
                .equip
                .as_ref()
                .unwrap_or_else(|| panic!("物品 {goods_id} 不是装备"));
            assert!(
                equip.positions.contains(&(place as i8)),
                "物品 {goods_id} 的可装备位置 {:?} 不含 {place}",
                equip.positions
            );
            assert!(
                prop.level <= u16::from(DEBUG_ACCOUNT_LEVEL),
                "物品 {goods_id} 要 {} 级，调试号只有 {}",
                prop.level,
                DEBUG_ACCOUNT_LEVEL
            );
        }
    }
}

fn goods_row(container: u8, place: u8, goods_id: i32) -> SGoodsGet_GetSet {
    let mut row = SGoodsGet_GetSet::default();
    row.lContainerID = container;
    row.lPlace = place;
    row.lGoodsID = goods_id;
    row.lNum = 1;
    row
}

/// 选角裸体那件事的回归：外观必须跟着装备栏走，并且按性别选模型。
#[test]
fn appearance_follows_equipment_and_sex() {
    let config = real_config();

    // 战士男：皮褂 1900 / 皮裙 1901 / 石刀 1902，部件槽 2 / 4 / 18。
    // 背包里的两堆药和一件备用的 1903 都在容器 2，不该进外观。
    let male = vec![
        goods_row(CONTAINER_EQUIPMENT as u8, 2, 1900),
        goods_row(CONTAINER_EQUIPMENT as u8, 3, 1901),
        goods_row(CONTAINER_EQUIPMENT as u8, 7, 1902),
        goods_row(CONTAINER_INVENTORY as u8, 0, 2000),
        goods_row(CONTAINER_INVENTORY as u8, 12, 1903),
    ];
    let appearance = appearance_from_equipment(&male, &config, 1);
    assert_eq!(appearance[2], 3352, "皮褂男外形");
    assert_eq!(appearance[4], 3386, "皮裙男外形");
    assert_eq!(appearance[18], 5005, "石刀男外形");
    assert_eq!(
        appearance.iter().filter(|model| **model > 0).count(),
        3,
        "只有装备栏的三件会上身"
    );

    // 法师女：麻衫 1903 / 麻裙 1904 / 禾杖 1905，同一批槽位换个模型。
    let female = vec![
        goods_row(CONTAINER_EQUIPMENT as u8, 2, 1903),
        goods_row(CONTAINER_EQUIPMENT as u8, 3, 1904),
        goods_row(CONTAINER_EQUIPMENT as u8, 7, 1905),
    ];
    let appearance = appearance_from_equipment(&female, &config, 2);
    assert_eq!(appearance[2], 3621, "麻衫女外形");
    assert_eq!(appearance[4], 3655, "麻裙女外形");
    assert_eq!(appearance[18], 5045, "禾杖女外形");
}

/// 行走按钮三态轮换：走 → 跑 → 坐 → 走。
///
/// 依据 ThingClient.dll `sub_10051430` / WndMgr.dll `sub_10050330` 的实证：
/// 属性 39 的 0/1/2 分别对应 Act_Walk / Act_Run / Act_Sit 三张图和三种 tooltip。
/// 这条测试就是「按钮点三下必须回到原点」的最小检查。
#[test]
fn walk_style_cycles_through_three_states() {
    let mut style = WALK_STYLE_WALK;
    style = next_walk_style(style);
    assert_eq!(style, WALK_STYLE_RUN);
    style = next_walk_style(style);
    assert_eq!(style, WALK_STYLE_SIT);
    style = next_walk_style(style);
    assert_eq!(style, WALK_STYLE_WALK, "第三下必须绕回走，不能卡在坐");
    // 库里可能留着越界值，不能 panic 也不能原地不动。
    assert_eq!(next_walk_style(9), WALK_STYLE_WALK);
}

/// 移速等级：走 3 / 跑 4 / 坐 0。
///
/// 动作码不再单独映射 —— 0x102C 的 4 字节直接用属性 39 的同一套编号
/// （0 走 / 1 跑 / 2 坐），这条测试只守住档位表。
#[test]
fn walk_style_speed_levels() {
    assert_eq!(walk_style_speed_level(WALK_STYLE_WALK), 3);
    assert_eq!(walk_style_speed_level(WALK_STYLE_RUN), 4);
    assert_eq!(walk_style_speed_level(WALK_STYLE_SIT), 0);
}

/// 进图整链：建图 → 刷怪 → 进九宫格 → 下发主角上下文与两个容器。
///
/// 世界状态现在由调用方独占借用，不存在「持锁再锁」的自锁路径；
/// 这条测试守的是「进图能跑通并且真的发包」。
#[test]
fn enter_world_builds_map_and_sends_context() {
    let (_state, receiver, _world_state, _thing) = session_for_test();
    let packets: Vec<Vec<u8>> = receiver.try_iter().collect();
    assert!(!packets.is_empty(), "进图必须下发主角上下文，一个包都没发");
    // 只数包数是假绿：必须真的看到 (5,1) 和两个容器（审查 P2-10）。
    assert!(
        packets
            .iter()
            .any(|packet| head(packet) == (CMD_ROOT_THING, THING_MAIN_PRIVATE_CONTEXT)),
        "进图必须下发 (5,1) 主角私有上下文，实际收到 {} 个包：{:?}",
        packets.len(),
        packets.iter().map(|packet| head(packet)).collect::<Vec<_>>()
    );
    assert!(
        packets
            .iter()
            .filter(|packet| head(packet) == (CMD_ROOT_THING, THING_SC_CONTAINER))
            .count()
            >= 2,
        "装备栏和背包是两个独立容器，必须各发一次 (5,7)"
    );
}

/// 没穿装备时 32 个槽必须全 0，客户端会拿默认部件拼，不能留垃圾值。
#[test]
fn naked_actor_leaves_every_appearance_slot_zero() {
    let config = real_config();
    let appearance = appearance_from_equipment(&[], &config, 1);
    assert_eq!(appearance, [0u32; APPEARANCE_PARTS]);
}

/// 起一个真实会话：内存库 + 真实配置表 + 存活的接收端 + 已进图。
///
/// 返回的 `WorldState` 就是世界循环手里那一份，测试直接借用它调业务函数，
/// 和线上调用方式一致（没有锁、没有子线程）。
#[allow(clippy::type_complexity)]
fn session_for_test() -> (
    Arc<AppState>,
    std::sync::mpsc::Receiver<Vec<u8>>,
    WorldState,
    ThingId,
) {
    let config = real_config();
    let database = Database::open_in_memory().expect("内存库");
    {
        let mut record = actor::new_actor(1, 5001, "测试角色", 1, 8, 175, 337);
        record.lCampID = 1;
        actor::save(&database, &record).expect("存角色");
    }
    // 命令通道的接收端必须活到测试结束：断开后 `commands.send()` 会返回 Err，
    // 将来若有测试覆盖 GM 的 `RefreshHero` 就会无故失败。
    let (command_sender, _command_receiver) =
        std::sync::mpsc::channel::<ClientCommand>();
    let html = crate::html::Engine::load(crate::html::TEMPLATE_DIRECTORY, false)
        .expect("模板目录必须存在");
    let state = Arc::new(AppState::new(
        database,
        config,
        "127.0.0.1".into(),
        6101,
        command_sender,
        html,
    ));
    // 接收端必须活着：通道断开时 send_via 返回 BrokenPipe，进图会半途失败。
    let (writer, receiver) = std::sync::mpsc::channel::<Vec<u8>>();
    let mut world_state = WorldState::new();
    let mut published = std::collections::HashSet::new();
    let thing = enter_world(
        &state,
        &mut world_state,
        "[test]",
        5001,
        &writer,
        &mut published,
    )
    .expect("进图不该报错")
    .expect("进图必须返回实体句柄");
    (state, receiver, world_state, thing)
}

/// 下线路径：从九宫格摘掉 + 清运行时状态 + 发 0x1002 销毁包。
#[test]
fn leave_world_removes_entity_and_runtime() {
    let (state, _receiver, mut world_state, thing) = session_for_test();
    leave_world(&state, &mut world_state, "[test]", Some(thing));
    assert!(
        world_state.world.all_things().all(|other| other.id != thing),
        "下线后九宫格里不能留幽灵实体"
    );
    assert!(
        !world_state.actors.contains_key(&thing.0),
        "下线必须清掉运行时状态，否则重登会读到上次的血量和冷却"
    );
}

/// 切行走模式会重发整包主角现场，而且真的投进了写队列。
///
/// 发的是 `(5,2)` 而不是 `(5,1)`：两者 body 完全一样（345 字节），
/// 只差 m_wKeyMain，客户端走同一个处理器（见 `send_hero_context` 的 main 选择）。
/// 只断言 `move_modes` 变了是假绿：即使一个包都没发（客户端按钮不变），
/// 测试照样通过（审查 P2-10）。
#[test]
fn move_mode_sends_public_context() {
    let (state, receiver, mut world_state, thing) = session_for_test();
    // 先丢掉进图那批包，后面收到的才是切模式引起的。
    receiver.try_iter().for_each(drop);
    let Some(writer) = state.registry.sender_of(thing.0) else {
        panic!("进图后必须能借到写通道");
    };
    handle_move_mode(
        &state,
        &mut world_state,
        "[test]",
        Some(thing),
        Some(thing.0 as u32),
        &writer,
    )
    .expect("切移动模式不该报错");
    assert_eq!(
        world_state.runtime.move_modes.get(&thing.0).copied(),
        Some(WALK_STYLE_RUN),
        "走 → 跑"
    );
    let packets: Vec<Vec<u8>> = receiver.try_iter().collect();
    let context = packets
        .iter()
        .find(|packet| {
    head(packet) == (CMD_ROOT_THING, hx2_proto::thing::THING_MAIN_PUBLIC_CONTEXT)
});
    let Some(context) = context else {
        panic!("切行走模式必须重发 (5,2) 主角现场，实际收到：{:?}",
            packets.iter().map(|packet| head(packet)).collect::<Vec<_>>());
    };
    assert!(context.len() > 300, "重发的必须是整包（body 329 字节），实际 {} 字节", context.len());
}

/// 切行走模式会重发整包私有上下文，**不能**顺手重建 `ActorRuntime`：
/// 改前每次调用都 insert 满血满蓝，战斗中按一下走/跑/坐就回满、冷却清空，
/// 还会把满值写进存档（2026-11-22 审查 P0-1）。
#[test]
fn move_mode_does_not_reset_actor_runtime() {
    let (state, _receiver, mut world_state, thing) = session_for_test();
    // 造一个「已经被打残、而且刚放过技能」的状态。
    {
        let runtime = world_state
            .actors
            .get_mut(&thing.0)
            .expect("进图后必须有运行时状态");
        runtime.hp = 1;
        runtime.mp = 2;
    }
    let Some(writer) = state.registry.sender_of(thing.0) else {
        panic!("进图后必须能借到写通道");
    };
    handle_move_mode(
        &state,
        &mut world_state,
        "[test]",
        Some(thing),
        Some(thing.0 as u32),
        &writer,
    )
    .expect("切移动模式不该报错");

    let runtime = world_state.actors.get(&thing.0).expect("运行时状态必须还在");
    assert_eq!((runtime.hp, runtime.mp), (1, 2), "切行走模式不能重置血量和法力");
}

/// 定时器整链：存盘节拍推进 → 在线坐标落库 → 耐久结算 → 怪物节拍推进。
///
/// 用「库里坐标跟着世界里的新坐标变」当判据，比数包数可靠：出生点附近不一定有怪，
/// 数包会假红；而这条路径必须把玩家的实时位置写回存档。
#[test]
fn tick_saves_online_position_and_advances_clocks() {
    let (state, _receiver, mut world_state, thing) = session_for_test();
    world_state
        .world
        .move_along(thing, &[POINTS::new(176, 338)])
        .expect("先挪一格");
    let before_save = world_state.last_save_ms;
    let before_monster = world_state.last_monster_tick_ms;
    tick(&state, &mut world_state, 10_000_000);
    assert!(
        world_state.last_save_ms > before_save,
        "10 秒后存盘节拍必须推进"
    );
    assert!(
        world_state.last_monster_tick_ms > before_monster,
        "10 秒后怪物节拍必须推进"
    );
    let database = state.database.lock().expect("库不能毒化");
    let record = actor::load(&database, 5001)
        .expect("读角色")
        .expect("角色必须存在");
    assert_eq!(
        (record.lCurMapLocX, record.lCurMapLocY),
        (176, 338),
        "tick 必须把在线坐标写回库"
    );
}

/// 客户端关闭仓库/交易窗口（0x1047 cmd=6）时，进世界后的会话必须清掉
/// 仓库/商店交互状态，否则之后右键背包物品仍会按旧窗口执行存入/出售。
#[test]
fn closing_window_after_world_entry_clears_interaction_state() {
    let (state, _receiver, _world_state, _thing) = session_for_test();
    let mut world_loop = WorldLoop::new(state);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let stream = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (_server_stream, _) = listener.accept().unwrap();
    let (writer, _writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let mut session = SessionState::new(
        "[test]".into(),
        stream,
        writer,
        0,
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    session.my_actor_id = Some(5001);
    session.pending_actor_id = None;
    session.open_interaction = Some(super::session_state::OpenInteraction::Depot);
    session.open_shop = Some(super::session_state::OpenShop {
        npc_uid_low: 1,
        npc_uid_high: 0,
        map_id: 1,
        entry: hx2_config::ShopEntry {
            map_id: 1,
            npc_id: 0,
            name: "test".into(),
            goods: Vec::new(),
        },
    });
    world_loop.sessions.insert(42, session);

    world_loop.handle_command(ClientCommand::MapLoaded { connection_id: 42 }, 0);

    let session = world_loop.sessions.get(&42).expect("会话必须还在");
    assert_eq!(session.open_interaction, None, "关闭仓库后交互状态必须清空");
    assert!(session.open_shop.is_none(), "关闭交易窗口后商店状态必须清空");
    assert_eq!(session.my_actor_id, Some(5001), "清交互状态不能影响已进世界的角色");
}

/// 背包已满时从仓库右键取出，物品留在仓库并发送「背包已满」飘字提示。
#[test]
fn take_from_depot_when_bag_full_keeps_item_and_notifies() {
    let (state, _receiver, _world_state, _thing) = session_for_test();
    let (writer, writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let mut book = hx2_world::GoodsBook::new(5001);
    let bag_cap = book.container(CONTAINER_INVENTORY).expect("背包必须存在").capacity();
    for _ in 0..bag_cap {
        book.add(CONTAINER_INVENTORY, 1856, 1, &state.config.goods)
            .expect("填满背包");
    }
    let depot_container = crate::session::domain::item::depot::DEPOT_CONTAINER_ID_BASE;
    book.add(depot_container, 1856, 1, &state.config.goods)
        .expect("仓库放一件待取物品");
    let depot_item = book
        .container(depot_container)
        .and_then(|c| c.get(0))
        .expect("仓库第 0 格必须有物品")
        .clone();

    crate::session::domain::item::depot::take_goods_from_depot(
        &state,
        "[test]",
        5001,
        &mut book,
        depot_container,
        0,
        &depot_item,
        &writer,
    )
    .expect("背包满拦截不该报错");

    assert!(
        book.container(depot_container).and_then(|c| c.get(0)).is_some(),
        "背包满时仓库物品必须保留"
    );
    let packet = writer_rx.try_recv().expect("必须下发一条飘字提示包");
    assert!(writer_rx.try_recv().is_err(), "不应额外下发容器更新包");
    let expected_gbk = crate::session::infra::encode_gbk("背包已满");
    assert!(
        packet.windows(expected_gbk.len()).any(|w| w == expected_gbk.as_slice()),
        "提示包正文必须包含「背包已满」GBK 字节"
    );
}

#[test]
fn gm_create_mode_parses_level_and_gma() {
    assert_eq!(parse_gm_create_mode("GM01"), (1, false));
    assert_eq!(parse_gm_create_mode("GM20"), (20, false));
    assert_eq!(parse_gm_create_mode("gm40"), (40, false));
    assert_eq!(parse_gm_create_mode("GM120"), (120, false));
    assert_eq!(parse_gm_create_mode("GM00"), (1, false));
    assert_eq!(parse_gm_create_mode("GM121"), (1, false));
    assert_eq!(parse_gm_create_mode("GMA"), (120, true));
    assert_eq!(parse_gm_create_mode("GMAtest"), (120, true));
    assert_eq!(parse_gm_create_mode("gma99"), (120, true));
    assert_eq!(parse_gm_create_mode("普通玩家"), (1, false));
}

#[test]
fn depot_page_request_replies_with_cmd7_packet() {
    let (state, _receiver, _world_state, _thing) = session_for_test();
    {
        let db = state.database.lock().unwrap();
        hx2_db::session_tables::save_depot_level(db.connection(), 5001, 3).unwrap();
    }
    let (writer, writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let mut body = Vec::new();
    body.extend_from_slice(&crate::session::domain::item::depot::DEPOT_CMD_PAGE.to_le_bytes());
    body.extend_from_slice(&2u32.to_le_bytes());
    crate::session::domain::item::depot::handle_depot_request(&state, "[test]", 5001, &body, &writer)
        .expect("翻页请求不该报错");
    let packets: Vec<Vec<u8>> = writer_rx.try_iter().collect();
    let expected = crate::session::domain::item::depot::build_depot_page_packet(5001, 2);
    assert!(
        packets.iter().any(|p| p == &expected),
        "翻页必须回发 0x1047 cmd 7 page=2 以点亮翻页按钮"
    );
}

#[test]
fn depot_unlock_and_upgrade_enforce_level_and_money() {
    let (state, _receiver, _world_state, _thing) = session_for_test();
    let (writer, writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    // 1. 设为 20 级、0 铜 → 开通失败
    {
        let db = state.database.lock().unwrap();
        let mut rec = actor::load(&db, 5001).unwrap().unwrap();
        rec.lExploitLevel = 20;
        rec.lHoldMoney = 0;
        actor::save(&db, &rec).unwrap();
    }
    let (opened, changed) =
        crate::session::domain::item::depot::unlock_depot(&state, "[test]", 5001, 6, 0, &writer)
            .unwrap();
    assert_eq!((opened, changed), (false, false));
    let _: Vec<_> = writer_rx.try_iter().collect();

    // 2. 给 20 金 → 开通成功（level=1）
    {
        let db = state.database.lock().unwrap();
        let mut rec = actor::load(&db, 5001).unwrap().unwrap();
        rec.lHoldMoney = 200_000;
        actor::save(&db, &rec).unwrap();
    }
    let (opened, changed) =
        crate::session::domain::item::depot::unlock_depot(&state, "[test]", 5001, 6, 0, &writer)
            .unwrap();
    assert_eq!((opened, changed), (true, true));
    let _: Vec<_> = writer_rx.try_iter().collect();

    // 3. 升到 40 级、身上 0 铜 → 升级第 2 页提示「升级仓库需要20金，当前金钱不足」
    {
        let db = state.database.lock().unwrap();
        let mut rec = actor::load(&db, 5001).unwrap().unwrap();
        rec.lExploitLevel = 40;
        rec.lHoldMoney = 0;
        actor::save(&db, &rec).unwrap();
    }
    let mut cmd3 = Vec::new();
    cmd3.extend_from_slice(&crate::session::domain::item::depot::DEPOT_CMD_UPGRADE.to_le_bytes());
    let upgraded =
        crate::session::domain::item::depot::handle_depot_request(&state, "[test]", 5001, &cmd3, &writer)
            .unwrap();
    assert!(!upgraded);
    let pkts: Vec<Vec<u8>> = writer_rx.try_iter().collect();
    let lack_gbk = crate::session::infra::encode_gbk("升级仓库需要20金，当前金钱不足");
    assert!(pkts.iter().any(|p| p.windows(lack_gbk.len()).any(|w| w == lack_gbk.as_slice())));

    // 4. 给 20 金 → 扩容到第二页成功，飘字「仓库已经扩容到第二页，消耗：20金」
    {
        let db = state.database.lock().unwrap();
        let mut rec = actor::load(&db, 5001).unwrap().unwrap();
        rec.lHoldMoney = 200_000;
        actor::save(&db, &rec).unwrap();
    }
    let upgraded =
        crate::session::domain::item::depot::handle_depot_request(&state, "[test]", 5001, &cmd3, &writer)
            .unwrap();
    assert!(upgraded);
    let pkts: Vec<Vec<u8>> = writer_rx.try_iter().collect();
    let ok_gbk = crate::session::infra::encode_gbk("仓库已经扩容到第二页，消耗：20金");
    assert!(pkts.iter().any(|p| p.windows(ok_gbk.len()).any(|w| w == ok_gbk.as_slice())));
}

#[test]
fn closing_equipment_container_keeps_shop_interaction_while_closing_shop_clears_it() {
    let (state, _receiver, _world_state, _thing) = session_for_test();
    let mut world_loop = WorldLoop::new(state);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let stream = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (_server_stream, _) = listener.accept().unwrap();
    let (writer, _writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let mut session = SessionState::new(
        "[test]".into(),
        stream,
        writer,
        0,
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    session.my_actor_id = Some(5001);
    session.open_interaction = Some(super::session_state::OpenInteraction::Shop);
    session.open_shop = Some(super::session_state::OpenShop {
        npc_uid_low: 1,
        npc_uid_high: 0,
        map_id: 8,
        entry: hx2_config::ShopEntry {
            map_id: 8,
            npc_id: 0,
            name: "杂货店".into(),
            goods: vec![2004],
        },
    });
    world_loop.sessions.insert(77, session);

    // 关闭装备栏（container 1）不应清掉商店状态
    let mut close_equip = Vec::new();
    close_equip.extend_from_slice(&6u16.to_le_bytes());
    close_equip.extend_from_slice(&CONTAINER_EQUIPMENT.to_le_bytes());
    world_loop.handle_command(
        ClientCommand::Container {
            connection_id: 77,
            body: close_equip,
        },
        0,
    );
    let s = world_loop.sessions.get(&77).unwrap();
    assert_eq!(s.open_interaction, Some(super::session_state::OpenInteraction::Shop));
    assert!(s.open_shop.is_some());

    // 关闭商店容器（container 8）必须清掉商店状态
    let mut close_shop = Vec::new();
    close_shop.extend_from_slice(&6u16.to_le_bytes());
    close_shop.extend_from_slice(&crate::session::domain::item::shop::SHOP_CONTAINER_ID.to_le_bytes());
    world_loop.handle_command(
        ClientCommand::Container {
            connection_id: 77,
            body: close_shop,
        },
        0,
    );
    let s = world_loop.sessions.get(&77).unwrap();
    assert_eq!(s.open_interaction, None);
    assert!(s.open_shop.is_none());
}

#[test]
fn quick_shop_right_click_disables_buy_and_respects_equipment_panel() {
    let (state, _receiver, mut world_state, _thing) = session_for_test();
    let (writer, writer_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let open_shop = super::session_state::OpenShop {
        npc_uid_low: 1,
        npc_uid_high: 0,
        map_id: 8,
        entry: hx2_config::ShopEntry {
            map_id: 8,
            npc_id: 0,
            name: "杂货店".into(),
            goods: vec![2004],
        },
    };

    // 1. 商店货架右键快速购买必须被忽略
    let outcome = crate::session::contract::container::handle_quick_interaction(
        &state,
        &mut world_state,
        "[test]",
        5001,
        Some(super::session_state::OpenInteraction::Shop),
        Some(&open_shop),
        Some(false),
        crate::session::domain::item::shop::SHOP_CONTAINER_ID,
        0,
        0,
        &writer,
    )
    .unwrap();
    assert_eq!(
        outcome,
        crate::session::contract::container::QuickOutcome::Handled { money_changed: false }
    );
    assert!(writer_rx.try_recv().is_err(), "禁用右键购买后不应下发任何包");

    // 2. 商店开着且装备栏也开着时，右键背包非装备应触发卖出（由客户端确认后发包）
    let outcome = crate::session::contract::container::handle_quick_interaction(
        &state,
        &mut world_state,
        "[test]",
        5001,
        Some(super::session_state::OpenInteraction::Shop),
        Some(&open_shop),
        Some(true),
        CONTAINER_INVENTORY,
        0,
        0,
        &writer,
    )
    .unwrap();
    assert!(matches!(
        outcome,
        crate::session::contract::container::QuickOutcome::Handled { .. }
    ));
}
