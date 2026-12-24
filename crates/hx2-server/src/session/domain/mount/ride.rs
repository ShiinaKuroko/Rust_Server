use super::*;

/// 上骑：按「职业 + 等级」选外观组，发三条动作，记内存态。
///
/// 返回新的骑乘状态。config.horse 为空（Horse.cse 缺失）时直接报错 ——
/// 宁可不上骑，也不要下发一个客户端查不到的外观组。
pub(crate) fn ride_up(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    thing_id: ThingId,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<RidingState> {
    if state.config.horse.is_empty() {
        return Err(io::Error::other("Horse.cse 未加载，骑乘系统关闭"));
    }

    // 吹笛前先确认「已经拥有骑乘灵兽」——灵笛 14026 的物品说明写死了这个前提：
    // 「右键点击，吹响灵笛来召唤骑乘灵兽 / 在已经拥有骑乘灵兽的情况下才能成功召唤」。
    let (mount, ride_skill_exp) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let m = hx2_db::mount::load(&database, actor_id as i32)
            .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?;
        let rse = hx2_db::mount::load_ride_skill_exp(&database, actor_id as i32)
            .unwrap_or(0);
        (m, rse)
    };
    let Some(mount) = mount else {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "你还没有骑乘灵兽，先用灵珠解封一只。",
        )?;
        return Err(io::Error::other("玩家还没有坐骑"));
    };
    // 饥饿度（0 饱腹 / 100 饿昏）：>= 90 拒绝召唤，>= 100 连召唤都不许，只能先喂。
    if mount.hunger >= MOUNT_HUNGER_MAX {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "当前无法进行召唤，坐骑饥饿度 {}/{MOUNT_HUNGER_MAX}",
                mount.hunger
            ),
        )?;
        return Err(io::Error::other("坐骑饥饿度已满"));
    }
    if mount.hunger >= MOUNT_HUNGER_REFUSE_SUMMON {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "当前无法进行召唤，坐骑饥饿度 {}/{MOUNT_HUNGER_MAX}",
                mount.hunger
            ),
        )?;
        return Err(io::Error::other("坐骑饥饿度太高"));
    }

    let (occupation, level) = character_occupation_level(state, actor_id)?;
    // 坐骑外观按灵珠类别区分：神灵珠（14031..=14050）用带装饰的高级外观组 9..12，
    // 普通骑灵珠（14051..=14150）用基础外观组 1..4。
    let occ_index = occupation.clamp(1, 4) - 1;
    let is_god_orb = (14031..=14050).contains(&mount.orb_template);
    let appearance_group = if is_god_orb { 9 + occ_index } else { 1 + occ_index };
    if !(1..=RIDE_GROUP_MAX).contains(&appearance_group) {
        return Err(io::Error::other(format!(
            "外观组 {appearance_group} 越界（客户端只认 1..{RIDE_GROUP_MAX}）"
        )));
    }
    // version.1 下坐骑 ID 与外观组同值，见 RidingState 的文档。
    let ride_id = appearance_group;
    let uid = thing_id.0;

    // ① 0x1060 把客户端内部的「当前骑乘」清 0。
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_clear_action(uid, &mut packet)
        .map_err(|error| io::Error::other(format!("下骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    // ①.5 客户端 CActorPart_Ride 构造时 part1_slot/part2_slot 均为 0，首次上骑前发
    // 0x1060 会触发 ChangeModule(0, 0) 把 slot 0（头饰/头盔）清零。
    // 在 0x1061/0x105F 挂坐骑之前重发一次 CLEAN_SHOW，立刻还原全套装备外观与染色。
    crate::session::domain::item::send_clean_show(state, peer, actor_id as i32, uid, writer)?;

    // ② 0x1061 建表：下发当前角色该骑的这一条，current 写当前坐骑 ID。
    //
    // `current` 不能留 0：客户端 0x1061 处理器把它存进 this+0x14 当「当前骑乘」
    // （msg_route 里 4193 的记录），右下角骑灵图像 / 骑灵菜单都按这个值判断「有没有骑」。
    // 而「旧 cur==0 且新 cur!=0 自动上骑」这条路径也正好被 ① 的 0x1060 触发，
    // 所以 ③ 的 0x105F 只是兜底，不冲突。
    let mut packet = [0u8; 64];
    let length =
        wire::encode_ride_table_action(uid, ride_id, &[(ride_id, appearance_group)], &mut packet)
            .map_err(|error| io::Error::other(format!("骑乘配置表编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    // ③ 0x105F 真正上骑。body 严格 8 字节，长度不对客户端整包丢弃。
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_mount_action(uid, ride_id, appearance_group, &mut packet)
        .map_err(|error| io::Error::other(format!("上骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    let now_ms = crate::session::domain::actor::runtime::now_ms();
    let riding = RidingState {
        ride_id,
        appearance_group,
        actor_id: actor_id as i32,
        // 起点交给世界 tick 用**它自己的时钟**填，理由见 RidingState::started_ms。
        started_ms: None,
        processed_ms: 0,
        hunger_units: 0,
        // 亲密度跨上下马累计：把上次没凑满 5 分钟的零头接过来继续攒。
        // 饥饿度不接 —— 它只算本次骑乘，下马清零（用户 2026-12-13 定）。
        intimacy_ms: mount.riding_ms,
    };
    world_state.mount.riding.insert(uid, riding);

    // ④ 挂两条状态：客户端右下角的骑灵图像靠 1465，移动速度档靠 1456。
    //    不发的话骑上了也看不见图标、点不出「喂养骑灵」菜单。
    let speed_status_level = effective_ride_speed_status_level(&mount, ride_skill_exp);
    let mount_status = build_ride_status(RIDE_STATUS_GROUP_ID, 1, "骑马状态", now_ms);
    let speed_status = build_ride_status(
        RIDE_SPEED_STATUS_GROUP_ID,
        speed_status_level,
        "乘骑变速",
        now_ms,
    );
    for status in [&mount_status, &speed_status] {
        crate::session::domain::status::send_status(
            writer,
            actor_id as i32,
            status,
            now_ms,
            crate::session::domain::status::STATUS_ADD,
        )?;
    }
    let list = world_state.status.lists.entry(uid).or_default();
    list.retain(|existing| !is_ride_status(existing.group_id));
    list.push(mount_status);
    list.push(speed_status);
    // 同步服务端实体移速档并通过 0x1035 刷新客户端属性 40（移速等级），
    // 只刷属性 40 不发 0x102C，避免顶掉坐骑模型的同时让客户端本地跑速与标记速度一致。
    let world_speed_level = world_speed_level_for_ride(speed_status_level);
    if let Err(error) = world_state.world.set_speed_level(thing_id, world_speed_level) {
        println!("[{peer}]   骑乘提速失败: {error:?}");
    }
    if let Err(error) = crate::session::domain::actor::send_brush_prop(
        writer,
        actor_id as i32,
        40,
        u32::from(world_speed_level),
    ) {
        println!("[{peer}]   下发骑乘移速等级(40={world_speed_level})失败: {error:?}");
    }
    println!(
        "[{peer}]   上骑：职业={occupation} 等级={level} 外观组={appearance_group} 状态档={speed_status_level}({}%) 实体移速档={world_speed_level}",
        ride_speed_percent(speed_status_level)
    );

    // ⑤ 饥饿度 +MOUNT_SUMMON_HUNGER_GAIN（当前 5）并落库。
    //    饥饿度是坐骑属性（actor_mounts.hunger），不是角色属性。
    let hunger_before = mount.hunger;
    let mut record = mount;
    record.hunger = (record.hunger + MOUNT_SUMMON_HUNGER_GAIN).min(MOUNT_HUNGER_MAX);
    {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount::save(&database, actor_id as i32, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
    }

    // ⑤.1 饥饿度推送（用户 m39637）：跨过一半提醒一次，跨过「不能召唤」线再提醒一次。
    //
    // 剩下的推进由 `tick_riding` 负责（骑乘中每满 5 分钟 +1），
    // 两条路径共用同一组阈值常量，口径不会分叉。
    if hunger_before < MOUNT_HUNGER_HALF && record.hunger >= MOUNT_HUNGER_HALF {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵饥饿度 {}/{MOUNT_HUNGER_MAX}，达到 {} 后无法召唤",
                record.hunger, MOUNT_HUNGER_REFUSE_SUMMON
            ),
        )?;
    } else if record.hunger >= MOUNT_HUNGER_REFUSE_SUMMON {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵饥饿度 {}/{MOUNT_HUNGER_MAX}，当前无法召唤，需先喂食",
                record.hunger
            ),
        )?;
    }

    // ⑥ 右侧兽头图标：召唤成功就把它挂到卷轴栏，点一下回 `ride` 开面板。
    let high_grade = (14031..=14050).contains(&record.orb_template);
    let icon_id = mount_icon_id(record.occupation, high_grade);
    crate::session::domain::notice::send_add(
        peer,
        writer,
        uid as u32,
        SCROLL_ID_MOUNT,
        icon_id,
        SCROLL_CALLBACK_MOUNT,
    )?;
    println!(
        "[{peer}]   坐骑图标已下发 icon={icon_id} 饥饿度={}/{}",
        record.hunger, MOUNT_HUNGER_MAX
    );
    Ok(riding)
}

/// 下骑：发 0x1060 清掉客户端状态，再把移动状态刷新回去。
///
/// 不刷新移动状态的话，服务端移速档位还停在骑乘档，客户端会「下马了还在飞」。
pub(crate) fn ride_down(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    thing_id: ThingId,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let uid = thing_id.0;
    // 先摘状态：1465 一撤，客户端右下角的骑灵图像才会消失。
    let now_ms = crate::session::domain::actor::runtime::now_ms();
    if let Some(list) = world_state.status.lists.get_mut(&uid) {
        for status in list
            .iter()
            .filter(|existing| is_ride_status(existing.group_id))
        {
            if status.sent_to_client {
                let _ = crate::session::domain::status::send_status(
                    writer,
                    actor_id as i32,
                    status,
                    now_ms,
                    crate::session::domain::status::STATUS_REMOVE,
                );
            }
        }
        list.retain(|existing| !is_ride_status(existing.group_id));
    }
    // 记下骑的是哪只，0x1061 要用它保留记录条目。
    let previous = world_state.mount.riding.get(&uid).copied();
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_clear_action(uid, &mut packet)
        .map_err(|error| io::Error::other(format!("下骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;
    // 0x1060 只清 vtable[15]，不动 this+0x14（当前骑乘 ID）。不补这一条的话
    // 客户端仍认为「骑着」，右下角骑灵图像不会消失。
    if let Some(riding) = previous {
        let mut packet = [0u8; 64];
        let length = wire::encode_ride_table_action(
            uid,
            0,
            &[(riding.ride_id, riding.appearance_group)],
            &mut packet,
        )
        .map_err(|error| io::Error::other(format!("下骑配置表编码失败: {error:?}")))?;
        send_via(writer, &packet[..length])?;
    }
    // 亲密度零头要跨上下马累计：本次没凑满 5 分钟的部分存回库，下次上马接着攒。
    // 饥饿度不写 —— 它只算本次骑乘，下马即作废（用户 2026-12-13 定）。
    if let Some(riding) = world_state.mount.riding.get(&uid) {
        if let Err(error) = crate::session::domain::mount::persist_intimacy_remainder(
            state,
            riding.actor_id,
            riding.intimacy_ms,
        ) {
            println!("[{peer}]   保存亲密度零头失败: {error}");
        }
    }
    world_state.mount.riding.remove(&uid);

    // 恢复默认跑档（档 4 = 234ms），再把移动状态整体重发一遍。
    if let Err(error) = world_state.world.set_speed_level(thing_id, 4) {
        println!("[{peer}]   下骑恢复移速失败: {error:?}");
    }
    let tile = world_state
        .world
        .current_tile(thing_id)
        .map(|point| (point.x, point.y))
        .unwrap_or((0, 0));
    let mode = world_state
        .runtime.move_modes
        .get(&uid)
        .copied()
        .unwrap_or(WALK_STYLE_RUN);
    send_move_mode(
        world_state,
        state,
        writer,
        peer,
        thing_id,
        Some(actor_id as i32),
        mode,
        tile.0,
        tile.1,
        0,
    )?;
    // 兽头图标跟着下骑一起消失：图标代表「已召唤」，不是「拥有坐骑」。
    crate::session::domain::notice::send_remove(peer, writer, uid as u32, SCROLL_ID_MOUNT)?;
    println!("[{peer}]   下骑：已清空骑乘状态并刷新移动模式 {mode}");
    Ok(())
}

