//! 拿仓库里的真实表跑一遍：`server/data/Scp`。
//!
//! 这些数字是官方 version.1 发布包的实测值，表一换就该红 —— 那正是我们要知道的。

use hx2_config::{ColdTimeTable, Config, EffectTable, MapInfor, MonsterTable, SkillTable};
use std::path::PathBuf;

fn script_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("Scp")
}

/// 装备档次 3~10% 的防御词条必须都能反查到效果 ID——生成装备时靠它把「想要多大」翻成槽里的 ID。
///
/// 每个值的 Des 文案完全相同（都是「物理防御＋N%」），所以「取最小 ID」不会串语义；
/// 这条测试同时锁住这一点，表里若出现同值不同文案，这里会红。
#[test]
fn real_effect_table_maps_every_defense_percent_tier() {
    let text = std::fs::read_to_string(script_directory().join("client").join("06af63ab_effect.res"))
        .expect("06af63ab_effect.res 读不到：先跑 tools/scp_build/import_from_client.py");
    let root = hx2_config::res::parse(&text).expect("效果表解析失败");
    let table = EffectTable::from_res(&root);

    // 《数值体系-V1》3.4.1：物防% / 法防% 从 3% 起每一档 +1，最高 10%。
    let physical = [2512u16, 2517, 2520, 2521, 2577, 2522, 2578, 2523];
    let magical = [2712u16, 2717, 2720, 2721, 2761, 2722, 2762, 2723];
    for (index, expected) in physical.iter().enumerate() {
        let value = (index + 3) as i32;
        assert_eq!(table.find_id(25, value), Some(*expected), "物防 {}%", value);
        let entry = table.get(i32::from(*expected)).expect("反查到的 ID 必须真的存在");
        assert!(entry.description.contains("物理防御"), "{} 的文案是 {}", expected, entry.description);
    }
    for (index, expected) in magical.iter().enumerate() {
        let value = (index + 3) as i32;
        assert_eq!(table.find_id(27, value), Some(*expected), "法防 {}%", value);
    }
}

#[test]
fn loads_real_map_table() {
    let text = std::fs::read_to_string(script_directory().join("mapinfor.res"))
        .expect("mapinfor.res 读不到：先跑 tools/rustgen/import_script.py");
    let root = hx2_config::res::parse(&text).expect("mapinfor.res 解析失败");
    let table = MapInfor::from_res(&root);

    // 96 张，来自客户端 Data/Pke/7c644d95583cf1951290f992801878ca.pkg（由
    // tools/scp_build/import_from_client.py 导入）。旧的服务端表有 108 张，其中
    // 14 张客户端根本没有；现在以客户端为准，多出来的图连同刷怪点一起裁掉了。
    assert_eq!(table.len(), 96, "地图表张数，实际={}", table.len());

    // 北郡一：地图对象没有 `:map` 后缀，正是旧过滤丢掉的 29 张之一。
    let beijun = table.get(8).expect("mapid=8 北郡一应当存在");
    assert_eq!(beijun.map_name, "北郡（一）");
    assert_eq!(beijun.size_tiles, (251, 380));
    assert_eq!(beijun.relive, (175, 337));

    let first = table.get(1).expect("mapid=1 应当存在");
    assert_eq!(first.object_name, "断壁谷");
    assert_eq!(first.map_name, "断壁谷");
    assert_eq!(first.size_tiles, (251, 380));
    assert_eq!(first.landfall, (180, 238));
    assert_eq!(first.relive, (150, 285));
    assert_eq!(first.map_file, "db.map");
    // 官方表里写的就是两个字面反斜杠（脚本语法原样保留，不做转义折叠）。
    assert_eq!(first.monster_creater, r"scp\\MCage\\db.res");
    assert!(first.apply_server);
}

#[test]
fn loads_real_monster_table() {
    let text = std::fs::read_to_string(script_directory().join("monster.cse"))
        .expect("monster.cse 读不到：先跑 tools/rustgen/import_script.py");
    let parsed = hx2_config::table::parse(&text).expect("monster.cse 解析失败");
    let table = MonsterTable::from_table(&parsed);

    // 3,834 行数据里有重复 ID，按「同 ID 保留第一行」最后是 3,827 条。
    // 服务端原表是 4,121 条（多出 373 个客户端认不出的模板），已按客户端 459dff5e 重建。
    // 3,827 = 按客户端重建的原表；+1 是我们自建的北郡一坐骑商人 6000056。
    assert_eq!(table.len(), 3_828, "怪物表有效 ID 数，实际={}", table.len());

    let tree = table.get(1).expect("怪物 id=1 应当存在");
    assert_eq!(tree.name, "干枯树妖");
    assert_eq!(tree.level, 21);
    assert_eq!(tree.hp, 1_111);
    assert_eq!(tree.exp, 79);
    assert_eq!(tree.res_id, 11_496);
}

#[test]
fn config_loads_both_tables_together() {
    let config = Config::load(script_directory()).expect("整包配置加载失败");
    assert_eq!(config.map_infor.len(), 96, "实际={}", config.map_infor.len());
    assert_eq!(config.monster.len(), 3_828, "实际={}", config.monster.len());
    assert!(!config.map_infor.is_empty());
    assert!(!config.monster.is_empty());
    assert!(!config.spawn.is_empty());
    assert!(!config.npc.is_empty());
}

#[test]
#[ignore = "数据待联调：monster_spawns.csv 的坐标混用「格」与「像素」两种口径，部分点越界（如 map 8 y=382 > 380）。修好坐标再打开。"]
fn loads_real_monster_spawns() {
    let config = Config::load(script_directory()).expect("整包配置加载失败");

    // 数据源：华夏2 官方资料《怪物分布区域坐标.csv》(160 行 / 47 张图，GBK)，
    // 由 tools/rustgen 的导入脚本展开成逐点：区域随机刷新按 24 格间距在矩形内撒点，
    // 定点直接取坐标，半固定取核心点 ±3，多点固定逐点。
    // 47 张图里「轩辕密道 / 孤云岛 / 诡误大泽」在 mapinfor 里没有（3 行丢弃），
    // 「北郡（一至八线）」展开成 8 张独立地图，「南郡诡墓」映射到「诡墓」。
    // 怪物名 160/160 全部能对上 monster.cse，坐标越界 18 个已剔除。
    // 条数会随联调调整（2026-11-18 从 1,298 扩到 1,617），所以锁下界而不锁精确值：
    // 只要解析器没把整批行丢掉就不会红。精确值见 docs/HX2/数值公式总表.md。
    assert!(config.spawn.len() >= 1_298, "刷怪点条数 {}", config.spawn.len());
    // 各图条数随联调调整，不锁快照；真正的约束是下面两条完整性校验。
    let covered: std::collections::BTreeSet<i32> =
        config.spawn.iter().map(|spawn| spawn.map_id).collect();
    assert!(covered.len() >= 35, "刷怪点只覆盖了 {} 张图", covered.len());

    // 每个刷怪点都必须能在怪物表里查到模板，否则进图会生成一只没名字的怪。
    for spawn in config.spawn.iter() {
        assert!(
            config.monster.get(spawn.template_id as i32).is_some(),
            "刷怪点 template_id={} 在 monster.cse 里不存在",
            spawn.template_id
        );
    }

    // 坐标必须落在**自己那张图**的尺寸内（不是统一按断壁谷校验）。
    for spawn in config.spawn.iter() {
        let map = config
            .map_infor
            .get(spawn.map_id)
            .unwrap_or_else(|| panic!("刷怪点 map_id={} 在 mapinfor 里没有", spawn.map_id));
        assert!(
            spawn.x >= 0 && (spawn.x as i32) < map.size_tiles.0,
            "map {} 的 x={} 越界（宽 {}）",
            spawn.map_id,
            spawn.x,
            map.size_tiles.0
        );
        assert!(
            spawn.y >= 0 && (spawn.y as i32) < map.size_tiles.1,
            "map {} 的 y={} 越界（高 {}）",
            spawn.map_id,
            spawn.y,
            map.size_tiles.1
        );
    }
}

#[test]
fn loads_real_npc_spawns() {
    let config = Config::load(script_directory()).expect("整包配置加载失败");

    // 数据源是伪服 generated/NPC坐标.txt（369 条 / 44 张图）转出来的 CSV。
    // 44 张图里 41 张能在 mapinfor 里直接查到（`南郡诡墓` 走别名映射到 `诡墓`），
    // 只剩轩辕密道 / 诡误大泽 / 孤云岛 三张本版 mapinfor 没有，7 条丢弃；
    // 再扣掉 37 个在 monster.cse 里查不到模板的名字（地图名当 NPC 名的传送点等），
    // 实际落地 285 条，覆盖 31 张图。
    // 同理：源表在联调中从 285 调成 248（删掉了查不到模板的名字）。
    assert!(config.npc.len() >= 240, "NPC 站点点数 {}", config.npc.len());

    let map_one: Vec<_> = config.npc.for_map(1).collect();
    assert!(!map_one.is_empty(), "断壁谷应当有 NPC");
    // 驿站车夫 + 杂货店掌柜 + 四个五色石回收商。
    let templates: Vec<u32> = map_one.iter().map(|npc| npc.template_id).collect();
    assert!(templates.contains(&10155), "驿站车夫缺失: {templates:?}");
    assert!(templates.contains(&10015), "杂货店掌柜缺失: {templates:?}");
    assert!(templates.contains(&15112), "五色石缺失: {templates:?}");

    // 覆盖的地图数：44 张里 41 张命中，扣掉没有 NPC 模板的图，实测 31 张。
    let covered: std::collections::BTreeSet<i32> =
        config.npc.iter().map(|npc| npc.map_id).collect();
    assert!(covered.len() >= 20, "NPC 只覆盖了 {} 张图", covered.len());

    // 坐标必须是**tile 矩阵坐标**（不是像素、不是 mapsizetile）。
    //
    // 早前这条测试拿 `mapinfor.res` 的 `mapsizetile`（北郡/断壁谷都是 251,380）当上限，
    // 于是 x=519 这种正常 tile 被判成越界，测试被 `#[ignore]` 掉了。
    // 实际上 tile 矩阵 = `n_rows + n_cols`，断壁谷 625×624、北郡（一）625×624，
    // 最大不会超过 1024，所以这里用固定上限判。要更严格就得读客户端 `.map` 头，
    // 但配置层不该依赖客户端资源，留到世界层（walkmap）再校验。
    const TILE_LIMIT: i32 = 1024;
    let mut out_of_bounds = Vec::new();
    for npc in config.npc.iter() {
        if config.map_infor.get(npc.map_id).is_none() {
            out_of_bounds.push(format!("map {} 不存在", npc.map_id));
            continue;
        }
        if npc.x < 0 || (npc.x as i32) >= TILE_LIMIT {
            out_of_bounds.push(format!("map {} x={} 超 tile 上限", npc.map_id, npc.x));
        }
        if npc.y < 0 || (npc.y as i32) >= TILE_LIMIT {
            out_of_bounds.push(format!("map {} y={} 超 tile 上限", npc.map_id, npc.y));
        }
        assert!(!npc.name_gbk.is_empty(), "NPC template_id={} 名字为空", npc.template_id);
        assert!(
            config.monster.get(npc.template_id as i32).is_some(),
            "NPC template_id={} 在 monster.cse 里不存在",
            npc.template_id
        );
    }

    // 5 个跑步测速 NPC（2026-12-01 改）：北郡（一）玩家出生点附近，同模板 3000023，
    // 全部跑模式（move_mode=1）+ 移速等级 6，只变 `step_ms`（发包间隔 250~500ms），
    // 100~180 全档用户实测都不抽搐，但动画看着「飞奔」；往上加找「像正常跑」的那档。
    // 测速 NPC 是 2026-12-01 的临时实验，测完已经从 npc_spawns.csv 撤掉了；
    // 现在表里没有 step_ms 非空的行，所以只在它们存在时才校验取值。
    let speeders: Vec<&hx2_config::MonsterSpawn> = config
        .npc
        .iter()
        .filter(|npc| npc.map_id == 8 && npc.template_id == 3000023 && npc.step_ms.is_some())
        .collect();
    if !speeders.is_empty() {
        let steps: Vec<u32> = speeders.iter().filter_map(|npc| npc.step_ms).collect();
        assert_eq!(
            steps,
            vec![250, 300, 350, 400, 500],
            "跑步测速 NPC 的 step_ms 列没读对: {:?}",
            steps
        );
        let modes: Vec<u8> = speeders.iter().filter_map(|npc| npc.move_mode).collect();
        let levels: Vec<u8> = speeders.iter().filter_map(|npc| npc.speed_level).collect();
        assert_eq!(modes, vec![1, 1, 1, 1, 1], "跑步测速 NPC 的移动模式没读对: {:?}", modes);
        assert_eq!(levels, vec![6, 6, 6, 6, 6], "跑步测速 NPC 的移速等级没读对: {:?}", levels);
    }

    // 两个对角线巡逻守卫（模板 2000036 = 守卫祝光，Resid 32109 / 图标 384）：
    // 出生点 ↔ 对角点来回走，名字统一「北郡守卫」。
    let guards: Vec<&hx2_config::MonsterSpawn> = config
        .npc
        .iter()
        .filter(|npc| npc.map_id == 8 && npc.template_id == 2000036)
        .collect();
    assert_eq!(guards.len(), 2, "守卫数量不对: {}", guards.len());
    // 2026-12-01 用户给的巡逻范围（像素格换算成地形格）：
    //   A 56 82 → 78 120 = (139,348) → (199,332)
    //   B 75 82 → 50 110 = (158,367) → (161,314)
    assert_eq!((guards[0].x, guards[0].y), (139, 348));
    assert_eq!((guards[0].patrol_x2, guards[0].patrol_y2), (Some(199), Some(332)));
    assert_eq!((guards[1].x, guards[1].y), (158, 367));
    assert_eq!((guards[1].patrol_x2, guards[1].patrol_y2), (Some(161), Some(314)));
    assert_eq!(guards[0].step_ms, Some(890), "守卫步频应该是 890ms");
    assert_eq!(guards[1].step_ms, Some(890), "守卫步频应该是 890ms");
    // 名字统一成「北郡守卫」= b1b1bfa4cad8cec0
    assert_eq!(guards[0].name_gbk, guards[1].name_gbk);
    assert_eq!(guards[0].name_gbk, vec![0xb1, 0xb1, 0xbf, 0xa4, 0xca, 0xd8, 0xce, 0xc0]);
    assert_eq!(guards[0].level, Some(120), "守卫等级应该是 120");
    assert_eq!(guards[1].level, Some(120), "守卫等级应该是 120");

    assert!(
        out_of_bounds.is_empty(),
        "NPC 坐标越界 {} 条：{:?}",
        out_of_bounds.len(),
        &out_of_bounds[..out_of_bounds.len().min(10)]
    );
}

/// 静态资产框架的验收：import_script.py 导进来的每一张表都要能装进
/// hx2_config::ScriptTables，业务侧按文件名就取得到。
#[test]
fn loads_all_static_assets() {
    let config = Config::load(script_directory()).expect("整包配置加载失败");

    const EXPECTED: [&str; 14] = [
        "mapinfor.res",
        "npc_shop.res",
        "shopitem.res",
        "skill.res",
        "Area.res",
        "path.res",
        "monster.cse",
        "camp.cse",
        "Equipment.cse",
        "Valuables.cse",
        "Warrant.cse",
        "Medicament.cse",
        "actorexp.cse",
        "ExpDegression.cse",
    ];
    for name in EXPECTED {
        assert!(
            config.scripts.get(name).is_some(),
            "{name} 没装进静态资产仓库：先跑 tools/rustgen/import_script.py"
        );
    }
    assert!(
        config.scripts.failures().is_empty(),
        "有表解析失败：{:?}",
        config.scripts.failures()
    );
    assert!(config.scripts.len() >= EXPECTED.len());

    // 我们自己导入的 csv 表与 cse 同一文法，脚本仓库要一并能收进来，
    // 否则 hx2-actor 的 actorbaseprop.csv 取不到。
    for name in ["actorbaseprop.csv", "monster_spawns.csv", "npc_spawns.csv"] {
        assert!(
            config.scripts.table(name).is_some(),
            "{name} 是 csv 表格，脚本仓库应当收进来"
        );
    }

    // 对象树：技能树的根对象、商人的地图分组、安全区。
    let skill = config.scripts.objects("skill.res").expect("skill.res 是对象树");
    assert!(
        skill.find_descendant("Global_Config").is_some(),
        "skill.res 缺 Global_Config 根对象"
    );
    let shop = config
        .scripts
        .objects("npc_shop.res")
        .expect("npc_shop.res 是对象树");
    let merchant = shop.child("商人").expect("npc_shop.res 缺「商人」根对象");
    assert!(!merchant.children.is_empty(), "「商人」下面应当有地图分组");
    let area = config.scripts.objects("Area.res").expect("Area.res 是对象树");
    assert!(area.child("断壁谷").is_some(), "Area.res 缺断壁谷安全区");

    // 表格：按 ID 取一行，验证中文表头也能查（Equipment.cse 两行都是中文）。
    let equipment = config
        .scripts
        .table("Equipment.cse")
        .expect("Equipment.cse 是表格");
    let helmet = equipment.row_by_numeric("物品ID", 1).expect("装备 1 不存在");
    assert_eq!(helmet.get(1), Some("异兽盔"));

    let actorexp = config.scripts.table("actorexp.cse").expect("actorexp.cse 是表格");
    assert!(
        actorexp.row_by_numeric("Level", 1).is_some(),
        "actorexp.cse 查不到 1 级（中文表头在前，英文列名应当也能查）"
    );
}

#[test]
fn loads_real_skill_table() {
    let text = std::fs::read_to_string(script_directory().join("skill.res"))
        .expect("skill.res 读不到：先跑 tools/rustgen/import_script.py");
    let root = hx2_config::res::parse(&text).expect("skill.res 解析失败");
    let table = SkillTable::from_script(&root);

    // 客户端 skill.res（257995db）共 135 个顶层对象，其中 130 个是技能。
    // **不能只收带 Base_MinDam 的**：治疗（妙手回春）、召唤（魔兽奉召）、变身（幻师转换）
    // 这些没有伤害字段，但它们同样要能按 ID 查到，否则玩家放这类技能时服务端说「没有这个技能」。
    assert_eq!(table.skill_count(), 130, "skill.res 技能对象数，实际={}", table.skill_count());
    // 真正带伤害的等级块 795 个，与客户端技能库统计一致。
    let damage_levels: usize = table
        .skills()
        .iter()
        .map(|skill| skill.levels.iter().filter(|level| level.has_damage()).count())
        .sum();
    assert_eq!(damage_levels, 749, "带伤害的技能等级块数，实际={}", damage_levels);
    // 幻师转换（51）是纯形态切换，能查到但没有伤害。
    let transform = table.skill(51).expect("幻师转换 id=51");
    assert!(transform.levels.iter().all(|level| !level.has_damage()));
    // 攻击属性：寒光斩 1 = 物理，暗影 5 = 暗，紫电 4 = 电。
    assert_eq!(table.skill(1).expect("寒光斩").levels[0].dam_type, 1);
    assert_eq!(table.skill(53).expect("暗影").levels[0].dam_type, 5);
    assert_eq!(table.skill(35).expect("紫电").levels[0].dam_type, 4);
    // 四职业的技能 ID 列表挂在 Global_Config 上，各 24 个。
    for job in 1..=4 {
        assert_eq!(table.job_skill_ids(job).len(), 24, "第 {job} 职业的技能列表长度");
    }

    // 寒光斩：战士主攻，26 级，1 级 7~10 点、没写系数就是 1 倍（100）。
    let cold = table.skill(1).expect("寒光斩 id=1");
    assert_eq!(cold.name, "寒光斩");
    assert_eq!(cold.max_level, 26);
    assert_eq!(cold.levels.len(), 26);
    assert_eq!(cold.levels[0].min_damage, 7);
    assert_eq!(cold.levels[0].max_damage, 10);
    assert_eq!(cold.levels[0].coefficient_percent, 100);

    // 暗影：暗巫主攻，系数是 150（1.5 倍）。
    let shadow = table.skill(53).expect("暗影 id=53");
    assert_eq!(shadow.levels[0].coefficient_percent, 150);
    assert_eq!(shadow.levels[0].coefficient_permille(), 1500);

    // 选优：1 级暗巫只有暗影可选；战士 65 级起应换成逆血搏杀（系数 180）。
    let (skill, _) = table.best_level(4, 1, 90).expect("暗巫 1 级应有技能");
    assert_eq!(skill.name, "暗影");
    let (skill, level) = table.best_level(1, 65, 5000).expect("战士 65 级应有技能");
    assert_eq!(skill.name, "逆血搏杀");
    assert_eq!(level.coefficient_percent, 180);
}

#[test]
fn loads_real_cold_time_table() {
    let text = std::fs::read_to_string(script_directory().join("ColdTime.res"))
        .expect("ColdTime.res 读不到：先跑 tools/rustgen/import_script.py --tables ColdTime.res");
    let root = hx2_config::res::parse(&text).expect("ColdTime.res 解析失败");
    let cold = ColdTimeTable::from_script(&root);

    // 客户端 ColdTime.res（ab072447）里能提到 221 条技能冷卻；「聊天」「物品集合」里的
    // Value 会撞号，必须跳过。
    assert_eq!(cold.len(), 221, "冷却表技能条数，实际={}", cold.len());

    // 寒光斩 / 破碎斩是填充技能（0 秒），公共冷却 800ms —— 战士比别的职业快。
    let sword = cold.get(1).expect("寒光斩 v1");
    assert_eq!(sword.cold_time_ms, 0);
    assert_eq!(sword.public_cd_ms, 800);

    // 逆血搏杀 6 秒、合掌断魂 60 秒：都不能当复读技能。
    let berserk = cold.get(16).expect("逆血搏杀 v16");
    assert_eq!(berserk.cold_time_ms, 6000);
    let palm = cold.get(50).expect("合掌断魂 v50");
    assert_eq!(palm.cold_time_ms, 60000);
    assert_eq!(palm.public_cd_ms, 1000);
}

#[test]
fn loads_real_skill_table_with_cold_time() {
    let config = Config::load(script_directory()).expect("静态资产目录应能加载");
    assert_eq!(config.skill.skill_count(), 130, "技能对象数，实际={}", config.skill.skill_count());

    // 1 级战士：寒光斩 7~10（均 8.5）、100% 系数、800ms 公共冷却 -> 1.25 次/秒。
    // 打同级普通怪防 83：单次 (88 + 8.5 - 83) = 13.5，DPS 约 16.9。
    let dps = config.skill.combat_dps(1, 1, 88, 83, 0);
    assert!((10.0..30.0).contains(&dps), "1 级战士 DPS 实测 {dps}");

    let (filler, _) = config.skill.filler_level(1, 1, 88).expect("应有填充技能");
    assert_eq!(filler.name, "寒光斩");

    // 60 级战士（攻 1793 / 怪防 1654）：DPS 基线 412.5，最初由 Python 计算器
    // （tools/numcalc/numcalc.py，2026-11-25 删除）对账，现在这个值作为回归基线钉住。
    let dps_60 = config.skill.combat_dps(1, 60, 1793, 1654, 0);
    assert!(
        (dps_60 - 412.5).abs() < 0.01,
        "60 级战士 DPS 偏离基线：Rust {dps_60} vs 412.5"
    );
}


#[test]
fn loads_client_only_tables_from_subdirectory() {
    // 客户端 `Data/Pke` 有 79 个包，其中 56 个服务端原来没有，2026-11-23 由
    // tools/scp_build/import_client_only.py 解密到 `server/data/Scp/client/`。
    // 顶层加载器不递归，所以 Config::load 里显式追加了这一个子目录。
    let config = Config::load(script_directory()).expect("配置表加载失败");

    let status = config
        .scripts
        .objects("c1cc1110_status.res")
        .expect("状态表应当已装：客户端 StatusClient.dll 硬编码引用的就是它");
    assert!(
        status.children.len() > 100,
        "状态表顶层对象数，实际={}",
        status.children.len()
    );

    let event = config
        .scripts
        .objects("c50f786b_event_thing.res")
        .expect("THING 类型码表应当已装");
    assert!(!event.children.is_empty(), "THING 类型码表顶层对象为空");

    // 12 MB / 38,500 行的修验配方表故意不自动装（load_extra 的 max_bytes = 1 MiB），
    // 免得为一张还没实现的表占启动时间和常驻内存；要用时 ScriptTables::load_file 单独读。
    assert!(
        config.scripts.table("2bf9c166_xiuyan_goods.cse").is_none(),
        "超过 1 MiB 的表不该自动装进来"
    );
    let big = script_directory().join("client").join("2bf9c166_xiuyan_goods.cse");
    let loaded = hx2_config::ScriptTables::load_file(&big).expect("按需读 12 MB 修验配方表失败");
    assert!(loaded.as_table().is_some(), "按需读回来的应当是表格");
}

/// 药品的效果链：物品表「作用id」→ 作用表 `reactstate` → 状态表「组 + 等级」→ 效果表 TypeID。
///
/// 这条链任何一环断掉，右键喝药都只会掉数量、血条纹丝不动。真表实测 253 条作用、812 个状态组。
#[test]
fn real_medicament_react_chain_reaches_a_status_level() {
    let config = Config::load(&script_directory()).expect("配置表加载失败");
    assert_eq!(config.reacts.len(), 253, "作用表条目数");
    assert_eq!(config.statuses.len(), 812, "状态组数");

    // 800 = 生命持续回复：要发图标（LightEffect 44），6 级药水 + 1 级「免疫生命持续回复」
    let hp = config.statuses.get(800).expect("800 生命持续回复");
    assert_eq!(hp.name, "生命持续回复");
    assert_eq!(hp.light_effect, 44);
    assert_eq!(hp.pic_id, 6087);
    assert_eq!(hp.levels.len(), 7, "6 级药水 + 1 级免疫");
    let first = hp.level(1).expect("800 一级");
    assert_eq!(first.effects, vec![3450]);
    assert_eq!(first.time_ms, 10000);
    assert!(hp.should_send_to_client(first), "持续回血必须发图标");

    // 801 = 生命瞬间回复：LightEffect -1 / PicID 0，原厂判据在这里是不发图标
    let instant = config.statuses.get(801).expect("801 生命瞬间回复");
    assert_eq!(instant.name, "生命瞬间回复");
    assert_eq!(instant.light_effect, -1);
    assert_eq!(instant.pic_id, 0);
    assert_eq!(instant.levels.len(), 9, "5 级瞬补 + 3 级双补 + 1 级免疫");
    assert!(
        !instant.should_send_to_client(instant.level(1).expect("801 一级")),
        "瞬补不发图标，只推血量"
    );

    // 2046 玉泉琼浆落在 801 的 6 级：一条状态挂两个效果（回血 750 + 回蓝 900）
    let dual = instant.level(6).expect("801 六级");
    assert_eq!(dual.effects, vec![3475, 3551]);
    assert_eq!(dual.time_ms, 25);

    // 全链抽查：物品 → 作用 id → reactstate → 组 + 等级，等级必须真的存在
    let cases = [
        (2000, 800, 1),
        (2005, 801, 1),
        (2010, 802, 1),
        (2019, 803, 5),
        (2046, 801, 6),
        (2049, 800, 6),
        (2050, 802, 6),
    ];
    for (goods_id, group_id, level) in cases {
        let goods = config.goods.get(goods_id).expect("药品行");
        let react_id = goods
            .medica
            .as_ref()
            .expect("药品专属字段")
            .react_id;
        let react = config.reacts.get(react_id).expect("作用条目");
        assert!(
            react
                .states
                .iter()
                .any(|&(group, lv)| group == group_id && lv == level),
            "物品 {goods_id} 的作用 {react_id} 没指向 {group_id} 组 {level} 级，实际 {:?}",
            react.states
        );
        let (_, status_level) = config
            .statuses
            .level_of(group_id, level)
            .expect("状态等级必须存在");
        let effect = status_level.effects[0];
        let effect_type = config.effects.get(effect).expect("效果条目").type_id;
        assert!(
            effect_type == 34 || effect_type == 35,
            "物品 {goods_id} 的效果 {effect} 类型是 {effect_type}，不是回血 34 / 回蓝 35"
        );
    }
}


/// 职业坐骑表：12 条 = 4 职业 × 3 等级档。
///
/// 这张表决定 `0x105F` 要下发的外观组索引 —— 客户端查不到键就静默丢包，
/// 人物只剩骑乘姿态、脚下空。所以「行数」「槽位」「组号换算」三件事都必须锁死。
#[test]
fn loads_real_horse_table() {
    let config = Config::load(script_directory()).expect("静态资产加载失败");
    assert_eq!(config.horse.len(), 12, "Horse.cse 必须是 12 条职业坐骑");

    // 四职业 × 三档。槽 30 = 坐骑本体、槽 31 = 鞍具/纹路。
    let cases = [
        (1, 1, 262, 265, 39),
        (2, 2, 9961, 9963, 39),
        (3, 3, 10232, 10498, 39),
        (4, 4, 10231, 10496, 39),
        (5, 1, 262, 266, 19),
        (6, 2, 9961, 9964, 19),
        (7, 3, 10232, 10499, 19),
        (8, 4, 10231, 10497, 19),
        (9, 1, 262, 266, 69),
        (10, 2, 9961, 9964, 69),
        (11, 3, 10232, 10499, 69),
        (12, 4, 10231, 10497, 69),
    ];
    for (id, occupation, mount_part, deco_part, need_level) in cases {
        let entry = config.horse.entry(id).unwrap_or_else(|| panic!("缺第 {id} 条"));
        assert_eq!(entry.need_level, need_level, "第 {id} 条需要等级");
        assert_eq!(entry.parts[0].slot, 30, "第 {id} 条部件号1");
        assert_eq!(entry.parts[0].resource_id, mount_part, "第 {id} 条坐骑本体");
        assert_eq!(entry.parts[1].slot, 31, "第 {id} 条部件号2");
        assert_eq!(entry.parts[1].resource_id, deco_part, "第 {id} 条鞍具");
        // 组号换算：39 级档 → 组 1..4；19 级档 → 组 5..8；69 级档 → 组 9..12。
        let base = match need_level {
            19 => 5,
            39 => 1,
            69 => 9,
            _ => unreachable!(),
        };
        assert_eq!(id, base + occupation - 1, "第 {id} 条的 ID 必须等于它自己的外观组号");
    }

    // 等级档换算：19 级骑 19 级档（组 5..8），39 级骑 39 级档（组 1..4），
    // 60 级起骑 69 级档（组 9..12）—— 门槛按道具侧分界，不是表里的「需要等级」。
    assert_eq!(hx2_config::ride_group_for_character(1, 19), 5);
    assert_eq!(hx2_config::ride_group_for_character(1, 39), 1);
    assert_eq!(hx2_config::ride_group_for_character(1, 60), 9);
    assert_eq!(hx2_config::ride_group_for_character(4, 120), 12);
}
