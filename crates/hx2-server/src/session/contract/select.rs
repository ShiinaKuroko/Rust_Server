//! 选角服：角色列表、选角、建角、删角、外观拼装。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use std::sync::Arc;
use std::io;
use crate::session::{APPEARANCE_PARTS, ActorRecord, AppState, CMD_ROOT_SELECTACTOR, Config, Connection, Database, SELECTACTOR_SC_JUMP_START, SELECTACTOR_SC_SELECT, SGoodsGet_GetSet, TURN_SELECT_NOTICE, actor, encode_actor_list};
use crate::session::infra::read_u32;
use crate::session::domain::item::{CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};

/// 按装备栏算出选角界面要的 32 个外观模型 ID。
///
/// 布局见 `hx2_proto::selection::APPEARANCE_OFFSET`：角色记录 +0x3C 起 32 个 u32，
/// **下标是装备表「部件ID」列、值是「外形1_show」列**（按性别二选一）。
/// 前人伪服 `hx2stub/.../inventory.py:113 selection_appearance_models` 就是这么拼的，
/// 它的单测断言石刀落在索引 18、男 5005 / 女 5041，与我们 Equipment.cse 的数据一致，
/// 说明这个语义是在客户端上对出来的，不是猜的。
///
/// 部件槽 -1 的装备（首饰、材料那 144 件）不显示在身上，跳过。
/// 性别用客户端编码：1 男 / 2 女（`ActorHeadRes.cse` 的「职业 + 性别 + 头像索引」
/// 与 `default_face_index` 的注释互为反证）。
pub(crate) fn appearance_from_equipment(
    rows: &[SGoodsGet_GetSet],
    config: &Config,
    sex: u32,
) -> [u32; APPEARANCE_PARTS] {
    const SEX_FEMALE: u32 = 2;  // 客户端建角包里的女性编码；其余（含 0）按男性处理。
    let mut appearance = [0u32; APPEARANCE_PARTS];
    for row in rows {
        if row.lContainerID as u32 != CONTAINER_EQUIPMENT {
            continue;
        }
        let Some(equip) = config
            .goods
            .get(row.lGoodsID)
            .and_then(|prop| prop.equip.as_ref())
        else {
            continue;
        };
        if !(0..APPEARANCE_PARTS as i32).contains(&equip.part_id) {
            continue;
        }
        let model = if sex == SEX_FEMALE {
            equip.female_show_model
        } else {
            equip.male_show_model
        };
        // 模型 ID 为 0 表示这件装备这一性别没有外形，留空让客户端用默认部件。
        if model > 0 {
            appearance[equip.part_id as usize] = model as u32;
        }
    }
    appearance
}

/// 读该账号的角色列表，按 (root, main_action) 组包发下去。
///
/// 登录成功回 (1,2) TURNSELECT，建角/删角/选角重发回 (2,1) SELECT —— 两者
/// body 完全一致，只有头两个 WORD 不同（参考 SrcLogin/LoginServer/LoginUser.cpp:586
/// 的 wMainMsg 参数）。客户端 CSelectActorClientLinkSink::OnRecv 只处理 root=2，
/// 建角后若还回 (1,2)，它会当成登录包丢掉并无限重发建角请求。
pub(crate) fn send_actor_list(
    connection: &mut Connection,
    peer: &str,
    user_id: Option<i32>,
    state: &Arc<AppState>,
    root: u16,
    main_action: u16,
) -> io::Result<()> {
    let Some(user_id) = user_id else {
        println!("[{peer}]   还没登录就想拿角色列表，忽略");
        return Ok(());
    };

    // 锁只包住查库，组装和发送都在锁外。
    let records = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let briefs = actor::list_brief(&database, user_id)
            .map_err(|error| io::Error::other(format!("查角色列表失败: {error}")))?;
        briefs
            .iter()
            .map(|brief| {
                let mut record =
                    ActorRecord::from_brief(brief, &state.scene_host, state.scene_port);
                // 登录页的角色预览靠这 32 个 u32 拼模型。数据库里的 AppearRes 只有
                // 88 字节（22 个 u32）而且建号时根本没填，所以每次按当前装备实时算；
                // 进游戏之后的外观走 CLEAN_SHOW（另一条路），不依赖这里。
                let goods =
                    hx2_db::goods::load_all(&database, brief.lActorID).unwrap_or_default();
                record.appearance = appearance_from_equipment(&goods, &state.config, record.sex);
                record
            })
            .collect::<Vec<_>>()
    };

    let body = encode_actor_list(root, main_action, user_id as u32, &records, TURN_SELECT_NOTICE)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("组角色列表失败: {error:?}")))?;
    connection.send(&body)?;
    println!(
        "[{peer}] → ({root},{main_action}) 角色列表 user_id={user_id} 角色数={} 场景服={}:{}",
        records.len(),
        state.scene_host,
        state.scene_port
    );
    for record in &records {
        let worn = record
            .appearance
            .iter()
            .enumerate()
            .filter(|(_, model)| **model > 0)
            .map(|(slot, model)| format!("{slot}={model}"))
            .collect::<Vec<_>>()
            .join(" ");
        println!(
            "[{peer}]     角色 id={} name={:?} 等级={} 性别={} 脸={} 职业={} 外观[{}]",
            record.actor_id,
            String::from_utf8_lossy(&record.name),
            record.level,
            record.sex,
            record.face,
            record.profession,
            if worn.is_empty() { "裸".to_string() } else { worn }
        );
    }
    Ok(())
}

pub(crate) fn handle_select(  // 客户端选中一个角色（(2,1) SELECT）。body 里带角色 id，我们回 JUMP_START。
    connection: &mut Connection,
    peer: &str,
    user_id: Option<i32>,
    body: &[u8],
    state: &Arc<AppState>,
) -> io::Result<()> {
    let Some(user_id) = user_id else {
        println!("[{peer}]   未登录就选角，忽略");
        return Ok(());
    };

    let actor_id = read_u32(body, 0).unwrap_or(0);
    println!("[{peer}]   选角请求 actor_id={actor_id}（包体 {} 字节）", body.len());

    // 选中的角色必须属于这个账号，否则回错误让客户端重画列表。
    let owns_actor = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        actor::list_brief(&database, user_id)
            .map_err(|error| io::Error::other(format!("查角色列表失败: {error}")))?
            .iter()
            .any(|brief| brief.lActorID as u32 == actor_id)
    };
    if !owns_actor {
        println!("[{peer}]   actor_id={actor_id} 不属于 user_id={user_id}，重发列表");
        return send_actor_list(
            connection,
            peer,
            Some(user_id),
            state,
            CMD_ROOT_SELECTACTOR,
            SELECTACTOR_SC_SELECT,
        );
    }

    send_turn_run(connection, peer, user_id)
}

pub(crate) fn handle_turn_run_with_log(  // (2,7) 请求进游戏：打一行日志再走 JUMP_START。
    connection: &mut Connection,
    peer: &str,
    user_id: Option<i32>,
    request_len: usize,
) -> io::Result<()> {
    println!(
        "[{peer}]   客户端请求进游戏（(2,7) 包体 {request_len} 字节），回 JUMP_START"
    );
    handle_turn_run(connection, peer, user_id)
}

pub(crate) fn handle_turn_run(  // (2,2) TURNRUN 也当作「进入游戏」处理。
    connection: &mut Connection,
    peer: &str,
    user_id: Option<i32>,
) -> io::Result<()> {
    let Some(user_id) = user_id else {
        println!("[{peer}]   进游戏请求在登录之前到达，忽略");
        return Ok(());
    };
    send_turn_run(connection, peer, user_id)
}

/// 发 (2,7) JUMP_START：lReturn(4) + lUserID(4) + ValidationCode[4](16) = 24 字节。
///
/// 客户端 sub_10015BF0 case 7 要求 nLen == 24 且第一个 DWORD == 1，
/// 然后把 body+8 起的 16 字节当验证码存起来，接着就去连场景服。
pub(crate) fn send_turn_run(connection: &mut Connection, peer: &str, user_id: i32) -> io::Result<()> {
    let mut body = Vec::with_capacity(4 + 24);
    body.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
    body.extend_from_slice(&SELECTACTOR_SC_JUMP_START.to_le_bytes());
    body.extend_from_slice(&1u32.to_le_bytes()); // lReturn = 1 成功
    body.extend_from_slice(&(user_id as u32).to_le_bytes());
    // 场景服现在不校验验证码，先全 0；将来要校验时这里换成随机数并按 user_id 记下。
    body.extend_from_slice(&[0u8; 16]);
    connection.send(&body)?;
    println!("[{peer}] → (2,7) JUMP_START user_id={user_id}，客户端该去连场景服了");
    Ok(())
}

/// 建角默认头像索引（450 字节记录的 +0x2C）。
///
/// version.1 的建角包只有性别和职业两个字段（40 字节），没有头像选择，
/// 但客户端选角界面会拿 +0x2C 当头像索引去画头像。默认值取该职业性别
/// 合法的第一个索引，数据来自 Scp/ActorHeadRes 的 lOccupation,lSex,Index 三列：
///   战士 男 21..24 / 女 1..4     法师 男 29..32 / 女 9..12
pub(crate) fn default_face_index(career: u32, sex: u8) -> u8 {  //   幻师 男 17..20 / 女 13..16   暗巫 男 25..28 / 女 5..8
    match (career, sex) {
        (1, 1) => 21,
        (1, 2) => 1,
        (2, 1) => 29,
        (2, 2) => 9,
        (3, 1) => 17,
        (3, 2) => 13,
        (4, 1) => 25,
        (4, 2) => 5,
        _ => 21,
    }
}

/// (2,3) CREATEACTOR：建号。返回一句人读的结果描述，交给调用方打日志。
///
/// **包体不是参考源码的 142 字节 SSActorCreateContext。** version.1 客户端把它砍成
/// 固定 40 字节，布局由 Controller.dll 组包函数 0x10001830 的反汇编坐实：
///
///   +0x00  char szName[32]   0x1003EA80 是 MSVC strcpy_s(dst, 32, src)，只写到
///                            名字的 NUL 为止，之后 32 字节内是**栈残留**，不是 0 填充
///   +0x20  u32  lSex         1 = 男 / 2 = 女（组包时 a1 偶数→1、奇数→2）
///   +0x24  u32  lCareer      职业表 {1,2,4,3}[a1/2]，客户端查完表才填进来
///
/// 组包末尾是 `push 0x28; push buf; push 3; call 0x10015A50` —— 40 字节 body、
/// main=3，整包 = [u16 root=2][u16 main=3][40 字节]，与服务端实测完全一致。
/// 外观（AppearRes/OtherBuff）不在这里发，是进场景后由服务端下发。
/// 新角色的初始物品：3 件 1 级装备 + 50 份 1 级红药 + 50 份 1 级蓝药。
///
/// 装备取自 `server/data/Scp/Equipment.cse` 里唯一一组「使用等级 = 0」的新手装
/// （4 个职业各 3 件，`物品ID` 连续、`可装备位置1` 分别是 2 衣服 / 3 裙 / 7 武器）：
///   战士 1900 皮褂 / 1901 皮裙 / 1902 石刀
///   法师 1903 麻衫 / 1904 麻裙 / 1905 禾杖
///   幻师 1906 竹襟 / 1907 竹裙 / 1908 苦木锤
///   暗巫 1909 葛衣 / 1910 葛裙 / 1911 原木剑
/// 药品取自 `Medicament.cse`：2000 续命丹（回血，`使用等级` = 0）、
/// 2010 凝神液（回内力，`使用等级` = 0）。
///
/// 装备进容器 1（selector 1060 的 dwID），药品进容器 2（selector 1061 的 dwID）——
///
/// 两个容器由客户端 `CHeroPart_Equip::Create` / `CHeroPart_Bag::Create` 各自
/// `CreateContainer` 建出来，`nMaxSize` 分别是 16 和 36（`ThingClient!0x1001D3A6` /
/// `0x1001E90B`），容器 1 根本没有 20 号之后的位置。之前把药品塞进容器 1 的 20/21，
/// 客户端按 36 格建背包时找不到这些行，表现就是「背包空、装备栏也没药」。
pub(crate) fn starter_goods(profession: u32) -> [(u8, u8, i32, i32); 5] {
    let (cloth, skirt, weapon) = match profession {
        2 => (1903, 1904, 1905),
        3 => (1906, 1907, 1908),
        4 => (1909, 1910, 1911),
        _ => (1900, 1901, 1902),
    };
    let equip = CONTAINER_EQUIPMENT as u8;
    let bag = CONTAINER_INVENTORY as u8;
    [
        (equip, 2, cloth, 1),
        (equip, 3, skirt, 1),
        (equip, 7, weapon, 1),
        (bag, 0, 2000, 50),
        (bag, 1, 2010, 50),
    ]
}

/// 把初始物品写进 goods 表。重复调用安全（主键是 actor+容器+格子，先删该格再插）。
///
/// 走 `hx2-db` 的 DAO 而不是手拼 SQL：写库的列集合必须和 `load_all` 读的
/// 列集合是同一份契约，手拼 SQL 少一列就会出现「存进去的东西读出来是 0」。
pub(crate) fn grant_starter_goods(database: &mut Database, actor_id: i32, profession: u32) {
    for (container_id, place, goods_id, num) in starter_goods(profession) {
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = goods_id;
        record.lContainerID = container_id;
        record.lPlace = place;
        record.lNum = num as i16;
        // 新手装按 1000/1000 满耐久发，和原实现的硬编码一致。
        record.lCurEndure = 1000;
        record.lCurMaxEndure = 1000;
        let written = hx2_db::goods::delete_slot(database, actor_id, container_id, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("初始物品写库失败 actor={actor_id} goods={goods_id}: {error}");
        }
    }
}

/// 调试号的初始等级。装备最顶一档要求 112~119 级，120 通吃。
pub(crate) const DEBUG_ACCOUNT_LEVEL: u8 = 120;

/// 调试号的满级装备：各职业 112~119 级那一档，位置按 `可装备位置1` 写死。
///
/// 只服务联调（面板 / 词条 / tooltip 验证），正式上线前连同比名判断一起删掉。
/// 四套的名字前缀：战士「战神蚀日」/ 法师「无极天火」/ 幻师「凌波翠羽」/ 暗巫「蛊毒修罗」。
/// 盾（kind 18）只有战士有 119 级的那一件，其余职业不加。
pub(crate) fn debug_equipment(career: u32) -> Vec<(u8, i32)> {
    let (helmet, shoulder, armor, leg, belt, cloak, bracer, shoe, weapon) = match career {
        2 => (310, 340, 400, 490, 430, 370, 460, 520, 1257),
        3 => (610, 640, 700, 790, 730, 670, 760, 820, 1307),
        4 => (910, 940, 1000, 1090, 1030, 970, 1060, 1120, 1357),
        _ => (11, 40, 100, 190, 130, 70, 160, 220, 1207),
    };
    let mut slots = vec![
        (0u8, helmet),
        (1, shoulder),
        (2, armor),
        (3, leg),
        (6, 1827),   // 六芒，通用戒指（kind 6，位置 6/9）
        (7, weapon),
        (11, shoe),
        (12, bracer),
        (13, belt),
        (14, cloak),
        (15, 1856),  // 无涯，通用项链（kind 11，位置 15）
    ];
    if career == 1 {
        slots.push((8, 247));  // 金刚，唯一 119 级盾。
    }
    slots
}

/// 调试装备的精炼等级打包字节：低 2 位凹槽数（3）、高 6 位升级次数（7）⇒ `(7 << 2) | 3`。
///
/// 服务端下发时取 `OssEquip::update_count()`（即右移 2 位）填到 body 0x0C，客户端靠它画 `+7`。
pub(crate) const DEBUG_EQUIP_SMELT_LEVEL: u8 = (7 << 2) | 3;

/// 9 条词条落在制造 0~2 / 升级 3~4 / 精炼 6 / 宝石 7~9。
///
/// 空出 5 与 10~12：槽 5 是空槽（客户端不画精炼词条），客户端只读前 10 槽，
/// 卡片槽另有语义。规则见玩家 2026-11-25 的四条装备形态。
const DEBUG_EFFECT_SLOTS: [usize; 9] = [0, 1, 2, 3, 4, 6, 7, 8, 9];

/// 防具的词条模板：物防+5% / 力量+14 / 生命上限+5% / 法防+5% / 敏捷+14 /
/// 受伤-1% / 生命上限+99 ×3（对应 .planning/2026-11-23-actor-props/affix-verify-design.md 的模板 A）。
/// 百分比统一按 affix.rs 的 PERCENT_CAP 最高档 5%，不用效果表里的 +10% 档。
const DEBUG_ARMOUR_EFFECTS: [u16; 9] = [2523, 123, 4319, 2723, 523, 4745, 4210, 4210, 4210];

/// 武器与首饰的词条模板：物攻+5% / 最大物攻+36 / 物攻+32 / 敏捷+14 / 力量+14 /
/// 致命+1% / 物攻+24 ×3（同一文档的模板 B）。物攻百分比上限 5%，故用 921 不用 922。
const DEBUG_OFFENSE_EFFECTS: [u16; 9] = [921, 821, 623, 523, 123, 4901, 619, 619, 619];

/// 按装备种类挑词条模板：戒指 6 / 项链 11 / 刀 12 / 斧 15 / 武魂 19 走武器首饰那套，其余走防具。
fn debug_effect_template(kind: u8) -> [u16; 9] {
    match kind {
        6 | 11 | 12 | 15 | 19 => DEBUG_OFFENSE_EFFECTS,
        _ => DEBUG_ARMOUR_EFFECTS,
    }
}

/// 把调试装备写进装备栏。
///
/// 每件都写成 **+7 + 已绑定字样 + 9 条词条**，一次建号即可同时验证名字后缀 `+7`、
/// 详情页词条、以及面板数值。耐久按表里的 `最大耐久上限` 填满，避免一进游戏就报耐久。
fn grant_debug_goods(database: &mut Database, actor_id: i32, career: u32, config: &Config) {
    for (place, goods_id) in debug_equipment(career) {
        let equip = config.goods.get(goods_id).and_then(|prop| prop.equip.as_ref());
        let max_endure = equip
            .map(|equip| equip.durability_max.clamp(1, i32::from(i16::MAX)) as i16)
            .unwrap_or(1000);
        let effects = debug_effect_template(equip.map(|equip| equip.kind).unwrap_or(0));
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = goods_id;
        record.lContainerID = CONTAINER_EQUIPMENT as u8;
        record.lPlace = place;
        record.lNum = 1;
        record.lCurEndure = max_endure;
        record.lCurMaxEndure = max_endure;
        record.lSmeltLevel = DEBUG_EQUIP_SMELT_LEVEL;
        record.lFlag |= hx2_proto::goods::OSS_FLAG_IDENTIFY;
        // EffectBuf 每槽小端 2 字节，与 `OssEquip::set_effect` 同一编法。
        let mut buffer = [0u8; 26];
        for (index, effect_id) in effects.iter().enumerate() {
            let slot = DEBUG_EFFECT_SLOTS[index];
            buffer[slot * 2] = (effect_id & 0xFF) as u8;
            buffer[slot * 2 + 1] = (effect_id >> 8) as u8;
        }
        record.EffectBuf = buffer;
        let written = hx2_db::goods::delete_slot(database, actor_id, CONTAINER_EQUIPMENT as u8, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("调试装备写库失败 actor={actor_id} goods={goods_id}: {error}");
        }
    }
}

/// 词条测试装备：同一款项链造 9 个实例，词条数 1~9 递增（第 N 件 = 前 N 条）。
///
/// 放背包 20~28 格（0/1 被新手药占着）。逐件换穿就能一眼看出「多一条词条面板涨多少」，
/// 比一次穿满好定位。效果 ID 用联调已验证过的那 9 条（.planning/2026-11-23-actor-props/
/// affix-verify-design.md 的模板 A）。
///
/// 槽位避开精炼隐藏槽 5~6：装备没打鉴定标志时 gear_affix_sum 会把那个槽整条跳过，
/// 词条放那里等于没放。
fn grant_affix_test_goods(database: &mut Database, actor_id: i32, config: &Config) {
    const TEST_GOODS_ID: i32 = 1856; // 无涯，通用项链（可装备位置 15）
    const TEST_FIRST_PLACE: u8 = 20;
    const TEST_SLOTS: [usize; 9] = [0, 1, 2, 3, 4, 7, 8, 9, 10];
    const TEST_EFFECTS: [u16; 9] = [2523, 123, 4319, 2723, 523, 4745, 4210, 4210, 4210];
    let max_endure = config
        .goods
        .get(TEST_GOODS_ID)
        .and_then(|prop| prop.equip.as_ref())
        .map(|equip| equip.durability_max.clamp(1, i32::from(i16::MAX)) as i16)
        .unwrap_or(1000);
    for count in 1..=9usize {
        let place = TEST_FIRST_PLACE + count as u8 - 1;
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = TEST_GOODS_ID;
        record.lContainerID = CONTAINER_INVENTORY as u8;
        record.lPlace = place;
        record.lNum = 1;
        record.lCurEndure = max_endure;
        record.lCurMaxEndure = max_endure;
        // EffectBuf 每槽小端 2 字节，与 hx2_proto::goods::OssEquip::set_effect 同一编法。
        let mut buffer = [0u8; 26];
        for (index, effect_id) in TEST_EFFECTS.iter().take(count).enumerate() {
            let slot = TEST_SLOTS[index];
            buffer[slot * 2] = (effect_id & 0xFF) as u8;
            buffer[slot * 2 + 1] = (effect_id >> 8) as u8;
        }
        record.EffectBuf = buffer;
        let written = hx2_db::goods::delete_slot(database, actor_id, CONTAINER_INVENTORY as u8, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("词条测试装备写库失败 actor={actor_id} 词条数={count}: {error}");
        }
    }
}

pub(crate) fn handle_create_actor(
    peer: &str,
    user_id: Option<i32>,
    body: &[u8],
    state: &Arc<AppState>,
) -> io::Result<String> {
    const CREATE_ACTOR_BODY_LEN: usize = 40;  // version.1 的建角包体长度，见函数注释。
    const CREATE_ACTOR_NAME_LEN: usize = 32;  // 名字字段长度（含 NUL）。

    let Some(user_id) = user_id else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "未登录"));
    };
    if body.len() != CREATE_ACTOR_BODY_LEN {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("建号包长度 {} 字节，version.1 客户端固定 40", body.len()),
        ));
    }

    let name = crate::session::infra::read_c_string(body, 0, CREATE_ACTOR_NAME_LEN);
    if name.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "建号包没有名字"));
    }
    let sex_code = read_u32(body, CREATE_ACTOR_NAME_LEN).unwrap_or(1);
    let career = read_u32(body, CREATE_ACTOR_NAME_LEN + 4).unwrap_or(1);
    // **存客户端编码 1 男 / 2 女，不要再转成 0/1。**
    // 下发给选角界面的 450 字节记录 +0x24 直接用 lSex，客户端建预览模型时
    // 会拿它 +0x0C 去查模型表；存 0/1 就会查到 0x0C/0x0D 两个不存在的槽位，
    // 表现就是「角色列表能显示名字和等级，但角色模型不对」。
    let sex = if sex_code == 2 { 2u8 } else { 1u8 };
    let face = default_face_index(career, sex);
    println!(
        "[{peer}]   建号 name={name:?} sex_code={sex_code} career={career}（包体 {} 字节）",
        body.len()
    );

    let mut database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;

    // 同名重复按幂等处理：客户端没收到正确应答时会重发同一个包，报错只会让它
    // 继续重发（旧实现撞 UNIQUE 约束后连接被关，表现就是卡在创建角色界面）。
    if actor::name_exists(&database, &name)
        .map_err(|error| io::Error::other(format!("查角色名失败: {error}")))?
    {
        return Ok(format!("角色名 {name:?} 已存在，按幂等处理"));
    }

    let existing = actor::count_by_user(&database, user_id)
        .map_err(|error| io::Error::other(format!("查角色数失败: {error}")))?;
    if existing >= 3 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "角色已满 3 个"));
    }

    let actor_id = actor::next_actor_id(&database)
        .map_err(|error| io::Error::other(format!("分配角色 id 失败: {error}")))?;
    // 出生点固定为「北郡一」：mapinfor 里 `Object 北郡一 { mapid = 8; mapsizetile = 251,380;
    // staticrelivepoint = 8, 175, 337 }` —— 前两个数是 staticrelivepoint 自己的 mapid 与坐标。
    // 之前用 1 号图（断壁谷）的复活点 (150,285)，新角色出生在断壁谷、周围一只怪都没有。
    const NEW_ACTOR_MAP_ID: i16 = 8;
    const NEW_ACTOR_X: i16 = 175;
    const NEW_ACTOR_Y: i16 = 337;
    let mut record = actor::new_actor(
        user_id,
        actor_id,
        &name,
        sex,
        NEW_ACTOR_MAP_ID,
        NEW_ACTOR_X,
        NEW_ACTOR_Y,
    );
    // 联调建角规则（用户 2026-12-15 定）：
    // - GMA + 任意后缀：保持满级全装联调号（120 级 + 顶级装备 + 词条测试项链）；
    // - GM + 01..120（纯数字，范围 1..=120）：普通新号但初始等级设为对应数字；
    // - 其余角色名：普通 1 级新号。
    let (initial_level, is_full_debug_account) = parse_gm_create_mode(&name);
    record.lCampID = career as u8;
    record.lFaceID = face;
    record.lHairStyle = 0;
    record.lExploitLevel = initial_level;
    actor::save(&database, &record)
        .map_err(|error| io::Error::other(format!("存角色失败: {error}")))?;
    // 新角色的初始物品（3 件 1 级装备 + 50 红 + 50 蓝）。
    grant_starter_goods(&mut database, actor_id, career);
    if is_full_debug_account {
        grant_debug_goods(&mut database, actor_id, career, &state.config);
        grant_affix_test_goods(&mut database, actor_id, &state.config);
        println!(
            "[{peer}]   ★ 调试号 {name:?}：等级 {initial_level} + {} 件顶级装备 + 背包 20~28 格放了 1~9 条词条的测试项链",
            debug_equipment(career).len()
        );
    } else if initial_level > 1 {
        println!("[{peer}]   ★ 指定等级测试号 {name:?}：初始等级 {initial_level}");
    }
    // 建角按最终面板写满血满蓝。new_actor 写的是硬编码 100，120 级调试号
    // 顶着 19163 上限却只有 100 血（2026-11-24 用户报的就是这个）。
    //
    // **必须先放开 database 锁再算面板**：`panel_hp_mp_max` → `player_panel`
    // 内部自己会 `state.database.lock()`，而 std 的 Mutex 不可重入 ——
    // 同一线程重复加锁会永久死锁，随后所有登录/建号/查库全部卡住。
    // 2026-11-24 用户报「创建不了角色、也登录不了」就是这条。
    drop(database);
    if let Some((hp_max, mp_max)) = crate::session::domain::actor::panel::panel_hp_mp_max(state, i64::from(actor_id)) {
        record.lCurHP = hp_max.min(i32::from(u16::MAX)) as u16;
        record.lCurPW = mp_max.min(i32::from(u16::MAX)) as u16;
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        if let Err(error) = actor::save(&database, &record) {
            println!("[{peer}]   建角满血写库失败: {error:?}");
        }
    }
    Ok(format!(
        "建号成功 actor_id={actor_id} sex={sex} career={career} 等级={initial_level} 全装调试号={is_full_debug_account}"
    ))
}

/// 解析建角名的 GM 调试规则，返回 `(初始等级, 是否发放满级全装)`。
pub(crate) fn parse_gm_create_mode(name: &str) -> (u8, bool) {
    let upper = name.to_ascii_uppercase();
    if upper.starts_with("GMA") {
        return (DEBUG_ACCOUNT_LEVEL, true);
    }
    if let Some(rest) = upper.strip_prefix("GM") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(level) = rest.parse::<u16>() {
                if (1..=120).contains(&level) {
                    return (level as u8, false);
                }
            }
        }
    }
    (1, false)
}

pub(crate) fn handle_delete_actor(  // (2,4) DELETEACTOR：body 前 4 字节是角色 id。
    peer: &str,
    user_id: Option<i32>,
    body: &[u8],
    state: &Arc<AppState>,
) -> io::Result<()> {
    let Some(user_id) = user_id else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "未登录"));
    };
    let actor_id = read_u32(body, 0).unwrap_or(0) as i32;
    if actor_id == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "删号包没有角色 id"));
    }

    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let briefs = actor::list_brief(&database, user_id)
        .map_err(|error| io::Error::other(format!("查角色列表失败: {error}")))?;
    if !briefs.iter().any(|brief| brief.lActorID == actor_id) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "角色不属于该账号"));
    }
    let removed = actor::delete(&database, actor_id)
        .map_err(|error| io::Error::other(format!("删角色失败: {error}")))?;
    println!("[{peer}]   删号 actor_id={actor_id} 删除行数={removed}");
    Ok(())
}

