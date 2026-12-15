//! 一张地图：九宫格索引 → 实体 ID 列表，外加网格挂载/摘除。

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use hx2_proto::types::POINTS;

use crate::grid::{GridId, GridMan};
use crate::thing::{Thing, ThingId};

/// 一张地图：九宫格 → 实体 ID 列表 + UID → 实体。
#[derive(Debug)]
pub struct Map {
    pub map_id: i32,
    pub grid: GridMan,
    pub(crate) cells: HashMap<GridId, Vec<ThingId>>,
    pub(crate) things: HashMap<ThingId, Thing>,
    /// 地形阻挡位图：每格 1 字节，0 可走 / 1 阻挡，行优先 y * blocks_width + x。
    ///
    /// 空 = 没加载地形（视为全图可走），与 server/data/Map/<map_id>.bin 是否存在对应。
    /// 由 set_blocks 灌入，数据来自客户端 Data/map/*.map 经 tools/gm/mapdec.py
    /// 解出的 CTile 标志（MASK_BLOCK_SURFACE | MASK_BLOCK_ITEM）。
    blocks: Vec<u8>,
    blocks_width: i32,
}

impl Map {
    pub fn new(map_id: i32, width_tiles: i32, height_tiles: i32) -> Self {
        Self {
            map_id,
            grid: GridMan::new(width_tiles, height_tiles),
            cells: HashMap::new(),
            things: HashMap::new(),
            blocks: Vec::new(),
            blocks_width: 0,
        }
    }

    /// 灌入地形阻挡位图。长度必须等于 width * height，否则整份丢弃并返回 false。
    ///
    /// width 是行宽（不是地图宽高），调用方按文件头给的 span 传进来。
    pub fn set_blocks(&mut self, width: i32, height: i32, blocks: Vec<u8>) -> bool {
        if width <= 0 || height <= 0 || blocks.len() != (width as usize) * (height as usize) {
            return false;
        }
        self.blocks = blocks;
        self.blocks_width = width;
        true
    }

    /// A* 寻路，八方向（正交 4 + 斜向 4）。
    ///
    /// 返回从 from 的下一格到 to 的格子序列（不含 from，含 to）。
    /// 没加载地形、终点不可走、或搜索超过 16384 个节点时返回 None，
    /// 调用方应当按「这次不动」处理，而不是硬走直线。
    ///
    /// 斜向必须两个正交邻居都可走才放行，否则会贴着墙角「穿」过去——
    /// 等轴测地图上客户端会把这一格画成穿过建筑，用户看到的就是瞬移。
    pub fn find_path(&self, from: POINTS, to: POINTS) -> Option<Vec<POINTS>> {
        self.find_path_avoiding(from, to, &[])
    }

    /// 同上，但把 extra_blocked 里的格子当成临时障碍。
    ///
    /// 用来绕开站在路上的玩家/别的 NPC：这些实体不在 terrain 位图里，
    /// 但 NPC 撞上去会被客户端画成重叠，看起来像卡进别人身体里。
    pub fn find_path_avoiding(
        &self,
        from: POINTS,
        to: POINTS,
        extra_blocked: &[(i16, i16)],
    ) -> Option<Vec<POINTS>> {
        if self.blocks.is_empty() || self.blocks_width <= 0 {
            return None;
        }
        if from.x == to.x && from.y == to.y {
            return Some(Vec::new());
        }
        let blocked = |point: POINTS| -> bool {
            extra_blocked
                .iter()
                .any(|(x, y)| *x == point.x && *y == point.y)
                || !self.is_walkable(point)
        };
        if blocked(to) || blocked(from) {
            return None;
        }

        let start = (from.x, from.y);
        let goal = (to.x, to.y);
        let mut open: BinaryHeap<OpenNode> = BinaryHeap::new();
        let mut came: HashMap<(i16, i16), (i16, i16)> = HashMap::new();
        let mut cost: HashMap<(i16, i16), i32> = HashMap::new();
        cost.insert(start, 0);
        open.push(OpenNode {
            estimate: octile(from, to),
            position: from,
        });

        let mut expanded = 0usize;
        let mut reached = false;
        while let Some(node) = open.pop() {
            expanded += 1;
            if expanded > 16384 {
                return None;
            }
            if (node.position.x, node.position.y) == goal {
                reached = true;
                break;
            }
            let here = match cost.get(&(node.position.x, node.position.y)) {
                Some(value) => *value,
                None => continue,
            };
            for (step_x, step_y, step_cost) in NEIGHBORS {
                let next = POINTS::new(node.position.x + step_x, node.position.y + step_y);
                if blocked(next) {
                    continue;
                }
                // 斜向不许贴墙角：两个正交邻居都得能过。
                if step_x != 0
                    && step_y != 0
                    && (blocked(POINTS::new(node.position.x + step_x, node.position.y))
                        || blocked(POINTS::new(node.position.x, node.position.y + step_y)))
                {
                    continue;
                }
                let key = (next.x, next.y);
                let tentative = here + step_cost;
                if tentative < *cost.get(&key).unwrap_or(&i32::MAX) {
                    cost.insert(key, tentative);
                    came.insert(key, (node.position.x, node.position.y));
                    open.push(OpenNode {
                        estimate: tentative + octile(next, to),
                        position: next,
                    });
                }
            }
        }

        if !reached {
            return None;
        }
        let mut path = Vec::new();
        let mut cursor = goal;
        while cursor != start {
            path.push(POINTS::new(cursor.0, cursor.1));
            cursor = *came.get(&cursor)?;
        }
        path.reverse();
        Some(path)
    }

    /// 游荡区内的寻路：只在 `cells` 与地形可走的交集里搜索（八方向，斜向不贴墙角），
    /// 站在格子上的其他实体视为临时障碍（起点除外）。返回 from 的下一格到 to 的格子序列。
    pub fn find_path_in_area(&self, from: POINTS, to: POINTS, cells: &[(i16, i16)]) -> Option<Vec<POINTS>> {
        let start = (from.x, from.y);
        let goal = (to.x, to.y);
        if start == goal {
            return Some(Vec::new());
        }
        let allowed = self.allowed_in_area(cells);
        if !allowed.contains(&start) || !allowed.contains(&goal) {
            return None;
        }
        let search = self.area_bfs(start, &allowed)?;
        if !search.dist.contains_key(&goal) {
            return None;
        }
        self.area_path_from(&search, start, goal)
    }

    /// 在游荡区内取离 from 最远（BFS 步数最多，并列取直线距离最远）的可达空闲格，
    /// 返回目标和 from 的下一格到目标的路径。起点不在区域里时先走回最近的空闲区域格。
    pub fn farthest_in_area(&self, from: POINTS, cells: &[(i16, i16)]) -> Option<(POINTS, Vec<POINTS>)> {
        let start = (from.x, from.y);
        let allowed = self.allowed_in_area(cells);
        if allowed.is_empty() {
            return None;
        }
        if !allowed.contains(&start) {
            let occupied = self.occupied_cells(start);
            let nearest = allowed
                .iter()
                .copied()
                .filter(|cell| !occupied.contains(cell))
                .min_by_key(|&(x, y)| {
                    (i32::from(x) - i32::from(from.x)).abs() + (i32::from(y) - i32::from(from.y)).abs()
                })?;
            let target = POINTS::new(nearest.0, nearest.1);
            let path = self.find_path_avoiding(from, target, &[])?;
            if path.is_empty() {
                return None;
            }
            return Some((target, path));
        }
        let search = self.area_bfs(start, &allowed)?;
        let mut best: Option<((i16, i16), usize, i32)> = None;
        for &cell in &search.order {
            if cell == start {
                continue;
            }
            let steps = *search.dist.get(&cell)?;
            let dx = i32::from(cell.0) - i32::from(start.0);
            let dy = i32::from(cell.1) - i32::from(start.1);
            let straight_distance_squared = dx * dx + dy * dy;
            let better = match best {
                None => true,
                Some((_, best_steps, best_distance)) => {
                    steps > best_steps || (steps == best_steps && straight_distance_squared > best_distance)
                }
            };
            if better {
                best = Some((cell, steps, straight_distance_squared));
            }
        }
        let (goal, _, _) = best?;
        let target = POINTS::new(goal.0, goal.1);
        let path = self.area_path_from(&search, start, goal)?;
        if path.is_empty() {
            return None;
        }
        Some((target, path))
    }

    /// 游荡区内可走的格子：既在涂色范围里，也在当前地图的地形可走位上。
    fn allowed_in_area(&self, cells: &[(i16, i16)]) -> HashSet<(i16, i16)> {
        cells
            .iter()
            .copied()
            .filter(|&(x, y)| self.is_walkable(POINTS::new(x, y)))
            .collect()
    }

    /// 当前站着实体的格子（起点除外：起点上的实体就是正在游荡的那只）。
    fn occupied_cells(&self, start: (i16, i16)) -> HashSet<(i16, i16)> {
        self.things
            .values()
            .map(|thing| (thing.tile.x, thing.tile.y))
            .filter(|&cell| cell != start)
            .collect()
    }

    /// 在游荡区内做一次 BFS（八方向，斜向不贴墙角），返回 came/dist/访问顺序。
    fn area_bfs(&self, start: (i16, i16), allowed: &HashSet<(i16, i16)>) -> Option<AreaSearch> {
        if !allowed.contains(&start) {
            return None;
        }
        let occupied = self.occupied_cells(start);
        let passable = |cell: (i16, i16)| -> bool {
            allowed.contains(&cell) && !occupied.contains(&cell)
        };
        let mut search = AreaSearch {
            came: HashMap::new(),
            dist: HashMap::new(),
            order: Vec::new(),
        };
        let mut queue = VecDeque::new();
        search.dist.insert(start, 0);
        queue.push_back(start);
        search.order.push(start);
        while let Some(here) = queue.pop_front() {
            let next_distance = search.dist.get(&here).copied().unwrap_or(0) + 1;
            for (step_x, step_y, _cost) in NEIGHBORS {
                let next = (here.0 + step_x, here.1 + step_y);
                if search.dist.contains_key(&next) || !passable(next) {
                    continue;
                }
                if step_x != 0
                    && step_y != 0
                    && (!passable((here.0 + step_x, here.1)) || !passable((here.0, here.1 + step_y)))
                {
                    continue;
                }
                search.dist.insert(next, next_distance);
                search.came.insert(next, here);
                search.order.push(next);
                queue.push_back(next);
            }
        }
        Some(search)
    }

    /// 从 BFS 结果回溯 start 到 goal 的路径（不含 start，含 goal）。
    fn area_path_from(&self, search: &AreaSearch, start: (i16, i16), goal: (i16, i16)) -> Option<Vec<POINTS>> {
        let mut path = Vec::new();
        let mut cursor = goal;
        while cursor != start {
            path.push(POINTS::new(cursor.0, cursor.1));
            cursor = *search.came.get(&cursor)?;
        }
        path.reverse();
        Some(path)
    }

    /// 这一格能不能走。
    ///
    /// 没加载地形时一律返回 true（保持旧行为：撞墙靠 move_along 失败兜底）。
    /// 加载了地形但坐标越界时返回 false，避免实体走到矩阵外面。
    pub fn is_walkable(&self, tile: POINTS) -> bool {
        if self.blocks.is_empty() || self.blocks_width <= 0 {
            return true;
        }
        if tile.x < 0 || tile.y < 0 || i32::from(tile.x) >= self.blocks_width {
            return false;
        }
        let index = (tile.y as usize) * (self.blocks_width as usize) + (tile.x as usize);
        match self.blocks.get(index) {
            Some(flag) => *flag == 0,
            None => false,
        }
    }

    /// 从 tile 开始螺旋向外找最近的可走格；找不到返回 None。
    ///
    /// 出生点/巡逻目标角落在禁区里时用它吸附出来——用户 2026-12-01 明确要求
    /// 「NPC 不可能一开始就刷新在禁区内」，宁可挪到旁边空地也不要不刷或卡墙里。
    pub fn nearest_walkable(&self, tile: POINTS, max_radius: i16) -> Option<POINTS> {
        if self.is_walkable(tile) {
            return Some(tile);
        }
        for radius in 1..=max_radius {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    // 只取这一圈的边，内圈已经试过了。
                    if dx.abs() != radius && dy.abs() != radius {
                        continue;
                    }
                    let candidate = POINTS::new(tile.x + dx, tile.y + dy);
                    if self.is_walkable(candidate) {
                        return Some(candidate);
                    }
                }
            }
        }
        None
    }

    /// 站在这一格上的实体（精确匹配 tile，不是九宫格）。
    pub fn things_at(&self, tile: POINTS) -> Vec<ThingId> {
        let grid_id = self.grid.grid_id(tile);
        self.cell_things(grid_id)
            .into_iter()
            .filter(|id| {
                self.things
                    .get(id)
                    .map(|thing| thing.tile.x == tile.x && thing.tile.y == tile.y)
                    .unwrap_or(false)
            })
            .collect()
    }

    pub fn thing(&self, id: ThingId) -> Option<&Thing> {
        self.things.get(&id)
    }

    pub fn thing_mut(&mut self, id: ThingId) -> Option<&mut Thing> {
        self.things.get_mut(&id)
    }

    pub fn len(&self) -> usize {
        self.things.len()
    }

    pub fn is_empty(&self) -> bool {
        self.things.is_empty()
    }

    /// 某个格子里所有实体（顺序不稳定，广播不依赖顺序）
    pub fn cell_things(&self, grid_id: GridId) -> Vec<ThingId> {
        self.cells.get(&grid_id).cloned().unwrap_or_default()
    }

    /// 九宫格内的所有实体（含自己），对应 `CGameWorld::Get9GridThings`。
    pub fn visible_ids(&self, tile: POINTS) -> Vec<ThingId> {
        let mut ids = Vec::new();
        for grid_id in self.grid.all_9_grid(tile) {
            ids.extend(self.cell_things(grid_id));
        }
        ids.sort();
        ids.dedup();
        ids
    }

    /// 把实体挂到它所在格子上（幂等）
    pub(crate) fn attach(&mut self, id: ThingId, tile: POINTS) {
        let grid_id = self.grid.grid_id(tile);
        let list = self.cells.entry(grid_id).or_default();
        if !list.contains(&id) {
            list.push(id);
        }
    }

    /// 把实体从它所在格子上摘掉
    pub(crate) fn detach(&mut self, id: ThingId, tile: POINTS) {
        let grid_id = self.grid.grid_id(tile);
        if let Some(list) = self.cells.get_mut(&grid_id) {
            list.retain(|item| *item != id);
            if list.is_empty() {
                self.cells.remove(&grid_id);
            }
        }
    }
}

/// A* 开放表节点：estimate 是 f = g + h，BinaryHeap 默认大顶堆，所以比较要反过来。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenNode {
    estimate: i32,
    position: POINTS,
}

/// 游荡区 BFS 的结果：每个已访问格的来源、步数和访问顺序。
struct AreaSearch {
    came: HashMap<(i16, i16), (i16, i16)>,
    dist: HashMap<(i16, i16), usize>,
    order: Vec<(i16, i16)>,
}

impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.estimate.cmp(&self.estimate)
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 八方向邻居：正交 4 个代价 10，斜向 4 个代价 14（≈10×√2）。
const NEIGHBORS: [(i16, i16, i32); 8] = [
    (1, 0, 10),
    (-1, 0, 10),
    (0, 1, 10),
    (0, -1, 10),
    (1, 1, 14),
    (1, -1, 14),
    (-1, 1, 14),
    (-1, -1, 14),
];

/// 八方向的可采纳启发式（octile）：斜着走比先直后斜更省。
fn octile(from: POINTS, to: POINTS) -> i32 {
    let dx = (i32::from(from.x) - i32::from(to.x)).abs();
    let dy = (i32::from(from.y) - i32::from(to.y)).abs();
    let (low, high) = if dx < dy { (dx, dy) } else { (dy, dx) };
    10 * high + 4 * low
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_blocks_rejects_wrong_length() {
        let mut map = Map::new(8, 64, 64);
        assert!(!map.set_blocks(4, 4, vec![0; 15]));
        assert!(!map.set_blocks(0, 4, Vec::new()));
        assert!(map.set_blocks(4, 4, vec![0; 16]));
    }

    #[test]
    fn is_walkable_defaults_to_true_without_terrain() {
        let map = Map::new(8, 64, 64);
        assert!(map.is_walkable(POINTS::new(0, 0)));
        assert!(map.is_walkable(POINTS::new(999, 999)));
    }

    #[test]
    fn is_walkable_reads_row_major_bitmap() {
        let mut map = Map::new(8, 64, 64);
        // 4x4：只有 (1,1) 和 (2,2) 可走，其余阻挡。
        let mut blocks = vec![1u8; 16];
        blocks[1 * 4 + 1] = 0;
        blocks[2 * 4 + 2] = 0;
        assert!(map.set_blocks(4, 4, blocks));
        assert!(map.is_walkable(POINTS::new(1, 1)));
        assert!(map.is_walkable(POINTS::new(2, 2)));
        assert!(!map.is_walkable(POINTS::new(0, 0)));
        assert!(!map.is_walkable(POINTS::new(1, 2)));
    }

    #[test]
    fn find_path_is_none_without_terrain() {
        let map = Map::new(8, 64, 64);
        assert!(map.find_path(POINTS::new(0, 0), POINTS::new(3, 3)).is_none());
    }

    #[test]
    fn find_path_walks_a_straight_line_on_open_ground() {
        let mut map = Map::new(8, 64, 64);
        assert!(map.set_blocks(8, 8, vec![0; 64]));
        let path = map.find_path(POINTS::new(1, 1), POINTS::new(4, 1)).unwrap();
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], POINTS::new(2, 1));
        assert_eq!(path[2], POINTS::new(4, 1));
    }

    #[test]
    fn find_path_routes_around_a_wall() {
        let mut map = Map::new(8, 64, 64);
        // 7x7 全可走，中间竖一道墙 x=3 从 y=0 到 y=5（y=6 留缺口）。
        let mut blocks = vec![0u8; 49];
        for y in 0..6 {
            blocks[y * 7 + 3] = 1;
        }
        assert!(map.set_blocks(7, 7, blocks));
        let path = map
            .find_path(POINTS::new(1, 3), POINTS::new(5, 3))
            .expect("必须能绕过墙");
        assert!(!path.is_empty());
        // 每一步都可走
        for step in &path {
            assert!(map.is_walkable(*step), "路径踩到阻挡: {step:?}");
        }
        // 终点正确
        assert_eq!(*path.last().unwrap(), POINTS::new(5, 3));
        // 直线是 4 步，绕墙一定更长
        assert!(path.len() > 4);
    }

    #[test]
    fn find_path_returns_none_when_goal_blocked() {
        let mut map = Map::new(8, 64, 64);
        let mut blocks = vec![0u8; 25];
        blocks[2 * 5 + 2] = 1;
        assert!(map.set_blocks(5, 5, blocks));
        assert!(map.find_path(POINTS::new(0, 0), POINTS::new(2, 2)).is_none());
    }

    #[test]
    fn find_path_returns_none_when_walled_in() {
        let mut map = Map::new(8, 64, 64);
        // 3x3 可走，外面一圈墙；目标在墙外。
        let mut blocks = vec![1u8; 81];
        for y in 3..6 {
            for x in 3..6 {
                blocks[y * 9 + x] = 0;
            }
        }
        assert!(map.set_blocks(9, 9, blocks));
        assert!(map.find_path(POINTS::new(4, 4), POINTS::new(0, 0)).is_none());
    }

    #[test]
    fn find_path_uses_diagonals_on_open_ground() {
        let mut map = Map::new(8, 64, 64);
        assert!(map.set_blocks(8, 8, vec![0; 64]));
        // 八方向下 (1,1) -> (4,4) 是三步斜线，不是六步直角。
        let path = map.find_path(POINTS::new(1, 1), POINTS::new(4, 4)).unwrap();
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], POINTS::new(2, 2));
        assert_eq!(path[2], POINTS::new(4, 4));
    }

    #[test]
    fn find_path_does_not_cut_through_a_corner() {
        let mut map = Map::new(8, 64, 64);
        // 3x3 全可走，只有 (2,1) 是墙：(1,1) 斜到 (2,2) 会贴墙角穿过，必须绕。
        let mut blocks = vec![0u8; 9];
        blocks[1 * 3 + 2] = 1;
        assert!(map.set_blocks(3, 3, blocks));
        let path = map.find_path(POINTS::new(1, 1), POINTS::new(2, 2)).unwrap();
        assert_eq!(path.len(), 2, "斜向贴墙角必须绕成两步: {path:?}");
        assert_eq!(*path.last().unwrap(), POINTS::new(2, 2));
        for step in &path {
            assert!(map.is_walkable(*step));
        }
    }

    #[test]
    fn find_path_avoiding_treats_extra_cells_as_blocked() {
        let mut map = Map::new(8, 64, 64);
        assert!(map.set_blocks(5, 5, vec![0; 25]));
        // 正中 (2,2) 是「站着人」的格子，从 (2,0) 到 (2,4) 必须绕开它。
        let path = map
            .find_path_avoiding(POINTS::new(2, 0), POINTS::new(2, 4), &[(2, 2)])
            .unwrap();
        assert!(!path.contains(&POINTS::new(2, 2)));
        assert_eq!(*path.last().unwrap(), POINTS::new(2, 4));
    }

    #[test]
    fn nearest_walkable_finds_the_closest_open_cell() {
        let mut map = Map::new(8, 64, 64);
        // 5x5 只有中心 (2,2) 是墙。
        let mut blocks = vec![0u8; 25];
        blocks[2 * 5 + 2] = 1;
        assert!(map.set_blocks(5, 5, blocks));
        assert_eq!(
            map.nearest_walkable(POINTS::new(2, 2), 4),
            Some(POINTS::new(1, 1))
        );
        assert_eq!(
            map.nearest_walkable(POINTS::new(0, 0), 4),
            Some(POINTS::new(0, 0))
        );
    }

    #[test]
    fn things_at_matches_exact_tile_only() {
        let mut map = Map::new(8, 64, 64);
        let thing = Thing::monster(
            ThingId(7),
            1,
            8,
            POINTS::new(3, 3),
            b"test",
            10,
            0,
            0,
            0,
        );
        map.things.insert(ThingId(7), thing);
        map.attach(ThingId(7), POINTS::new(3, 3));
        assert_eq!(map.things_at(POINTS::new(3, 3)), vec![ThingId(7)]);
        assert!(map.things_at(POINTS::new(3, 4)).is_empty());
    }

    #[test]
    fn is_walkable_rejects_out_of_bounds() {
        let mut map = Map::new(8, 64, 64);
        assert!(map.set_blocks(2, 2, vec![0; 4]));
        assert!(!map.is_walkable(POINTS::new(-1, 0)));
        assert!(!map.is_walkable(POINTS::new(0, -1)));
        assert!(!map.is_walkable(POINTS::new(2, 0)));
        assert!(!map.is_walkable(POINTS::new(0, 2)));
    }

    #[test]
    fn farthest_in_area_goes_to_the_far_end_of_a_strip() {
        let map = area_map(16, 16);
        let cells: Vec<(i16, i16)> = (0..10).map(|x| (x, 0)).collect();
        let (target, path) = map.farthest_in_area(POINTS::new(0, 0), &cells).unwrap();
        assert_eq!(target, POINTS::new(9, 0));
        assert_eq!(path.len(), 9);
        assert_eq!(*path.last().unwrap(), target);
        let (back_target, back_path) = map.farthest_in_area(POINTS::new(9, 0), &cells).unwrap();
        assert_eq!(back_target, POINTS::new(0, 0));
        assert_eq!(back_path.len(), 9);
    }

    #[test]
    fn farthest_in_area_walks_around_a_concave_shape() {
        let map = area_map(16, 16);
        let mut cells = Vec::new();
        for y in 0..7 {
            cells.push((0, y));
            cells.push((6, y));
        }
        for x in 0..7 {
            cells.push((x, 6));
        }
        let (target, path) = map.farthest_in_area(POINTS::new(0, 0), &cells).unwrap();
        assert_eq!(target, POINTS::new(6, 0));
        assert_eq!(path.len(), 18);
        let inside: HashSet<(i16, i16)> = cells.iter().copied().collect();
        for cell in &path {
            assert!(inside.contains(&(cell.x, cell.y)), "路径跑出区域: {cell:?}");
        }
        assert_eq!(*path.last().unwrap(), target);
    }

    #[test]
    fn farthest_in_area_stays_in_the_start_component() {
        let map = area_map(16, 16);
        let mut cells: Vec<(i16, i16)> = (0..6).map(|x| (x, 0)).collect();
        cells.extend((10..16).map(|x| (x, 0)));
        let (target, path) = map.farthest_in_area(POINTS::new(0, 0), &cells).unwrap();
        assert_eq!(target, POINTS::new(5, 0));
        assert!(!path.contains(&POINTS::new(10, 0)));
    }

    #[test]
    fn farthest_in_area_respects_terrain_blocks() {
        let mut map = area_map(16, 16);
        let mut blocks = vec![0u8; 16 * 16];
        blocks[5] = 1;
        assert!(map.set_blocks(16, 16, blocks));
        let cells: Vec<(i16, i16)> = (0..10).map(|x| (x, 0)).collect();
        let (target, path) = map.farthest_in_area(POINTS::new(0, 0), &cells).unwrap();
        assert_eq!(target, POINTS::new(4, 0));
        assert!(!path.contains(&POINTS::new(5, 0)));
    }

    #[test]
    fn farthest_in_area_skips_cells_occupied_by_things() {
        let mut map = area_map(16, 16);
        let cells: Vec<(i16, i16)> = (0..10).map(|x| (x, 0)).collect();
        let thing = Thing::monster(ThingId(9), 1, 8, POINTS::new(5, 0), b"blocker", 10, 0, 0, 0);
        map.things.insert(ThingId(9), thing);
        map.attach(ThingId(9), POINTS::new(5, 0));
        let (target, path) = map.farthest_in_area(POINTS::new(0, 0), &cells).unwrap();
        assert_eq!(target, POINTS::new(4, 0));
        assert!(!path.contains(&POINTS::new(5, 0)));
    }

    #[test]
    fn find_path_in_area_does_not_cut_a_corner_outside_the_area() {
        let map = area_map(8, 8);
        let cells = [(0, 0), (0, 1), (1, 1)];
        let path = map.find_path_in_area(POINTS::new(0, 0), POINTS::new(1, 1), &cells).unwrap();
        assert_eq!(path, vec![POINTS::new(0, 1), POINTS::new(1, 1)]);
    }

    #[test]
    fn find_path_in_area_rejects_target_outside_the_area() {
        let map = area_map(8, 8);
        let cells = [(0, 0), (1, 0)];
        assert!(map.find_path_in_area(POINTS::new(0, 0), POINTS::new(2, 0), &cells).is_none());
    }

    fn area_map(width: i32, height: i32) -> Map {
        let mut map = Map::new(8, width, height);
        assert!(map.set_blocks(width, height, vec![0u8; (width * height) as usize]));
        map
    }
}
