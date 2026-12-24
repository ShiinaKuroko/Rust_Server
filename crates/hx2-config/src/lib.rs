//! HX2 配置表层（静态资产）。
//!
//! 官方脚本两种文法，各对应一个模块：
//!
//! | 模块 | 对应源码 | 输入 |
//! |---|---|---|
//! | [`res`] | `SrcKernel/ResMgr/ResDecoder.cpp:107-294` | `.res` / `.scp` 对象树 |
//! | [`table`] | `SrcKernel/ResMgr/ScriptAdapterCSV.cpp` | `.cse` / `.csv` 表格 |
//!
//! 官方原件是 GBK + XOR 混淆；[`obfuscation`] 保留解密能力（换版本导入新表时用），
//! 但运行期读的是 `server/data/` 里的明文 UTF-8 —— 转码只发生在
//! `tools/rustgen/import_script.py` 这一处边界。
//!
//! 加载分两层：
//!
//! - [`ScriptTables`] 把目录里**所有**脚本装进内存，业务侧按文件名取（`table` / `objects`）；
//! - [`Config`] 在其上给少数几张表加强类型视图（地图、怪物、刷怪点）。
//!
//! 联调时客户端需要新表：把文件导入 `server/data/Scp/`（`import_script.py --tables …`），
//! 在 `session.rs` 里 `config.scripts.table("Xxx.cse")` 就能用，不需要改本 crate。

pub mod clan_skill;
pub mod effect;
pub mod exp_degression;
pub mod goods;
pub mod horse;
pub mod mapinfor;
pub mod monster;
pub mod obfuscation;
pub mod react;
pub mod res;
pub mod scripts;
pub mod skill_v2;
pub mod status;
pub mod cold_time;
pub mod skill;
pub mod skill_pick;
pub mod shop;
pub mod spawn;
pub mod table;
pub mod task;
pub mod train;

pub use clan_skill::{ClanSkillDef, ClanSkillLevel, ClanSkillTable};
pub use effect::{EffectEntry, EffectTable};
pub use skill_v2::{SkillV2Def, SkillV2Level, SkillV2Table};
pub use task::{
    TaskCategory, TaskDef, TaskDropRule, TaskObjective, TaskPrereq, TaskReward, TaskTable,
    TaskText, TaskWaypoint,
};
pub use train::{shenmo_occupation, TrainBranchProp, TrainLevelRow, TrainTable};
pub use exp_degression::ExpDegressionTable;
pub use goods::{EquipProp, GoodsProp, GoodsTable, MedicaProp};
pub use horse::{
    ride_group_for_character, ride_tier_for_level, HorseTable, RidePart, RideVisual,
    RIDE_GROUP_MAX, RIDE_OCCUPATION_MAX, RIDE_OCCUPATION_MIN, RIDE_TIER_BASE_GROUP,
    RIDE_TIER_MIN_LEVEL,
};
pub use mapinfor::{MapEntry, MapInfor};
pub use monster::{MonsterTable, MonsterTemplate};
pub use obfuscation::{decode_script_file, decrypt_obfuscated};
pub use react::{ReactEntry, ReactTable};
pub use res::{ResError, ResObject};
pub use scripts::{ScriptFile, ScriptTables};
pub use status::{StatusGroup, StatusLevel, StatusTable};
pub use cold_time::{ColdTimeEntry, ColdTimeTable};
pub use skill::{Skill, SkillLevel, SkillTable};
pub use shop::{ShopEntry, ShopTable};
pub use spawn::{MonsterSpawn, SpawnBehavior, SpawnTable, WanderArea, WanderTable};
pub use table::{Table, TableError, TableRow};

use std::path::{Path, PathBuf};

/// 一次加载所有静态资产。
#[derive(Debug, Default)]
pub struct Config {
    pub map_infor: MapInfor,
    pub monster: MonsterTable,
    /// 刷怪点。官方排布表（scp\\db.res 那一批）在发布包里一个都没有，
    /// 所以这份是可选的：文件不存在就当空表，服务端照常起。
    pub spawn: SpawnTable,
    /// NPC 站点。来源是伪服的 NPC坐标.txt（官方那张表同样不在发布包里），
    /// 名字已经按 monster.cse 的 name 列反查成模板 ID，客户端本地有对应模型。
    pub npc: SpawnTable,
    /// 游荡范围。编辑器逐格涂出来的区域，按 (地图, 出生 x, 出生 y) 挂到怪身上。
    /// 没涂过的怪不占行，运行时回退到出生点周围的半径游荡。
    pub wander: WanderTable,
    pub scripts: ScriptTables,  // 整个脚本目录的通用视图：`scripts.table("skill.res")` 之类。
    pub goods: GoodsTable,  // 四张物品表合并后的总表（Equipment / Medicament / Valuables / Warrant）。
    pub skill: SkillTable,  // 四职业技能表，冷却已经按 `ColdTime.res` 接好（`combat_dps` 可以直接用）。
    /// 经验递减：怪与玩家等级差多少时给几成经验。缺表时是空表（恒按满经验）。
    pub exp_degression: ExpDegressionTable,
    /// 效果表：装备词条的唯一数据源。缺表时是空表（词条全部算 0）。
    pub effects: EffectTable,
    /// 作用表：物品效果的入口（物品表「作用id」列 → 这台表的 reactid）。缺表时是空表。
    pub reacts: ReactTable,
    /// 状态表：状态组的定义（作用表 reactstate 引用的 ID → 时长 / 效果 / 图标）。缺表时是空表。
    pub statuses: StatusTable,
    /// 商店表：哪个 NPC 卖哪些货（`npc_shop.res`，官方原件）。缺表时是空表，所有 NPC 都当普通对话。
    pub shop: ShopTable,
    /// 职业坐骑表（`Horse.cse`，12 条）。缺表时是空表 —— 骑乘系统整体关闭，
    /// 右键灵笛只扣数量、不上骑（比下发一个错误外观组把人物搞成「脚下空」安全）。
    pub horse: HorseTable,
    /// 神魔修验常驻成长表（`client/5ec38845_train_add_prop.cse`）。
    pub train: TrainTable,
    /// 神魔技能树（`SkillV2.res`）。
    pub skill_v2: SkillV2Table,
    /// 氏族/修炼 8 项被动技能（`client/d63fd889_skill_require.res`）。
    pub clan_skill: ClanSkillTable,
    /// 任务配置表（`tasks.res`）。
    pub tasks: TaskTable,
}

impl Config {
    pub fn load(directory: impl AsRef<Path>) -> Result<Self, ConfigError> {  // `directory` 是明文脚本目录（`server/data/Scp`）。
        let directory = directory.as_ref();

        // 一次扫完整个目录：强类型视图和业务侧的按需取用共用同一份解析结果。
        let mut scripts = ScriptTables::load_directory(directory);
        // 客户端独有、服务端原来没有的表：2026-11-23 从客户端 `Data/Pke` 导入的 56 个包，
        // 落在 `client/` 子目录（顶层不递归，所以单独装一次）。1 MiB 以上的跳过不装，
        // 目前只有 `2bf9c166_xiuyan_goods.cse`（12 MB 修验配方，对应系统还没做）。
        let skipped_client_tables = scripts.load_extra(&directory.join("client"), 1 << 20);
        for (name, reason) in scripts.failures() {
            eprintln!("[hx2-config] {name} 解析失败：{reason}");
        }
        if !skipped_client_tables.is_empty() {
            eprintln!(
                "[hx2-config] 客户端表：{} 张超过 1 MiB 未自动装入，需要时用 ScriptTables::load_file 读：{}",
                skipped_client_tables.len(),
                skipped_client_tables.join(", ")
            );
        }
        eprintln!("[hx2-config] 静态资产：已装 {} 张表", scripts.len());

        let mut map_infor = {
            let root = scripts
                .objects("mapinfor.res")
                .ok_or_else(|| ConfigError::Missing(PathBuf::from("mapinfor.res")))?;
            MapInfor::from_res(root)
        };

        // 地图表里有两张图（275 尸魂殿 / 276 创神殿）客户端没有地形文件，
        // 玩家进去客户端会加载地图失败后退出。这里按客户端 Data/map 过滤一遍：
        // 目录存在就严格对齐，不存在（服务端单独部署）只警告、照旧用整张表。
        let client_map_directory = std::env::var_os("HX2_CLIENT_MAP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("hx2_local_Client/华夏Ⅱonline version.1/Data/map"));
        if client_map_directory.is_dir() {
            let dropped = map_infor.retain_map_files_existing(&client_map_directory);
            if !dropped.is_empty() {
                eprintln!(
                    "[hx2-config] 地图表：{} 张图客户端没有地形文件，已跳过：{:?}",
                    dropped.len(),
                    dropped
                );
            }
        } else {
            eprintln!(
                "[hx2-config] 地图表：找不到客户端地形目录 {}，跳过地形校验（可用 HX2_CLIENT_MAP_DIR 指定）",
                client_map_directory.display()
            );
        }

        let monster = {
            let parsed = scripts
                .table("monster.cse")
                .ok_or_else(|| ConfigError::Missing(PathBuf::from("monster.cse")))?;
            MonsterTable::from_table(parsed)
        };

        let spawn = load_spawn_table(directory, "monster_spawns.csv")?;
        let npc = load_spawn_table(directory, "npc_spawns.csv")?;
        let wander = load_wander_table(directory)?;
        if !wander.is_empty() {
            eprintln!("[hx2-config] 游荡范围：共 {} 只怪", wander.len());
        }

        // 技能表 + 冷却表：两个文件都缺时退化成一亿张空表，服务端照常起。
        let skill = {
            let mut table = scripts
                .objects("skill.res")
                .map(SkillTable::from_script)
                .unwrap_or_default();
            if let Some(root) = scripts.objects("ColdTime.res") {
                table.attach_cold_time(&ColdTimeTable::from_script(root));
            }
            table
        };
        eprintln!("[hx2-config] 技能表：共 {} 个技能", skill.skill_count());

        let goods = GoodsTable::from_scripts(&scripts);
        let goods_by_class = goods.count_by_class();
        eprintln!(
            "[hx2-config] 物品表：共 {} 条（装备 {} / 药品 {} / 物资 {} / 背包 {}）",
            goods.len(),
            goods_by_class[1],
            goods_by_class[2],
            goods_by_class[3],
            goods_by_class[4]
        );

        // 经验递减表：缺了不报错，空表按满经验结算。
        let exp_degression = scripts
            .table("ExpDegression.cse")
            .map(ExpDegressionTable::from_table)
            .unwrap_or_default();
        if exp_degression.is_empty() {
            eprintln!("[hx2-config] 经验递减表：ExpDegression.cse 缺失或为空，经验恒按满额结算");
        }

        // 效果表（客户端 EffectClient.dll 那张）：装备 13 个效果槽里存的就是它的 ID。
        // 缺表不报错，只是所有词条算 0。
        let effects = scripts
            .objects("06af63ab_effect.res")
            .map(EffectTable::from_res)
            .unwrap_or_default();
        if effects.is_empty() {
            eprintln!(
                "[hx2-config] 效果表：client/06af63ab_effect.res 缺失或为空，装备词条一律按 0 算"
            );
        } else {
            eprintln!("[hx2-config] 效果表：共 {} 条效果", effects.len());
        }

        // 作用表 + 状态表：物品效果（药品 / 卷轴 / 烟花）的入口与定义。
        // 两张表都缺时不报错，只是所有消耗品都退化成「只扣数量、没效果」。
        let reacts = scripts
            .objects("7c250ea6_medicament_react.res")
            .map(ReactTable::from_res)
            .unwrap_or_default();
        let statuses = scripts
            .objects("c1cc1110_status.res")
            .map(StatusTable::from_res)
            .unwrap_or_default();
        eprintln!(
            "[hx2-config] 作用表：{} 条作用，状态表：{} 个状态组",
            reacts.len(),
            statuses.len()
        );

        // 商店表：官方原件，47 个商店条目。缺表不报错，所有 NPC 退化成普通对话。
        let shop = scripts
            .objects("npc_shop.res")
            .map(ShopTable::from_script)
            .unwrap_or_default();
        eprintln!("[hx2-config] 商店表：{} 个商人 NPC", shop.len());

        // 职业坐骑表：只有 12 条（4 职业 × 3 等级档），但它决定 `0x105f` 要下发的
        // 外观组索引 —— 客户端查不到这个键就静默丢包，人物只剩骑乘姿态、脚下空。
        // 缺表不报错，骑乘系统整体关闭。
        let horse = scripts
            .table("Horse.cse")
            .map(HorseTable::from_table)
            .unwrap_or_default();
        if horse.is_empty() {
            eprintln!("[hx2-config] 坐骑表：Horse.cse 缺失或为空，骑乘系统关闭");
        } else {
            eprintln!("[hx2-config] 坐骑表：共 {} 条职业坐骑", horse.len());
        }

        let train = TrainTable::load_file(directory.join("client/5ec38845_train_add_prop.cse"))
            .unwrap_or_default();
        if !train.is_empty() {
            eprintln!("[hx2-config] 修验成长表：共 {} 级", train.len());
        }

        let skill_v2 = scripts
            .objects("SkillV2.res")
            .map(SkillV2Table::from_res)
            .unwrap_or_default();
        if !skill_v2.is_empty() {
            eprintln!("[hx2-config] 神魔技能表：共 {} 项", skill_v2.len());
        }

        let clan_skill = scripts
            .objects("d63fd889_skill_require.res")
            .map(ClanSkillTable::from_res)
            .unwrap_or_default();
        if !clan_skill.is_empty() {
            eprintln!("[hx2-config] 氏族修炼表：共 {} 项", clan_skill.len());
        }

        let tasks = TaskTable::load_file(directory.join("tasks.res")).unwrap_or_default();
        if !tasks.is_empty() {
            eprintln!("[hx2-config] 任务表：共 {} 个任务", tasks.len());
        }

        Ok(Self {
            map_infor,
            monster,
            spawn,
            npc,
            wander,
            scripts,
            goods,
            skill,
            exp_degression,
            effects,
            reacts,
            statuses,
            shop,
            horse,
            train,
            skill_v2,
            clan_skill,
            tasks,
        })
    }
}


/// 读游荡范围表。缺文件不是错误：没涂过任何范围时是空表。
fn load_wander_table(directory: &Path) -> Result<WanderTable, ConfigError> {
    let file_name = "monster_wander.csv";
    let path = directory.join(file_name);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WanderTable::default())
        }
        Err(source) => return Err(ConfigError::Io { path, source }),
    };
    let parsed = table::parse(&text).map_err(|source| ConfigError::Table {
        file: PathBuf::from(file_name),
        source,
    })?;
    Ok(WanderTable::from_table(&parsed))
}

/// 读一份排布表（刷怪点 / NPC 站点，两者格式相同）。
///
/// 缺文件不是错误：官方的排布表在发布包里一张都没有，这两份都是从伪服
/// 的产物导入的，换机器时可能只带了核心几张表。
fn load_spawn_table(directory: &Path, file_name: &str) -> Result<SpawnTable, ConfigError> {
    let path = directory.join(file_name);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(SpawnTable::default())
        }
        Err(source) => return Err(ConfigError::Io { path, source }),
    };
    let parsed = table::parse(&text).map_err(|source| ConfigError::Table {
        file: PathBuf::from(file_name),
        source,
    })?;
    Ok(SpawnTable::from_table(&parsed))
}

#[derive(Debug)]
pub enum ConfigError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Missing(PathBuf),  // 目录里没有这张表（或解析失败，见启动日志）。
    Res {
        file: PathBuf,
        source: ResError,
    },
    Table {
        file: PathBuf,
        source: TableError,
    },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io { path, source } => {
                write!(formatter, "读不到 {}：{}", path.display(), source)
            }
            ConfigError::Missing(file) => {
                write!(formatter, "缺表 {}（用 tools/rustgen/import_script.py 导入）", file.display())
            }
            ConfigError::Res { file, source } => {
                write!(formatter, "{} 对象树解析失败：{}", file.display(), source)
            }
            ConfigError::Table { file, source } => {
                write!(formatter, "{} 表格解析失败：{}", file.display(), source)
            }
        }
    }
}

impl std::error::Error for ConfigError {}
