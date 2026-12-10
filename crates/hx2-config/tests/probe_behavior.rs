//! 临时探针：确认 npc_spawns.csv 的 behavior 列能被解析出来。跑完删。
use std::path::PathBuf;

fn script_directory() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // crates/
    path.pop(); // server/
    path.push("data");
    path.push("Scp");
    path
}

#[test]
fn probe_behavior_column() {
    let text = std::fs::read_to_string(script_directory().join("npc_spawns.csv"))
        .expect("读不到 npc_spawns.csv");
    let table = hx2_config::table::parse(&text).expect("解析失败");
    println!("列数={} 行数={}", table.column_count(), table.row_count());
    println!("column_index(behavior) = {:?}", table.column_index("behavior"));
    println!("column_index(patrol_radius) = {:?}", table.column_index("patrol_radius"));
    for index in 0..table.row_count() {
        let map_id = table.numeric(index, "map_id");
        if map_id != Some(8) && map_id != Some(10) {
            continue;
        }
        let cell = table.cell(index, "behavior");
        let radius = table.numeric(index, "patrol_radius");
        if cell.is_some_and(|text| !text.trim().is_empty()) {
            println!("行{} map={:?} behavior={:?} radius={:?} tpl={:?}",
                index, map_id, cell, radius, table.numeric(index, "template_id"));
        }
    }

    let spawn_table = hx2_config::SpawnTable::from_table(&table);
    println!("SpawnTable 条数 = {}", spawn_table.len());
    for spawn in spawn_table.iter() {
        if spawn.behavior.is_some() {
            println!("  有行为的站位: map={} tpl={} ({},{}) behavior={:?} radius={}",
                spawn.map_id, spawn.template_id, spawn.x, spawn.y,
                spawn.behavior, spawn.patrol_radius);
        }
    }
}