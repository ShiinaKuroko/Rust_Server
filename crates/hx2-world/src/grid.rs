//! 九宫格索引，逐行复刻 `SrcServer/GameServer/9GridMan.cpp`。
//!
//! 三个算法（GetGridID / GetScreenAll9GridID / IsSpanGridGetID）在 P3.5 里一条不落，
//! 因为它们决定了「谁看得见谁」——广播范围错一格，就是客户端看不见人 / 看见鬼影。
//!
//! 常量来源：`Common/DHardGlobal.h:46-53`
//!   GRID9_TILESIZEX = 16, GRID9_TILESIZEY = 16, GRID9_SHIFT_RIGHT = 4
//!   GRID9_T_SIZEX_SMALL = 4, GRID9_T_SIZEY_SMALL = 4, GRID9_SHIFT_R_SMALL = 2

use hx2_proto::types::POINTS;

/// 一个九宫格覆盖多少 TILE（宽）
pub const GRID9_TILE_SIZE_X: i32 = 16;
/// 一个九宫格覆盖多少 TILE（高）
pub const GRID9_TILE_SIZE_Y: i32 = 16;
/// 除以 16 的移位量
pub const GRID9_SHIFT_RIGHT: u32 = 4;
/// 一个小九宫格覆盖多少 TILE（宽）
pub const GRID9_TILE_SIZE_SMALL_X: i32 = 4;
/// 一个小九宫格覆盖多少 TILE（高）
pub const GRID9_TILE_SIZE_SMALL_Y: i32 = 4;
/// 除以 4 的移位量
pub const GRID9_SHIFT_R_SMALL: u32 = 2;

/// 九宫格算出来的格子编号；0 号格子同时也是「越界」的返回值（源码如此）。
pub type GridId = i32;

/// 一张地图的九宫格划分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridMan {
    size_x: i32,
    size_y: i32,
    /// `m_Multip_Grid`：第 y 行的起始编号 = y * size_x（源码用乘法表避免乘法）
    multipliers: Vec<i32>,
    size_x_small: i32,
    size_y_small: i32,
    multipliers_small: Vec<i32>,
}

impl GridMan {
    /// 对应 `C9GridMan::SetMapGridSize`：向上取整，不留半格。
    pub fn new(map_width: i32, map_height: i32) -> Self {
        let size_x = ceil_div(map_width, GRID9_TILE_SIZE_X);
        let size_y = ceil_div(map_height, GRID9_TILE_SIZE_Y);
        let multipliers = (0..size_y).map(|row| row * size_x).collect();

        let size_x_small = ceil_div(map_width, GRID9_TILE_SIZE_SMALL_X);
        let size_y_small = ceil_div(map_height, GRID9_TILE_SIZE_SMALL_Y);
        let multipliers_small = (0..size_y_small).map(|row| row * size_x_small).collect();

        Self {
            size_x,
            size_y,
            multipliers,
            size_x_small,
            size_y_small,
            multipliers_small,
        }
    }

    pub fn size_x(&self) -> i32 {
        self.size_x
    }

    pub fn size_y(&self) -> i32 {
        self.size_y
    }

    /// 对应 `C9GridMan::GetGridID`。
    ///
    /// 源码只判上界（`if (y >= size_y || x >= size_x) return 0;`），负数会去索引
    /// `m_Multip_Grid[负数]`，那是 UB。这里把负数也归到 0 号格子——合法坐标下两者
    /// 行为完全一致，非法坐标下 Rust 不会读到别处去。
    pub fn grid_id(&self, tile: POINTS) -> GridId {
        let x = (tile.x as i32) >> GRID9_SHIFT_RIGHT;
        let y = (tile.y as i32) >> GRID9_SHIFT_RIGHT;
        if x < 0 || y < 0 || x >= self.size_x || y >= self.size_y {
            return 0;
        }
        x + self.multipliers[y as usize]
    }

    /// 对应 `C9GridMan::GetScreenAll9GridID`：返回以 tile 为中心、裁到地图内的格子。
    pub fn all_9_grid(&self, tile: POINTS) -> Vec<GridId> {
        let center_x = (tile.x as i32) >> GRID9_SHIFT_RIGHT;
        let center_y = (tile.y as i32) >> GRID9_SHIFT_RIGHT;
        let mut grids = Vec::with_capacity(9);
        for x in center_x - 1..=center_x + 1 {
            for y in center_y - 1..=center_y + 1 {
                if x < 0 || x >= self.size_x || y < 0 || y >= self.size_y {
                    continue;
                }
                grids.push(x + self.multipliers[y as usize]);
            }
        }
        grids
    }

    /// 对应 `C9GridMan::IsSpanGridGetID`：没跨区返回 None，跨区返回 (离开的格子, 新进入的格子)。
    ///
    /// 源码用 `PtInRect`（>= left && < right），所以旧矩形是 `[x-1, x+2)`。
    pub fn span_grid(&self, from: POINTS, to: POINTS) -> Option<(Vec<GridId>, Vec<GridId>)> {
        let old_x = (from.x as i32) >> GRID9_SHIFT_RIGHT;
        let old_y = (from.y as i32) >> GRID9_SHIFT_RIGHT;
        let new_x = (to.x as i32) >> GRID9_SHIFT_RIGHT;
        let new_y = (to.y as i32) >> GRID9_SHIFT_RIGHT;

        if old_x == new_x && old_y == new_y {
            return None;
        }

        let mut left = Vec::with_capacity(9);
        let mut entered = Vec::with_capacity(9);

        for x in new_x - 1..=new_x + 1 {
            for y in new_y - 1..=new_y + 1 {
                if !pt_in_rect(old_x - 1, old_y - 1, old_x + 2, old_y + 2, x, y)
                    && x >= 0
                    && x < self.size_x
                    && y >= 0
                    && y < self.size_y
                {
                    entered.push(x + self.multipliers[y as usize]);
                }
            }
        }

        for x in old_x - 1..=old_x + 1 {
            for y in old_y - 1..=old_y + 1 {
                if !pt_in_rect(new_x - 1, new_y - 1, new_x + 2, new_y + 2, x, y)
                    && x >= 0
                    && x < self.size_x
                    && y >= 0
                    && y < self.size_y
                {
                    left.push(x + self.multipliers[y as usize]);
                }
            }
        }

        Some((left, entered))
    }

    /// 对应 `C9GridMan::GetGridID_Small`（小九宫格，4 TILE 一格）。
    pub fn grid_id_small(&self, tile: POINTS) -> GridId {
        let x = (tile.x as i32) >> GRID9_SHIFT_R_SMALL;
        let y = (tile.y as i32) >> GRID9_SHIFT_R_SMALL;
        if x < 0 || y < 0 || x >= self.size_x_small || y >= self.size_y_small {
            return 0;
        }
        x + self.multipliers_small[y as usize]
    }

    pub fn size_x_small(&self) -> i32 {
        self.size_x_small
    }

    pub fn size_y_small(&self) -> i32 {
        self.size_y_small
    }
}

fn ceil_div(value: i32, divisor: i32) -> i32 {
    let mut result = value / divisor;
    if value % divisor != 0 {
        result += 1;
    }
    result
}

fn pt_in_rect(left: i32, top: i32, right: i32, bottom: i32, x: i32, y: i32) -> bool {
    x >= left && x < right && y >= top && y < bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1000x800 的地图：1000/16 向上取整 = 63 列，800/16 = 50 行。
    #[test]
    fn grid_size_rounds_up() {
        let grid = GridMan::new(1000, 800);
        assert_eq!(grid.size_x(), 63);
        assert_eq!(grid.size_y(), 50);
        let exact = GridMan::new(320, 160);
        assert_eq!(exact.size_x(), 20);
        assert_eq!(exact.size_y(), 10);
    }

    /// (x>>4) + (y>>4)*size_x，与 9GridMan.cpp:252-263 一致。
    #[test]
    fn grid_id_is_row_major_by_16_tiles() {
        let grid = GridMan::new(1000, 800);
        assert_eq!(grid.grid_id(POINTS::new(0, 0)), 0);
        assert_eq!(grid.grid_id(POINTS::new(15, 0)), 0);
        assert_eq!(grid.grid_id(POINTS::new(16, 0)), 1);
        assert_eq!(grid.grid_id(POINTS::new(0, 16)), 63);
        assert_eq!(grid.grid_id(POINTS::new(16, 16)), 64);
        // 越界归 0（源码 return 0）
        assert_eq!(grid.grid_id(POINTS::new(1008, 0)), 0); // x=63 已出 63 列
        assert_eq!(grid.grid_id(POINTS::new(0, 800)), 0);
        assert_eq!(grid.grid_id(POINTS::new(-1, 0)), 0);
    }

    /// 地图中央是 9 格；四个角被裁成 4 格；贴边（非角）是 6 格。
    #[test]
    fn nine_grid_is_clipped_at_map_edges() {
        let grid = GridMan::new(1000, 800);
        let center = grid.all_9_grid(POINTS::new(320, 320)); // (20,20)
        assert_eq!(center.len(), 9);
        assert_eq!(center[0], 19 + 19 * 63);

        let corner = grid.all_9_grid(POINTS::new(0, 0));
        // 遍历是 x 外层、y 内层（9GridMan.cpp:185-197）
        assert_eq!(corner, vec![0, 63, 1, 64]);

        let edge = grid.all_9_grid(POINTS::new(0, 320));
        // 同样是 x 外层、y 内层，所以是「先整列再下一列」
        assert_eq!(edge, vec![19 * 63, 20 * 63, 21 * 63, 19 * 63 + 1, 20 * 63 + 1, 21 * 63 + 1]);
    }

    /// 同格内移动不算跨区。
    #[test]
    fn no_span_inside_same_grid() {
        let grid = GridMan::new(1000, 800);
        assert_eq!(grid.span_grid(POINTS::new(1, 1), POINTS::new(15, 15)), None);
        assert_eq!(grid.span_grid(POINTS::new(0, 0), POINTS::new(15, 0)), None);
    }

    /// 向东跨一格：新进入 3 格，离开 3 格（不是 9 格）。
    #[test]
    fn span_one_grid_east_enters_and_leaves_three() {
        let grid = GridMan::new(1000, 800);
        let (left, entered) = grid.span_grid(POINTS::new(15, 15), POINTS::new(16, 15)).unwrap();
        // 旧格 (0,0) -> 新格 (1,0)：新进入 x=2 那一列的两格（y=-1 在地图外被裁掉）；
        // 要离开的是 x=-1 那一列，全在地图外，所以是 0 个。
        assert_eq!(entered, vec![2, 63 + 2]);
        assert_eq!(left.len(), 0);
    }

    /// 斜跨一格：新进入 5 格，离开 5 格。
    #[test]
    fn span_diagonal_enters_and_leaves_five() {
        let grid = GridMan::new(1000, 800);
        let (left, entered) = grid.span_grid(POINTS::new(15, 15), POINTS::new(16, 16)).unwrap();
        // 新进入的 5 格 = x=2 一列 3 格 + y=2 一行前 2 格；离开的 5 格全在地图外。
        // x=0 列的 (0,2)=126、(1,2)=127 先出，然后 x=2 列三格
        assert_eq!(entered, vec![126, 127, 2, 65, 128]);
        assert_eq!(left.len(), 0);
    }

    /// 小九宫格 4 TILE 一格。
    #[test]
    fn small_grid_uses_four_tiles() {
        let grid = GridMan::new(1000, 800);
        assert_eq!(grid.size_x_small(), 250);
        assert_eq!(grid.size_y_small(), 200);
        assert_eq!(grid.grid_id_small(POINTS::new(0, 0)), 0);
        assert_eq!(grid.grid_id_small(POINTS::new(3, 0)), 0);
        assert_eq!(grid.grid_id_small(POINTS::new(4, 0)), 1);
        assert_eq!(grid.grid_id_small(POINTS::new(0, 4)), 250);
    }
}
