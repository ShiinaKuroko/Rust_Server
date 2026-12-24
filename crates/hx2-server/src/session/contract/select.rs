//! 选角服：角色列表、选角、建角、删角、外观拼装。

use std::io;
use std::sync::Arc;

use crate::session::domain::actor::starter::{
    debug_equipment, default_face_index, grant_affix_test_goods, grant_debug_goods,
    grant_starter_goods, parse_gm_create_mode, NEW_ACTOR_MAP_ID, NEW_ACTOR_X, NEW_ACTOR_Y,
};
use crate::session::domain::item::CONTAINER_EQUIPMENT;
use crate::session::infra::read_u32;
use crate::session::{
    actor, encode_actor_list, ActorRecord, AppState, Config, Connection, SGoodsGet_GetSet,
    APPEARANCE_PARTS, CMD_ROOT_SELECTACTOR, SELECTACTOR_SC_JUMP_START, SELECTACTOR_SC_SELECT,
    TURN_SELECT_NOTICE,
};

/// 按装备栏算出选角界面 32 个外观模型 ID（+0x3C 起 32 个 u32，下标为部件 ID，值为外形 ID）。
///
/// 性别按客户端编码：1 男 / 2 女。
pub(crate) fn appearance_from_equipment(
    rows: &[SGoodsGet_GetSet],
    config: &Config,
    sex: u32,
) -> [u32; APPEARANCE_PARTS] {
    const SEX_FEMALE: u32 = 2;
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
        if model > 0 {
            appearance[equip.part_id as usize] = model as u32;
        }
    }
    appearance
}

/// 读取账号角色列表并按 `(root, main_action)` 组包下发（登录回 `(1,2)`，建/删/选重发回 `(2,1)`）。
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
                let goods =
                    hx2_db::goods::load_all(&database, brief.lActorID).unwrap_or_default();
                record.appearance = appearance_from_equipment(&goods, &state.config, record.sex);
                record
            })
            .collect::<Vec<_>>()
    };

    let body = encode_actor_list(root, main_action, user_id as u32, &records, TURN_SELECT_NOTICE)
        .map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("组角色列表失败: {error:?}"),
            )
        })?;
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
            if worn.is_empty() {
                "裸".to_string()
            } else {
                worn
            }
        );
    }
    Ok(())
}

/// 处理 `(2,1) SELECT` 选角请求：校验归属后发 `JUMP_START`。
pub(crate) fn handle_select(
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
    println!(
        "[{peer}]   选角请求 actor_id={actor_id}（包体 {} 字节）",
        body.len()
    );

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

pub(crate) fn handle_turn_run_with_log(
    connection: &mut Connection,
    peer: &str,
    user_id: Option<i32>,
    request_len: usize,
) -> io::Result<()> {
    println!("[{peer}]   客户端请求进游戏（(2,7) 包体 {request_len} 字节），回 JUMP_START");
    handle_turn_run(connection, peer, user_id)
}

pub(crate) fn handle_turn_run(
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

/// 发 `(2,7) JUMP_START`：24B = `lReturn(4) + lUserID(4) + ValidationCode[4](16)`（`sub_10015BF0 case 7`）。
pub(crate) fn send_turn_run(
    connection: &mut Connection,
    peer: &str,
    user_id: i32,
) -> io::Result<()> {
    let mut body = Vec::with_capacity(4 + 24);
    body.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
    body.extend_from_slice(&SELECTACTOR_SC_JUMP_START.to_le_bytes());
    body.extend_from_slice(&1u32.to_le_bytes());
    body.extend_from_slice(&(user_id as u32).to_le_bytes());
    body.extend_from_slice(&[0u8; 16]);
    connection.send(&body)?;
    println!("[{peer}] → (2,7) JUMP_START user_id={user_id}，客户端该去连场景服了");
    Ok(())
}

/// 处理 `(2,3) CREATEACTOR`：version.1 固定 40B（`Controller.dll 0x10001830`）。
///
/// 布局：`+0x00 char szName[32]`、`+0x20 u32 lSex(1男/2女)`、`+0x24 u32 lCareer`。
pub(crate) fn handle_create_actor(
    peer: &str,
    user_id: Option<i32>,
    body: &[u8],
    state: &Arc<AppState>,
) -> io::Result<String> {
    const CREATE_ACTOR_BODY_LEN: usize = 40;
    const CREATE_ACTOR_NAME_LEN: usize = 32;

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
    // 保留客户端性别编码 1 男 / 2 女（选角预览 450B 记录 +0x24 直接用）。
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
    let mut record = actor::new_actor(
        user_id,
        actor_id,
        &name,
        sex,
        NEW_ACTOR_MAP_ID,
        NEW_ACTOR_X,
        NEW_ACTOR_Y,
    );
    let (initial_level, is_full_debug_account) = parse_gm_create_mode(&name);
    record.lCampID = career as u8;
    record.lFaceID = face;
    record.lHairStyle = 0;
    record.lExploitLevel = initial_level;
    actor::save(&database, &record)
        .map_err(|error| io::Error::other(format!("存角色失败: {error}")))?;
    grant_starter_goods(&mut database, actor_id, career);
    crate::session::domain::skill::grant_starter_skill(&database, actor_id, career);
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
    // 先释放 database 锁再调 panel_hp_mp_max，避免 std::sync::Mutex 同线程重入死锁。
    drop(database);
    if let Some((hp_max, mp_max)) =
        crate::session::domain::actor::panel::panel_hp_mp_max(state, i64::from(actor_id))
    {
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

/// 处理 `(2,4) DELETEACTOR`：body 前 4 字节为角色 id。
pub(crate) fn handle_delete_actor(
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
