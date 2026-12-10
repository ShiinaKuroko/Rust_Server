//! 地图信息表（`scp/mapinfor.res`）。
//!
//! 表结构：隐式根 → `Object 所有地图` → 每个地图一个 `Object 名字:map = N`。
//! 注意 `= N` 是脚本内对象编号，**不是**地图 ID；真正的地图 ID 在 `mapid` 字段里。
//!
//! 字段名以发布版为准（`staticrelivepoint` / `redstaticrelivepoint` / `monstercreater`），
//! 2009 源码里的 `StaticReliveP_Red` 那套名字是旧代，对不上。

use crate::res::ResObject;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapEntry {
    /// 脚本里的对象编号（`Object 断壁谷:map = 2` 的 2）。
    pub object_id: i64,
    pub object_name: String,
    /// 真正的地图 ID（`mapid` 字段）。
    pub map_id: i32,
    pub map_name: String,
    /// `mapsizetile = 251,380`，单位是 tile。
    pub size_tiles: (i32, i32),
    /// `landfallpoint = 180, 238`，出生落点。
    pub landfall: (i32, i32),
    /// `staticrelivepoint = 1, 150, 285`，第一项是地图 ID，后两项是坐标。
    pub relive: (i32, i32),
    pub map_file: String,
    pub monster_creater: String,
    /// `applyserver = 1` 才由服务端托管。
    pub apply_server: bool,
    pub is_open: bool,
}

#[derive(Debug, Default, Clone)]
pub struct MapInfor {
    entries: Vec<MapEntry>,
    by_map_id: HashMap<i32, usize>,
}

/// 递归收集带 `mapid` 属性的对象。
///
/// 单独拎出来是因为地图对象不保证平铺在「所有地图」下，也可能没有 `:map` 后缀。
fn collect_map_objects<'a>(object: &'a ResObject, out: &mut Vec<&'a ResObject>) {
    if object.prop("mapid").is_some() {
        out.push(object);
    }
    for child in &object.children {
        collect_map_objects(child, out);
    }
}

impl MapInfor {
    /// 从解析好的对象树里取地图。
    ///
    /// 找不到 `所有地图` 分组时返回空表而不是报错 —— 缺表本身由上层决定怎么处理
    /// （原版 `ConfigMapInfor` 加载失败会 `return FALSE`，但那是它自己的策略）。
    pub fn from_res(root: &ResObject) -> Self {
        let Some(group) = root.find_descendant("所有地图") else {
            return Self::default();
        };

        // 不能按 `kind == "map"` 过滤：`Object 北郡一 = 9` 这种写法没有 `:map` 后缀，
        // kind 是 None，会被整条丢掉。实测 mapinfor.res 有 108 张图，按 kind 过滤只剩 79 张，
        // 北郡一（mapid=8）正好落在丢掉的那 29 张里，于是建图时走了 (256,256) 兜底，
        // 出生点 y=337 直接越界，九宫格查不到任何实体。
        // 判据改成「有没有 mapid 属性」，并且递归整棵子树（地图对象可能嵌在子分组里）。
        let mut candidates = Vec::new();
        collect_map_objects(group, &mut candidates);

        let mut entries = Vec::new();
        for object in candidates {
            let Some(map_id) = object.prop_i32("mapid") else {
                continue;
            };
            let size = object.prop_i32_list("mapsizetile");
            let landfall = object.prop_i32_list("landfallpoint");
            let relive = object.prop_i32_list("staticrelivepoint");

            entries.push(MapEntry {
                object_id: object.id.unwrap_or_default(),
                object_name: object.name.clone(),
                map_id,
                map_name: object
                    .prop("mapname")
                    .unwrap_or(&object.name)
                    .to_string(),
                size_tiles: (
                    size.first().copied().unwrap_or_default(),
                    size.get(1).copied().unwrap_or_default(),
                ),
                landfall: (
                    landfall.first().copied().unwrap_or_default(),
                    landfall.get(1).copied().unwrap_or_default(),
                ),
                relive: (
                    relive.get(1).copied().unwrap_or_default(),
                    relive.get(2).copied().unwrap_or_default(),
                ),
                map_file: object.prop("mapfile").unwrap_or_default().to_string(),
                monster_creater: object.prop("monstercreater").unwrap_or_default().to_string(),
                apply_server: object.prop_i32("applyserver").is_some_and(|flag| flag != 0),
                is_open: object.prop_i32("open").is_some_and(|flag| flag != 0),
            });
        }

        let by_map_id = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.map_id, index))
            .collect();

        Self {
            entries,
            by_map_id,
        }
    }

    /// 剔除 `mapfile` 在 `map_directory` 下找不到的图，返回被剔除的地图 ID。
    ///
    /// `mapfile` 就是客户端 `Data/map/<名字>.map` 的文件名。客户端拿不到这个文件会
    /// `Load Map FAILED!` 然后退出，所以服务端不该把玩家送进这种图。
    /// 服务端自己**不需要**地形文件（[`crate::MapEntry::size_tiles`] 就够建九宫格），
    /// 这个检查纯粹是「别让客户端加载它没有的图」。
    ///
    /// 目录不存在时由调用方决定不调用本方法；这里假定目录已存在。
    pub fn retain_map_files_existing(&mut self, map_directory: &Path) -> Vec<i32> {
        let mut dropped = Vec::new();
        self.entries.retain(|entry| {
            let exists = map_directory.join(&entry.map_file).is_file();
            if !exists {
                dropped.push(entry.map_id);
            }
            exists
        });
        self.by_map_id = self
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.map_id, index))
            .collect();
        dropped
    }

    pub fn get(&self, map_id: i32) -> Option<&MapEntry> {
        self.by_map_id
            .get(&map_id)
            .and_then(|index| self.entries.get(*index))
    }

    pub fn iter(&self) -> impl Iterator<Item = &MapEntry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    #[test]
    fn reads_map_ids_not_object_ids() {
        let text = r#"
Object 所有地图 = 1
{
	Object 断壁谷:map = 2
	{
		applyserver = 1
		open = 1
		mapid = 1
		mapname = 断壁谷
		mapfile = db.map
		monstercreater = scp\db.res
		staticrelivepoint = 1, 150, 285
		mapsizetile = 251,380
		landfallpoint = 180, 238
	}
	Object 昆仑:map = 3
	{
		applyserver = 4
		open = 0
		mapid = 2
		mapsizetile = 401,605
		landfallpoint = 835, 517
	}
}
"#;
        let root = res::parse(text).expect("解析失败");
        let table = MapInfor::from_res(&root);
        assert_eq!(table.len(), 2);

        let valley = table.get(1).expect("mapid=1 应当存在");
        assert_eq!(valley.object_id, 2, "对象编号不是地图 ID");
        assert_eq!(valley.object_name, "断壁谷");
        assert_eq!(valley.size_tiles, (251, 380));
        assert_eq!(valley.landfall, (180, 238));
        assert_eq!(valley.relive, (150, 285), "relive 第一项是地图 ID，要跳过");
        assert_eq!(valley.monster_creater, r"scp\db.res");
        assert!(valley.apply_server);
        assert!(valley.is_open);

        let kunlun = table.get(2).expect("mapid=2 应当存在");
        assert!(kunlun.apply_server);
        assert!(!kunlun.is_open);
    }

    #[test]
    fn drops_maps_without_client_terrain_file() {
        let text = r#"
Object 所有地图 = 1
{
	Object 有地形:map = 2
	{
		mapid = 1
		mapfile = db.map
		mapsizetile = 251,380
	}
	Object 没地形:map = 3
	{
		mapid = 275
		mapfile = shd.map
		mapsizetile = 200,200
	}
}
"#;
        let root = res::parse(text).expect("解析失败");
        let mut table = MapInfor::from_res(&root);
        assert_eq!(table.len(), 2);

        let directory = std::env::temp_dir().join("hx2-mapinfor-retain-test");
        std::fs::create_dir_all(&directory).expect("建临时目录失败");
        std::fs::write(directory.join("db.map"), b"x").expect("写临时文件失败");

        let dropped = table.retain_map_files_existing(&directory);
        assert_eq!(dropped, vec![275], "只有 shd.map 缺地形");
        assert_eq!(table.len(), 1);
        assert!(table.get(1).is_some(), "留下的图仍要能按 map_id 查到");
        assert!(table.get(275).is_none(), "剔掉的图不能再被查到");

        std::fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn missing_group_yields_empty_table() {
        let root = res::parse("Object 别的 = 1\n{\n\ta = 1\n}\n").unwrap();
        assert!(MapInfor::from_res(&root).is_empty());
    }

    #[test]
    fn object_without_mapid_is_skipped() {
        let text = "Object 所有地图 = 1\n{\n\tObject 坏数据:map = 9\n\t{\n\t\tmapname = 空\n\t}\n}\n";
        let root = res::parse(text).unwrap();
        assert!(MapInfor::from_res(&root).is_empty());
    }
}
