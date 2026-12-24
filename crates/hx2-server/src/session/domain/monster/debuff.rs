//! 怪物身上的运行时 Debuff（DOT / 控制 / 易伤 / 减防 / 减攻）及 `0x103D` 状态同步。

use std::sync::Arc;

use hx2_proto::msgid::msgid::CSC_STATUS;
use hx2_proto::wire::{encode_damage_action, encode_thing_action, ACTION_DIE, DAMAGE_FLAG_NORMAL};

use crate::session::domain::actor::encode_brush_prop;
use crate::session::domain::combat::{
    TRAINING_DUMMY_MAX_HP, TRAINING_DUMMY_REFILL_THRESHOLD, TRAINING_DUMMY_TEMPLATE_ID,
};
use crate::session::domain::status::{
    STATUS_ADD, STATUS_CONTEXT_LEN, STATUS_PACKET_MAX, STATUS_REMOVE,
};
use crate::session::world_state::WorldState;
use crate::session::{AppState, ThingId};

/// 怪物身上的运行时 Debuff。
#[derive(Clone, Debug)]
pub(crate) struct MonsterDebuff {
    pub(crate) group_id: i32,
    pub(crate) level: i32,
    pub(crate) name: String,
    pub(crate) caster_uid: i64,
    pub(crate) caster_attack: f64,
    pub(crate) caster_magic_attack: f64,
    #[allow(dead_code)]
    pub(crate) caster_level: u32,
    pub(crate) skill_id: u16,
    pub(crate) map_id: i32,
    pub(crate) expires_at_ms: u64,
    pub(crate) next_pulse_ms: u64,
    pub(crate) pulse_interval_ms: u32,
    pub(crate) dot_pct: i32,
    pub(crate) dot_flat: i32,
    /// 固定值每跳伤害（负值 `TypeID 34`）。
    pub(crate) dot_flat_only: i32,
    /// 1 = 物理流血(150), 2 = 火灼烧(151), 3 = 冰寒(152), 4 = 电击(153), 5 = 暗蚀(154)。
    pub(crate) dot_dam_type: i32,
    pub(crate) immobile: bool,
    pub(crate) stunned: bool,
    /// 沉默（`TypeID 200`, `params == 1`）。
    #[allow(dead_code)]
    pub(crate) silenced: bool,
    /// 恐惧（`TypeID 203`）。
    pub(crate) feared: bool,
    /// 无敌禁锢（`TypeID 103`）。
    pub(crate) invincible: bool,
    /// 免疫有害状态（`TypeID 228`）。
    pub(crate) immune_debuff: bool,
    pub(crate) slow_delta: i32,
    pub(crate) extra_damage_taken: i32,
    pub(crate) vuln_pct: i32,
    /// 物理防御增减（`TypeID 24`）。
    pub(crate) pdef_delta: i32,
    /// 法术防御增减（`TypeID 26`）。
    pub(crate) mdef_delta: i32,
    pub(crate) pdef_pct: i32,
    pub(crate) mdef_pct: i32,
    /// 物理攻击增减（`TypeID 6`）。
    #[allow(dead_code)]
    pub(crate) attack_delta: i32,
    /// 法术攻击增减（`TypeID 16`）。
    #[allow(dead_code)]
    pub(crate) magic_attack_delta: i32,
    #[allow(dead_code)]
    pub(crate) atk_pct: i32,
    /// 受到任何伤害即解除（如寒冰冻 `StatusGroup 27`）。
    pub(crate) break_on_damage: bool,
    pub(crate) sent_to_client: bool,
}

fn send_monster_status_packet(
    state: &Arc<AppState>,
    target_uid: i64,
    group_id: i32,
    status_level: i32,
    wire_ms: i32,
    kind: u16,
    recipients: &[i64],
) {
    let mut body = Vec::with_capacity(2 + STATUS_CONTEXT_LEN);
    body.extend_from_slice(&kind.to_le_bytes());
    body.extend_from_slice(&group_id.to_le_bytes());
    body.extend_from_slice(&(status_level.saturating_sub(1)).to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    body.extend_from_slice(&wire_ms.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    let mut packet = [0u8; STATUS_PACKET_MAX];
    if let Ok(len) = encode_thing_action(target_uid, CSC_STATUS, &body, &mut packet) {
        state.registry.send_many(recipients, &packet[..len]);
    }
}

/// 给怪物挂 Debuff 并同步 `0x103D` 给周围玩家。
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_monster_debuff(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    target_uid: i64,
    target_map: i32,
    group_id: i32,
    status_level: i32,
    caster_uid: i64,
    caster_attack: f64,
    caster_magic_attack: f64,
    caster_level: u32,
    skill_id: u16,
    now_ms: u64,
    recipients: &[i64],
) {
    let Some((group, level)) = state.config.statuses.level_of(group_id, status_level) else {
        println!("[{peer}]   目标状态 {group_id}#{status_level} 不在状态表里，跳过");
        return;
    };
    if world_state.status.is_monster_immune_debuff(target_uid, now_ms) && group_id != 66 {
        println!("[{peer}]   目标 uid=0x{target_uid:08X} 处于免疫有害状态，跳过组 {group_id}");
        return;
    }
    let mut dot_pct = 0i32;
    let mut dot_flat = 0i32;
    let mut dot_flat_only = 0i32;
    let mut dot_dam_type = 0i32;
    let mut pulse_interval_ms = hx2_actor::status::PULSE_INTERVAL_MS;
    let mut immobile = false;
    let mut stunned = false;
    let mut silenced = false;
    let mut feared = false;
    let mut invincible = false;
    let mut immune_debuff = false;
    let mut cleanse_existing = false;
    let mut slow_delta = 0i32;
    let mut extra_damage_taken = 0i32;
    let mut vuln_pct = 0i32;
    let mut pdef_delta = 0i32;
    let mut mdef_delta = 0i32;
    let mut pdef_pct = 0i32;
    let mut mdef_pct = 0i32;
    let mut attack_delta = 0i32;
    let mut magic_attack_delta = 0i32;
    let mut atk_pct = 0i32;
    for effect_id in &level.effects {
        let Some(entry) = state.config.effects.get(*effect_id) else {
            continue;
        };
        match entry.type_id {
            150 | 151 | 152 | 153 | 154 => {
                // Params = 百分比, 附加固定值, 间隔毫秒
                dot_pct = entry.param_list.first().copied().unwrap_or(entry.params);
                dot_flat = entry.param_list.get(1).copied().unwrap_or(0);
                dot_dam_type = entry.type_id - 149;
                if let Some(&ms) = entry.param_list.get(2) {
                    if ms > 0 {
                        pulse_interval_ms = ms as u32;
                    }
                }
            }
            34 if entry.params < 0 => {
                dot_flat_only = dot_flat_only.saturating_add(-entry.params);
                if let Some(ms) = entry.pulse_interval_ms() {
                    if ms > 0 {
                        pulse_interval_ms = ms;
                    }
                }
            }
            100 => immobile = true,
            200 => {
                if entry.params == 1 {
                    silenced = true;
                } else {
                    stunned = true;
                }
            }
            203 => feared = true,
            103 => invincible = true,
            227 => cleanse_existing = true,
            228 => immune_debuff = true,
            52 => slow_delta = entry.params,
            30 if entry.params < 0 => {
                extra_damage_taken = extra_damage_taken.saturating_add(-entry.params);
            }
            24 => pdef_delta = pdef_delta.saturating_add(entry.params),
            26 => mdef_delta = mdef_delta.saturating_add(entry.params),
            6 => attack_delta = attack_delta.saturating_add(entry.params),
            16 => magic_attack_delta = magic_attack_delta.saturating_add(entry.params),
            _ => {}
        }
    }
    if let Some(ov) = hx2_actor::status::hybrid_monster_debuff(group_id, level.level) {
        pdef_pct = ov.pdef_pct;
        mdef_pct = ov.mdef_pct;
        atk_pct = ov.atk_pct;
        vuln_pct = ov.vuln_pct;
        if ov.replaces_flat {
            extra_damage_taken = 0;
            pdef_delta = 0;
            mdef_delta = 0;
            attack_delta = 0;
            magic_attack_delta = 0;
        }
    }
    let break_on_damage = group_id == 27;
    // 优先采用状态表 TimeEx（对怪物扩展时长）。
    let duration_ms = if level.time_ex_ms > 0 {
        level.time_ex_ms as u64
    } else if level.time_ms > 0 {
        level.time_ms as u64
    } else {
        10_000
    };
    let sent_to_client = group.should_send_to_client(level);
    let debuff = MonsterDebuff {
        group_id,
        level: level.level,
        name: group.name.clone(),
        caster_uid,
        caster_attack,
        caster_magic_attack,
        caster_level,
        skill_id,
        map_id: target_map,
        expires_at_ms: now_ms.saturating_add(duration_ms),
        next_pulse_ms: now_ms.saturating_add(u64::from(pulse_interval_ms)),
        pulse_interval_ms,
        dot_pct,
        dot_flat,
        dot_flat_only,
        dot_dam_type,
        immobile,
        stunned,
        silenced,
        feared,
        invincible,
        immune_debuff,
        slow_delta,
        extra_damage_taken,
        vuln_pct,
        pdef_delta,
        mdef_delta,
        pdef_pct,
        mdef_pct,
        attack_delta,
        magic_attack_delta,
        atk_pct,
        break_on_damage,
        sent_to_client,
    };

    let mut replaced: Vec<MonsterDebuff> = Vec::new();
    {
        let list = world_state.status.monster_debuffs.entry(target_uid).or_default();
        let mut keep = Vec::with_capacity(list.len());
        for existing in list.drain(..) {
            if existing.group_id == group_id || cleanse_existing {
                replaced.push(existing);
            } else {
                keep.push(existing);
            }
        }
        keep.push(debuff);
        *list = keep;
    }

    for old in &replaced {
        if old.sent_to_client {
            send_monster_status_packet(
                state,
                target_uid,
                old.group_id,
                old.level,
                0,
                STATUS_REMOVE,
                recipients,
            );
        }
    }
    if sent_to_client {
        let wire_ms = if level.time_ex_ms > 0 {
            level.time_ex_ms
        } else if level.time_ms <= 0 {
            -1
        } else {
            level.time_ms
        };
        send_monster_status_packet(
            state,
            target_uid,
            group_id,
            level.level,
            wire_ms,
            STATUS_ADD,
            recipients,
        );
    }
    println!(
        "[{peer}]   目标挂状态：uid=0x{target_uid:08X} {} 组{group_id} Lv.{} 时长={}ms (dot={dot_pct}%+{dot_flat}/f{dot_flat_only}/t{dot_dam_type} root={immobile} stun={stunned} sil={silenced} fear={feared} inv={invincible} imm={immune_debuff} slow={slow_delta} pdef={pdef_delta:+}({pdef_pct:+}%) mdef={mdef_delta:+}({mdef_pct:+}%) atk={attack_delta:+}({atk_pct:+}%) vuln=+{extra_damage_taken}({vuln_pct:+}%) break={break_on_damage})",
        group.name, level.level, duration_ms
    );
}

/// 解除怪物身上所有「受击即碎」的控制状态（如寒冰冻 `StatusGroup 27`）。
pub(crate) fn break_monster_damage_debuffs(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    target_uid: i64,
    target_map: i32,
    target_tile: hx2_proto::types::POINTS,
) {
    let mut removed: Vec<(i32, i32, String, bool)> = Vec::new();
    let mut become_empty = false;
    if let Some(list) = world_state.status.monster_debuffs.get_mut(&target_uid) {
        let mut keep = Vec::with_capacity(list.len());
        for d in list.drain(..) {
            if d.break_on_damage {
                removed.push((d.group_id, d.level, d.name, d.sent_to_client));
            } else {
                keep.push(d);
            }
        }
        *list = keep;
        become_empty = list.is_empty();
    }
    if become_empty {
        world_state.status.monster_debuffs.remove(&target_uid);
    }
    if removed.is_empty() {
        return;
    }
    let recipients: Vec<i64> = world_state
        .world
        .map(target_map)
        .map(|map| map.visible_ids(target_tile).into_iter().map(|id| id.0).collect())
        .unwrap_or_default();
    for (group_id, level, name, sent) in removed {
        if sent {
            send_monster_status_packet(
                state,
                target_uid,
                group_id,
                level,
                0,
                STATUS_REMOVE,
                &recipients,
            );
        }
        println!("[{peer}]   [{name}] 目标受击碎冰解除 uid=0x{target_uid:08X} 组{group_id}");
    }
}

/// 结算怪物 DOT 脉冲与 Debuff 到期移除。
pub(crate) fn tick_monster_debuffs(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    if world_state.status.monster_debuffs.is_empty() {
        return;
    }
    struct DotPulse {
        target_uid: i64,
        map_id: i32,
        caster_uid: i64,
        skill_id: u16,
        name: String,
        raw_base: f64,
        dot_pct: i32,
        dot_flat: i32,
        dot_flat_only: i32,
        dot_dam_type: i32,
        caster_atk_used: f64,
    }
    let mut pulses: Vec<DotPulse> = Vec::new();
    let mut expired: Vec<(i64, i32, i32, i32, String, bool)> = Vec::new();
    let mut empty_uids: Vec<i64> = Vec::new();

    for (&uid, list) in world_state.status.monster_debuffs.iter_mut() {
        for d in list.iter_mut() {
            if (d.dot_pct > 0 || d.dot_flat_only > 0) && now_ms >= d.next_pulse_ms {
                let (raw_base, atk) = if d.dot_pct > 0 {
                    let atk = if d.dot_dam_type >= 2 {
                        d.caster_magic_attack
                    } else {
                        d.caster_attack
                    };
                    ((atk + f64::from(d.dot_flat)) * (f64::from(d.dot_pct) / 100.0), atk)
                } else {
                    (f64::from(d.dot_flat_only), 0.0)
                };
                pulses.push(DotPulse {
                    target_uid: uid,
                    map_id: d.map_id,
                    caster_uid: d.caster_uid,
                    skill_id: d.skill_id,
                    name: d.name.clone(),
                    raw_base,
                    dot_pct: d.dot_pct,
                    dot_flat: d.dot_flat,
                    dot_flat_only: d.dot_flat_only,
                    dot_dam_type: d.dot_dam_type,
                    caster_atk_used: atk,
                });
                d.next_pulse_ms = d.next_pulse_ms.saturating_add(u64::from(d.pulse_interval_ms.max(100)));
            }
        }
        let mut keep = Vec::with_capacity(list.len());
        for d in list.drain(..) {
            if now_ms >= d.expires_at_ms {
                expired.push((uid, d.map_id, d.group_id, d.level, d.name, d.sent_to_client));
            } else {
                keep.push(d);
            }
        }
        *list = keep;
        if list.is_empty() {
            empty_uids.push(uid);
        }
    }
    for uid in empty_uids {
        world_state.status.monster_debuffs.remove(&uid);
    }

    for pulse in pulses {
        let Some((tile, template_id, monster_level, monster_hp)) = world_state
            .world
            .map(pulse.map_id)
            .and_then(|map| map.thing(ThingId(pulse.target_uid)))
            .and_then(|thing| {
                thing
                    .monster
                    .as_ref()
                    .map(|m| (thing.tile, m.template_id, m.level, m.hp))
            })
        else {
            world_state.status.clear_monster(pulse.target_uid);
            continue;
        };
        if monster_hp == 0 {
            world_state.status.clear_monster(pulse.target_uid);
            continue;
        }
        if world_state.status.is_monster_invincible(pulse.target_uid, now_ms) {
            continue;
        }
        let template = state.config.monster.get(template_id as i32);
        let eff_level = if monster_level > 0 {
            monster_level as u32
        } else {
            template
                .map(|t| u32::try_from(t.level + 1).unwrap_or(1).max(1))
                .unwrap_or(1)
        };
        let (mut damage, dr) = if pulse.dot_pct > 0 {
            let dam_type = if pulse.dot_dam_type > 0 {
                pulse.dot_dam_type
            } else {
                1
            };
            let raw_defense = template
                .map(|t| f64::from(t.defense_against(dam_type).max(0)))
                .unwrap_or(0.0);
            let def_delta = world_state.status.monster_defense_delta(pulse.target_uid, dam_type, now_ms);
            let def_pct = world_state.status.monster_defense_pct(pulse.target_uid, dam_type, now_ms);
            let defense = ((raw_defense + f64::from(def_delta)) * (1.0 + f64::from(def_pct) / 100.0)).max(0.0);
            let dr = hx2_actor::defense_reduction(defense, eff_level);
            ((pulse.raw_base * (1.0 - dr)).round().max(1.0) as u32, dr)
        } else {
            (pulse.dot_flat_only.max(1) as u32, 0.0)
        };
        let vuln_pct = world_state.status.monster_vuln_pct(pulse.target_uid, now_ms).max(0);
        if vuln_pct > 0 {
            damage = (f64::from(damage) * (1.0 + f64::from(vuln_pct) / 100.0))
                .round()
                .max(1.0) as u32;
        }
        let max_hp = template
            .map(|t| t.hp.max(1) as u32)
            .unwrap_or(TRAINING_DUMMY_MAX_HP);
        let Some((hp_before, hp_after, died, refilled)) = world_state
            .world
            .map_mut(pulse.map_id)
            .and_then(|map| map.thing_mut(ThingId(pulse.target_uid)))
            .and_then(|thing| thing.monster.as_mut())
            .map(|monster| {
                let before = monster.hp;
                monster.hp = monster.hp.saturating_sub(damage);
                let mut refilled = false;
                if template_id == TRAINING_DUMMY_TEMPLATE_ID
                    && monster.hp < TRAINING_DUMMY_REFILL_THRESHOLD
                {
                    monster.hp = TRAINING_DUMMY_MAX_HP;
                    refilled = true;
                }
                (before, monster.hp, monster.hp == 0, refilled)
            })
        else {
            continue;
        };
        let recipients: Vec<i64> = world_state
            .world
            .map(pulse.map_id)
            .map(|map| map.visible_ids(tile).into_iter().map(|id| id.0).collect())
            .unwrap_or_default();
        let mut buffer = [0u8; 64];
        if let Ok(len) = encode_damage_action(
            pulse.target_uid,
            pulse.caster_uid,
            pulse.skill_id,
            DAMAGE_FLAG_NORMAL,
            damage as i32,
            &mut buffer,
        ) {
            state.registry.send_many(&recipients, &buffer[..len]);
        }
        if let Some(hp_packet) = encode_brush_prop(pulse.target_uid, 7, hp_after) {
            state.registry.send_many(&recipients, &hp_packet);
        }
        let dot_label = match pulse.dot_dam_type {
            2 => "灼烧DOT",
            3 => "寒冰DOT",
            4 => "电击DOT",
            5 => "暗蚀DOT",
            1 => "流血DOT",
            _ => "固定DOT",
        };
        if pulse.dot_pct > 0 {
            println!(
                "  [公式DEBUG][{dot_label}] {} uid=0x{:08X} ({:.0}+{})×{}%={:.2} * (1-{:.4}) => 终伤={damage} 怪血={hp_before}->{hp_after}/{max_hp}{}",
                pulse.name,
                pulse.target_uid,
                pulse.caster_atk_used,
                pulse.dot_flat,
                pulse.dot_pct,
                pulse.raw_base,
                dr,
                if refilled { "[木桩回满]" } else { "" },
            );
        } else {
            println!(
                "  [公式DEBUG][{dot_label}] {} uid=0x{:08X} 固定={damage} 怪血={hp_before}->{hp_after}/{max_hp}{}",
                pulse.name,
                pulse.target_uid,
                if refilled { "[木桩回满]" } else { "" },
            );
        }
        if died {
            let mut die_buf = [0u8; 32];
            if let Ok(len) = encode_thing_action(pulse.target_uid, ACTION_DIE, &[], &mut die_buf) {
                state.registry.send_many(&recipients, &die_buf[..len]);
            }
            world_state.status.clear_monster(pulse.target_uid);
        } else {
            break_monster_damage_debuffs(
                state,
                world_state,
                "场景服",
                pulse.target_uid,
                pulse.map_id,
                tile,
            );
        }
    }

    for (uid, map_id, group_id, level, name, sent) in expired {
        if !sent {
            continue;
        }
        let tile = world_state
            .world
            .map(map_id)
            .and_then(|map| map.thing(ThingId(uid)))
            .map(|thing| thing.tile);
        if let Some(tile) = tile {
            let recipients: Vec<i64> = world_state
                .world
                .map(map_id)
                .map(|map| map.visible_ids(tile).into_iter().map(|id| id.0).collect())
                .unwrap_or_default();
            send_monster_status_packet(
                state,
                uid,
                group_id,
                level,
                0,
                STATUS_REMOVE,
                &recipients,
            );
            println!("  [tick {now_ms}ms] 目标状态 {name} 组{group_id} Lv.{level} 到期移除 uid=0x{uid:08X}");
        }
    }
}
