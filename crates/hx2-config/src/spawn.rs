//! 刷怪点表（哪张图、哪个坐标、刷哪只怪）。
//!
//! 官方原件的来源是 mapinfor.res 里每张图的 `monstercreater = scp\\<图名>.res`，
//! 但**这批 .res 一个都不存在**：`Server1/Scp` 的 80 个文件里没有 db.res / klc2.res /
//! xyc2.res ……（81 个引用无一命中），客户端也没有 Scp 目录。所以这里的数据源是
//! 前人伪服的 `generated/monster_spawns.json`（24 条，全在图 1），由
//! `temp/import_spawns.py` 转成 CSV。
//!
//! ponytail: 这份表是伪服手工围着出生点 (150,285) 摆的，**不是官方排布**；
//! 好消息是格式完全对齐（template_id 对得上 monster.cse，坐标/朝向是客户端接受的）。
//! 拿到真表（解 db.res 或 pke）就换文件，代码不用动。

use crate::table::Table;

/// 刷怪点上配的行为模式（配置层）。
///
/// 运行时用的是 [`hx2_world::Behavior`]，但 hx2-config 只依赖 hx2-proto，
/// 不能反向依赖 hx2-world —— 那会成循环。所以这里放一份纯数据的同名枚举，
/// 由 server 层（`session::world_tick`）翻译成运行时行为。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnBehavior {
    /// 原地不动。功能 NPC 的默认值。
    Idle,
    /// 出生点附近随机踱步。普通怪的默认值。
    Wander,
    /// 绕出生点方形巡逻。守卫用。
    Patrol,
}

impl SpawnBehavior {
    /// 从 CSV 单元格解析。认 `idle/wander/patrol` 与 `0/1/2` 两种写法。
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "idle" | "0" => Some(Self::Idle),
            "wander" | "1" => Some(Self::Wander),
            "patrol" | "2" => Some(Self::Patrol),
            _ => None,
        }
    }
}

/// 一个刷怪点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonsterSpawn {
    pub map_id: i32,
    pub template_id: u32,
    pub x: i16,
    pub y: i16,
    pub direction: u32,
    /// 怪名的 GBK 原始字节。协议层直接写进 CMonster 上下文，
    /// 不能走 UTF-8 —— Rust 没有内置 GBK 编码，所以导入时就把字节留成 hex。
    pub name_gbk: Vec<u8>,
    /// 行为模式。None = 用默认值（怪物 Wander / NPC Idle）。
    pub behavior: Option<SpawnBehavior>,
    /// 巡逻半径（格）。只有 `Patrol` 用；0 = 用默认值。
    pub patrol_radius: i16,
    /// 移动速度（100~1000）。**NPC 表专用**，怪物表不写这一列。
    ///
    /// `None` = 没填或填 0，走默认：NPC 用 100（慢走），怪物用模板 `movespeed × 100`。
    /// 加这一列是为了把「NPC 的走路速度」和「怪物的战斗速度」分成两套语义 ——
    /// `monster.cse` 的 `movespeed` 是给打架用的（4 档 = 玩家跑速），NPC 巡逻借用它会跑起来。
    pub move_speed: Option<i16>,
    /// 移动模式：0 走 / 1 跑 / 2 坐（客户端属性 39，落在怪物公共上下文 `+0x30`）。
    ///
    /// 客户端 `CMonster::SetPropNum` 把它存进对象 `+64`（上下文 `+0x30`），
    /// 由 `CMonsterView` 的 `SetMoveType` 分派到三套步长/帧时长表。
    /// `None` = 用默认：NPC 走（0），怪物跑（1）。
    pub move_mode: Option<u8>,
    /// 移速等级 0~8（客户端属性 40，落在怪物公共上下文 `+0x34`，客户端 clamp 到 0..8）。
    ///
    /// 客户端拿它选帧时长表（`BasicSys!sub_1003A1F0` 一族），决定动画快慢；
    /// 和服务端的 `move_speed`（发包间隔 `100000/speed`）是两套东西，必须配对。
    /// `None` = 用默认：NPC 走（3），怪物跑（6）。
    pub speed_level: Option<u8>,
    /// 对角线巡逻的另一个端点（格）。两个都填就在「出生点 ↔ 这个点」
    /// 之间沿对角线来回走，`patrol_radius` 失效。
    pub patrol_x2: Option<i16>,
    pub patrol_y2: Option<i16>,
    /// 巡逻点序列（格坐标），格式 `x,y;x,y;...`，按顺序循环。
    /// 空 = 不用多点巡逻（回落到 patrol_x2 对角线或半径正方形）。
    pub patrol_points: Vec<(i16, i16)>,
    /// 面板等级（1 基）覆盖。None = 用模板 `monster.cse` 的 `level + 1`。
    pub level: Option<i32>,

    /// 每格发包间隔（毫秒）。**这是服务端唯一能控的移动节奏旋钮。**
    ///
    /// 客户端怪物动画帧时长是写死的（`m_nMoveSpeed` 恒 1000，因为怪物不走
    /// 属性同步），服务端只能决定「隔多久发下一条坐标包」：
    /// - 比客户端动画短 → 动画没播完就被摆走（抽搐）
    /// - 比客户端动画长 → 走完停住（跑停跑停）
    /// - 等于客户端动画 → 连续移动
    ///
    /// `None` = 回退到 `100000 / move_speed`（旧行为）。
    pub step_ms: Option<u32>,

    /// 诊断列：把 `move_speed` 写到 68 字节怪物上下文的哪个字节偏移（4 字节 i32）。
    ///
    /// 0/None = 不写。`0x30` 已确认是属性 39（移动模式），速度字段的真实偏移还没定，
    /// 用这列逐个扫。找到之后这一列就删掉，改成固定偏移。
    pub nms_offset: Option<i32>,
}

#[derive(Debug, Default)]
pub struct SpawnTable {
    entries: Vec<MonsterSpawn>,
}

impl SpawnTable {
    /// 读 CSV。缺列的行直接跳过（手工维护的表容易多打一列），不整体报错。
    pub fn from_table(table: &Table) -> Self {
        let mut entries = Vec::with_capacity(table.row_count());
        for index in 0..table.row_count() {
            let (Some(map_id), Some(template_id)) = (
                table.numeric(index, "map_id"),
                table.numeric(index, "template_id"),
            ) else {
                continue;
            };
            let x = table.numeric(index, "x").unwrap_or_default();
            let y = table.numeric(index, "y").unwrap_or_default();
            entries.push(MonsterSpawn {
                map_id: map_id as i32,
                template_id: template_id as u32,
                x: x as i16,
                y: y as i16,
                direction: table.numeric(index, "direction").unwrap_or_default() as u32,
                name_gbk: table
                    .cell(index, "name_gbk_hex")
                    .and_then(decode_hex)
                    .unwrap_or_default(),
                behavior: table
                    .cell(index, "behavior")
                    .and_then(SpawnBehavior::parse),
                patrol_radius: table
                    .numeric(index, "patrol_radius")
                    .unwrap_or_default() as i16,
                move_speed: table
                    .numeric(index, "move_speed")
                    .filter(|value| *value > 0)
                    .map(|value| value as i16),
                move_mode: table
                    .numeric(index, "move_mode")
                    .map(|value| value.clamp(0, 3) as u8),
                speed_level: table
                    .numeric(index, "speed_level")
                    .map(|value| value.clamp(0, 8) as u8),
                patrol_x2: table.numeric(index, "patrol_x2").map(|value| value as i16),
                patrol_y2: table.numeric(index, "patrol_y2").map(|value| value as i16),
                patrol_points: table
                    .cell(index, "patrol_points")
                    .map(parse_patrol_points)
                    .unwrap_or_default(),
                level: table
                    .numeric(index, "level")
                    .filter(|value| *value > 0)
                    .map(|value| value as i32),
                step_ms: table
                    .numeric(index, "step_ms")
                    .filter(|value| *value > 0)
                    .map(|value| value as u32),
                nms_offset: table
                    .numeric(index, "nms_offset")
                    .filter(|value| *value > 0)
                    .map(|value| value as i32),
            });
        }
        Self { entries }
    }

    /// 某张图上的全部刷怪点。
    pub fn for_map(&self, map_id: i32) -> impl Iterator<Item = &MonsterSpawn> {
        self.entries.iter().filter(move |spawn| spawn.map_id == map_id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &MonsterSpawn> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 把 `b8c9bfdd` 这种十六进制串解成字节。长度为奇数或含非十六进制字符就返回 None。
fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    let bytes = text.as_bytes();
    if bytes.is_empty() || bytes.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks(2) {
        let pair = std::str::from_utf8(chunk).ok()?;
        out.push(u8::from_str_radix(pair, 16).ok()?);
    }
    Some(out)
}

/// 解析 `x,y;x,y;...` 形式的巡逻点序列。无效片段跳过，空串返回空 vec。
fn parse_patrol_points(text: &str) -> Vec<(i16, i16)> {
    text.split(';')
        .filter_map(|pair| {
            let mut parts = pair.split(',');
            let x = parts.next()?.trim().parse::<i16>().ok()?;
            let y = parts.next()?.trim().parse::<i16>().ok()?;
            Some((x, y))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;

    const SAMPLE: &str = "map_id,template_id,x,y,direction,name_gbk_hex\n\
                         地图编号,怪物模板,坐标x,坐标y,朝向,名字GBK十六进制\n\
                         1,1,132,284,0,b8c9bfddcaf7d1fd\n\
                         1,2,140,270,1,d0dcb9d6\n\
                         9,7,10,20,3,\n";

    #[test]
    fn groups_spawns_by_map() {
        let parsed = table::parse(SAMPLE).expect("解析失败");
        let spawns = SpawnTable::from_table(&parsed);
        assert_eq!(spawns.len(), 3);
        let map_one: Vec<_> = spawns.for_map(1).collect();
        assert_eq!(map_one.len(), 2);
        assert_eq!(map_one[0].template_id, 1);
        assert_eq!((map_one[0].x, map_one[0].y), (132, 284));
        assert_eq!(spawns.for_map(9).next().unwrap().direction, 3);
        assert_eq!(spawns.for_map(42).count(), 0);
        // 干枯树妖的 GBK 字节；空 hex 的解成空名字而不是崩。
        assert_eq!(map_one[0].name_gbk, vec![0xb8, 0xc9, 0xbf, 0xdd, 0xca, 0xf7, 0xd1, 0xfd]);
        assert_eq!(spawns.for_map(9).next().unwrap().name_gbk, Vec::<u8>::new());
    }

    #[test]
    fn decode_hex_rejects_bad_input() {
        assert_eq!(decode_hex("00ff"), Some(vec![0x00, 0xff]));
        assert_eq!(decode_hex("0f0"), None);
        assert_eq!(decode_hex("zz"), None);
        assert_eq!(decode_hex(""), None);
    }

    #[test]
    fn skips_rows_without_ids() {
        let text = "map_id,template_id,x,y,direction\n\
                    a,b,c,d,e\n\
                    ,2,3,4,5\n\
                    1,2,3,4,5\n";
        let parsed = table::parse(text).expect("解析失败");
        assert_eq!(SpawnTable::from_table(&parsed).len(), 1);
    }

    #[test]
    fn patrol_points_parse() {
        assert_eq!(parse_patrol_points("10,20;30,40;50,60"), vec![(10, 20), (30, 40), (50, 60)]);
        assert_eq!(parse_patrol_points(""), Vec::<(i16, i16)>::new());
        assert_eq!(parse_patrol_points("1,2;bad;3,4"), vec![(1, 2), (3, 4)]);
    }
}
/// 一只怪的自定义游荡范围（编辑器逐格涂出来的区域）。
///
/// 和 MonsterSpawn 分表存：范围是按「哪只怪」（地图 + 出生坐标）挂的，
/// 一只怪可能有几十上百格，塞进刷怪表会把那一行撑到几百字符、也没法局部改。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WanderArea {
    pub map_id: i32,
    pub x: i16,
    pub y: i16,
    /// 范围内的格子，按 CSV 里的顺序；服务端只关心「在不在集合里」。
    pub cells: Vec<(i16, i16)>,
}

/// 游荡范围表：monster_wander.csv，列 map_id,x,y,cells，
/// cells 是空格分隔的 x,y。没有涂过范围的怪不占行。
#[derive(Debug, Default)]
pub struct WanderTable {
    areas: std::collections::HashMap<(i32, i16, i16), WanderArea>,
}

impl WanderTable {
    pub fn from_table(table: &Table) -> Self {
        let mut areas = std::collections::HashMap::new();
        for index in 0..table.row_count() {
            let (Some(map_id), Some(x), Some(y)) = (
                table.numeric(index, "map_id"),
                table.numeric(index, "x"),
                table.numeric(index, "y"),
            ) else {
                continue;
            };
            let cells = table
                .cell(index, "cells")
                .map(parse_cells)
                .unwrap_or_default();
            if cells.is_empty() {
                continue;
            }
            let area = WanderArea {
                map_id: map_id as i32,
                x: x as i16,
                y: y as i16,
                cells,
            };
            areas.insert((area.map_id, area.x, area.y), area);
        }
        Self { areas }
    }

    /// 按出生点反查。没涂过范围返回 None，调用方回退到默认的半径游荡。
    pub fn get(&self, map_id: i32, x: i16, y: i16) -> Option<&WanderArea> {
        self.areas.get(&(map_id, x, y))
    }

    pub fn len(&self) -> usize {
        self.areas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.areas.is_empty()
    }
}

/// 解析 "12,34 13,34 14,35" 形式的格子串；坏单元格丢掉，不整体报错。
fn parse_cells(text: &str) -> Vec<(i16, i16)> {
    let mut cells = Vec::new();
    for part in text.split_whitespace() {
        let mut it = part.split(',');
        let (Some(x), Some(y)) = (it.next(), it.next()) else {
            continue;
        };
        let (Ok(x), Ok(y)) = (x.trim().parse::<i16>(), y.trim().parse::<i16>()) else {
            continue;
        };
        cells.push((x, y));
    }
    cells
}
