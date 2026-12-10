//! 临时工具：导出装备模板的「最大耐久上限」，给 `temp/q_fix_goods.py` 修存档用。
//!
//! 运行：`cargo run -p hx2-config --example dump_endure > ../temp/goods_endure.csv`
//! 输出列：`goods_id,class,name,durability_max`（逗号分隔，名字里可能有逗号，按最后一个逗号切）。

fn main() {
    let config = match hx2_config::Config::load("data/Scp") {
        Ok(config) => config,
        Err(error) => {
            eprintln!("加载配置失败: {error}");
            std::process::exit(1);
        }
    };
    for goods_id in 0..40_000 {
        let Some(prop) = config.goods.get(goods_id) else {
            continue;
        };
        let durability = prop
            .equip
            .as_ref()
            .map_or(0, |equip| equip.durability_max);
        println!("{goods_id},{},{},{durability}", prop.class, prop.name);
    }
}
