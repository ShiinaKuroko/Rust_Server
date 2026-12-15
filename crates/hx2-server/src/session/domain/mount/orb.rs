use super::*;

/// 解封一颗灵珠，成功后立刻上骑。
///
/// 返回 true 表示坐骑已落库、调用方该把灵珠扣掉 1 个；
/// 返回 false 表示没解封（职业不符 / 等级不够 / 已有坐骑），灵珠留着。
///
/// 为什么失败不扣数量：玩家会拿错职业、等级不够就点，扣了等于白扔，
/// 客户端也没有二次确认窗口可以拦住他。
pub(crate) fn unseal_mount(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: u32,
    template_id: i64,
    sealed_skills_tag: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(spec) = parse_orb(template_id) else {
        return Ok(false);
    };
    let (occupation, level) = character_occupation_level(state, actor_id)?;

    // ① 职业必须对得上：灵珠是职业专属的，别的职业用不了。
    if occupation != spec.occupation {
        let text = format!(
            "只有{}才能使用这颗灵珠。",
            occupation_name(spec.occupation)
        );
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &text,
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：职业 {occupation} != {}", spec.occupation);
        return Ok(false);
    }

    // ② 等级门槛。
    if level < spec.need_level {
        let text = format!("需要等级 {} 级以上才能使用这颗灵珠。", spec.need_level);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &text,
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：等级 {level} < {}", spec.need_level);
        return Ok(false);
    }

    // ③ 一个人只能带一只。
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let existing = hx2_db::mount::load(&database, actor_id as i32)
        .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?;
    if existing.is_some() {
        drop(database);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "你已经拥有骑乘灵兽，这颗灵珠不能再用。",
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：已有坐骑");
        return Ok(false);
    }

    let restored_skills = skill::decode_sealed_skills(sealed_skills_tag);
    let record = hx2_db::mount::MountRecord {
        occupation: spec.occupation,
        ride_level: spec.ride_level,
        lifespan: spec.lifespan,
        // 0 = 饱腹、100 = 饿昏（用户 2026-12-12 定稿方向）。刚解封的骑灵是饱的，
        // 之前写 100 等于「刚解封就饿昏」，而 ride.rs 里 hunger >= 90 不允许召唤。
        hunger: 0,
        exp: 0,
        // 封印后解封：亲密度归零，已领悟技能随灵珠保留。
        intimacy: 0,
        intimacy_tier: 0,
        skills: restored_skills,
        unsealed_at: crate::session::domain::actor::runtime::now_ms() as i64,
        orb_template: template_id,
        // 新解封的坐骑没有骑乘累计，亲密度零头从 0 开始。
        riding_ms: 0,
    };
    hx2_db::mount::save(&database, actor_id as i32, &record)
        .map_err(|error| io::Error::other(format!("存坐骑失败: {error}")))?;
    drop(database);

    // ④ 只绑定坐骑，**不自动上骑**。
    //
    // 这是两个动作，物品说明（Medicament.cse）把分工写得很清楚：
    //   灵珠 14071：「封印着一只神骏的逐日兽之灵 / 骑灵等级：5，骑灵剩余寿命：50」
    //                 → 解封 = 获得坐骑，道具消失
    //   灵笛 14026：「右键点击，吹响灵笛来召唤骑乘灵兽 /
    //                 在已经拥有骑乘灵兽的情况下才能成功召唤」
    //                 → 召唤 = 上骑，再点一次 = 收回
    let text = format!(
        "解封完成：{}{}兽之灵，骑灵等级 {}，剩余寿命 {}。使用灵笛可召唤。",
        ride_level_name(spec.ride_level),
        beast_name(spec.occupation),
        spec.ride_level,
        spec.lifespan
    );
    crate::session::domain::notice::push_system_message(
        writer,
        actor_id as i32,
        crate::session::domain::notice::NOTICE_TYPE_FLOAT,
        &text,
    )?;
    println!(
        "[{peer}]   解封灵珠 {template_id}：职业={} 骑灵等级={} 寿命={}",
        spec.occupation, spec.ride_level, spec.lifespan
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whistle_and_orbs_are_ride_items() {
        assert_eq!(classify_ride_item(14026), Some(RideItemKind::Whistle));
        assert_eq!(classify_ride_item(14031), Some(RideItemKind::Orb));
        assert_eq!(classify_ride_item(14051), Some(RideItemKind::Orb));
        assert_eq!(classify_ride_item(14150), Some(RideItemKind::Orb));
    }

    #[test]
    fn ordinary_goods_are_not_ride_items() {
        assert_eq!(classify_ride_item(24002), None); // 大豆
        assert_eq!(classify_ride_item(14025), None); // 紧邻灵笛但不是
        assert_eq!(classify_ride_item(14151), None);
        assert_eq!(classify_ride_item(0), None);
    }
}
