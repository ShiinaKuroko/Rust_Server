//! 世界层：多张地图、进出世界、视野广播、移动。
//!
//! 依据：`GameWorld.cpp:120-300`（进出图与九宫格挂载）、`:320-451`（跨格广播）、
//! `CrtCommand.cpp:79-255`（移动命令）、`ActorBroadcast.cpp:1005-1055`（广播包编码）。
//!
//! 单进程单线程模型，不加锁，调用方负责串行化。

use std::collections::HashMap;
use std::time::Instant;

use hx2_proto::types::POINTS;
use hx2_proto::wire::{
    encode_move_action, encode_thing_destroy, encode_thing_public,
    THING_ACTION_HEAD_LEN, THING_PUBLIC_HEAD_LEN,
};

use crate::grid::GridId;
use crate::map::Map;
use crate::thing::{Thing, ThingId};

/// 一次广播：谁能收到 + 收什么字节。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broadcast {
    pub recipients: Vec<ThingId>,
    pub packet: Vec<u8>,
}

/// 进世界的结果，调用方负责按 `recipients` 发到各连接上。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnterOutcome {
    /// 发给自己的公共现场包（客户端据此创建自己的模型）
    pub me: Vec<u8>,
    /// 发给自己的「视野内其它实体」公共现场包，按 UID 升序
    pub visible: Vec<Vec<u8>>,
    /// 发给周围玩家的广播（我出现了）
    pub announce: Vec<Broadcast>,
}

/// 移动的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOutcome {
    pub moved_to: POINTS,
    /// 广播范围：没跨格是九宫格内所有人，跨格时是**新进入**的格子 + 原九宫格
    pub broadcasts: Vec<Broadcast>,
    /// 跨格时返回 (离开的格子, 新进入的格子)
    pub span: Option<(Vec<GridId>, Vec<GridId>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldError {
    /// 地图没创建
    MapNotFound(i32),
    /// 地图已经创建过
    MapExists(i32),
    /// 这个 UID 已经在世界里了
    AlreadyExists(ThingId),
    /// 世界上没有这个 UID
    NotFound(ThingId),
    /// 路径为空
    EmptyPath,
    /// 组包失败（缓冲区或字段长度不合规）
    EncodeFailed,
}

/// 一次移动的进度。
///
/// 服务端收到移动包会立刻把实体挪到路径终点并广播整条路径，
/// 客户端却要从起点按 `100000 / move_speed` 毫秒每格走过去。
/// 所以 `Thing::tile` 只是「目的地」，看图位置要在这里插值。
#[derive(Debug, Clone, Copy)]
pub struct MoveProgress {
    pub from: POINTS,
    pub to: POINTS,
    pub started: Instant,
    pub until: Instant,
    /// 每格毫秒数（`speed_level` 换算出来的那个），gap 面板要用它算「应走几格」。
    pub per_tile_ms: u64,
    /// 这一程总格数（= 客户端发来的路径点数 - 1），面板显示用，全程不变。
    ///
    /// 不能拿曼哈顿距离代替：路径可能绕行，绕行时曼哈顿距离小于实际格数。
    pub total_tiles: u64,
    /// 还剩几格没走完。中途改速时由 `rescale_move` 更新。
    pub remaining_tiles: u64,
}

/// 一次移动的实时快照，给「移动 gap 面板」用。
///
/// 服务端只有插值位置，客户端画面上人在哪服务端看不见；把这个快照打到
/// 屏幕上方固定公告位，用户拿它跟画面比，就能量出两边差多少格。
#[derive(Debug, Clone, Copy)]
pub struct GapSnapshot {
    /// 移动目的地（`Thing::tile`）。
    pub destination: POINTS,
    /// 服务端按 `per_tile_ms` 插值出来的「画面上应该在哪」。
    pub current: POINTS,
    /// 这一程从开始到现在过了多少毫秒。
    pub elapsed_ms: u64,
    /// 按 `elapsed_ms / per_tile_ms` 算出来「应该已经走过几格」。
    pub expected_tiles: u64,
    /// 这一程的总格数（起点到目的地的曼哈顿距离）。
    ///
    /// 跑动路径是四方向逐格拼出来的，曼哈顿距离就是真实格数；
    /// 停稳后 `expected_tiles` 是「按时间该走几格」，两者不等就说明
    /// 要么 `per_tile_ms` 偏了，要么路径有绕行。
    pub total_tiles: u64,
    /// 还在插值窗口内（false = 已经停稳）。
    pub moving: bool,
}

/// 整个世界：多张地图。
#[derive(Debug, Default)]
pub struct World {
    maps: HashMap<i32, Map>,
    /// 正在移动的实体进度。走出 `until` 后条目就作废（查询时自动回落 `tile`）。
    moving: HashMap<ThingId, MoveProgress>,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_map(
        &mut self,
        map_id: i32,
        width_tiles: i32,
        height_tiles: i32,
    ) -> Result<&mut Map, WorldError> {
        if self.maps.contains_key(&map_id) {
            return Err(WorldError::MapExists(map_id));
        }
        self.maps.insert(map_id, Map::new(map_id, width_tiles, height_tiles));
        Ok(self.maps.get_mut(&map_id).expect("刚插入的地图"))
    }

    pub fn map(&self, map_id: i32) -> Option<&Map> {
        self.maps.get(&map_id)
    }

    /// 某个实体当前在哪张地图。
    ///
    /// 地图内没有「反查 map_id」的索引，所以这里按图线性找一遍 —— 最多十几张图，
    /// 只在坐骑随机传送这种低频操作里用，不值得为它加反向索引。
    pub fn map_of(&self, id: ThingId) -> Option<i32> {
        self.maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
    }

    /// 所有地图上的所有实体。存盘、统计这类「全服扫一遍」用。
    ///
    /// 只读借用：调用方要改实体得自己按 id 走 map_mut。
    pub fn all_things(&self) -> impl Iterator<Item = &Thing> {
        self.maps.values().flat_map(|map| map.things.values())
    }

    /// 全服在线实体数（各图实体之和）。
    pub fn thing_count(&self) -> usize {
        self.maps.values().map(|map| map.things.len()).sum()
    }

    pub fn map_mut(&mut self, map_id: i32) -> Option<&mut Map> {
        self.maps.get_mut(&map_id)
    }

    /// 让一个实体进入世界。
    ///
    /// 对应 `CGameWorld::ActorEnterWorld`（GameWorld.cpp:200-300）：
    ///   1. 挂到九宫格上；
    ///   2. 把自己周围已有的实体一个个发给自己（`OnGetPublicContext`）；
    ///   3. 把自己发一份给周围每个人。
    pub fn enter(&mut self, thing: Thing) -> Result<EnterOutcome, WorldError> {
        let map_id = thing.map_id;
        let map = self
            .maps
            .get_mut(&map_id)
            .ok_or(WorldError::MapNotFound(map_id))?;
        if map.things.contains_key(&thing.id) {
            return Err(WorldError::AlreadyExists(thing.id));
        }

        let id = thing.id;
        let tile = thing.tile;
        map.attach(id, tile);
        map.things.insert(id, thing);

        // 自己周围已有的实体（不含自己）
        let neighbors: Vec<ThingId> = map
            .visible_ids(tile)
            .into_iter()
            .filter(|other| *other != id)
            .collect();

        let me = {
            let mine = map.things.get_mut(&id).expect("刚插入的实体");
            let body = mine.public_body();
            let mut packet = vec![0u8; THING_PUBLIC_HEAD_LEN + body.len()];
            let len = encode_thing_public(id.0, mine.class_id as u16, &body, &mut packet)
                .expect("缓冲区按 body 长度分配，不会不够");
            packet.truncate(len);
            packet
        };

        let mut visible = Vec::with_capacity(neighbors.len());
        for other in &neighbors {
            let neighbor = map.things.get_mut(other).expect("九宫格里的实体必然存在");
            let body = neighbor.public_body();
            let mut packet = vec![0u8; THING_PUBLIC_HEAD_LEN + body.len()];
            let len = encode_thing_public(other.0, neighbor.class_id as u16, &body, &mut packet)
                .expect("缓冲区按 body 长度分配，不会不够");
            packet.truncate(len);
            visible.push(packet);
        }

        let announce = if neighbors.is_empty() {
            Vec::new()
        } else {
            vec![Broadcast {
                recipients: neighbors,
                packet: me.clone(),
            }]
        };

        Ok(EnterOutcome {
            me,
            visible,
            announce,
        })
    }

    /// 九宫格里除自己外、当前看得见的实体，每个带一份公有上下文包。
    ///
    /// 客户端自己走动后靠它做视野差分：新出现的发这个包，消失的补 0x1002。
    pub fn visible_snapshot(&mut self, viewer: ThingId) -> Vec<(i64, Vec<u8>)> {
        let Some(map) = self
            .maps
            .values_mut()
            .find(|map| map.things.contains_key(&viewer))
        else {
            return Vec::new();
        };
        let Some(tile) = map.things.get(&viewer).map(|me| me.tile) else {
            return Vec::new();
        };
        let mut snapshot = Vec::new();
        for other in map.visible_ids(tile) {
            if other == viewer {
                continue;
            }
            let Some(thing) = map.things.get_mut(&other) else {
                continue;
            };
            let body = thing.public_body();
            let mut packet = vec![0u8; THING_PUBLIC_HEAD_LEN + body.len()];
            let Ok(len) = encode_thing_public(other.0, thing.class_id as u16, &body, &mut packet)
            else {
                continue;
            };
            packet.truncate(len);
            snapshot.push((other.0, packet));
        }
        snapshot
    }

    /// 让一个实体离开世界，返回「销毁」广播给还看得见它的人。
    ///
    /// 不发这条包的话，别人屏幕上会留一个站着不动的影子 —— 客户端只有收到
    /// 0x1002 才会把 Thing 摘掉（见 `hx2_proto::wire::ACTION_DESTROY`）。
    pub fn leave(&mut self, id: ThingId) -> Result<Vec<Broadcast>, WorldError> {
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");
        let thing = map.things.remove(&id).ok_or(WorldError::NotFound(id))?;
        map.detach(id, thing.tile);

        // detach 之后再算收件人，九宫格里就没有自己了，正好只发给别人。
        let neighbors = map.visible_ids(thing.tile);
        if neighbors.is_empty() {
            return Ok(Vec::new());
        }
        let mut packet = vec![0u8; THING_ACTION_HEAD_LEN];
        let len = encode_thing_destroy(id.0, &mut packet)
            .map_err(|_| WorldError::EncodeFailed)?;
        packet.truncate(len);
        Ok(vec![Broadcast {
            recipients: neighbors,
            packet,
        }])
    }

    /// 让一个实体沿路径移动。
    ///
    /// 与源码的差异只有一处：原厂是每 tick 走一步（`CCrtPart_Move::OnTimer`），
    /// 这里一次跳到路径终点，因为 tick 驱动属于 P4 的世界循环。广播时机、
    /// 包内容、接收者范围都与源码一致。
    /// 实体「画面上」所在格。
    ///
    /// `Thing::tile` 是移动目的地（服务端收到包立刻挪过去），而客户端是从起点
    /// 一格格走过去的。做距离判定必须用这个插值位置，否则会「数据里到了、画面没到」
    /// —— 2026-11-28 用户实测 NPC 交互提前触发。
    pub fn current_tile(&self, id: ThingId) -> Option<POINTS> {
        let now = Instant::now();
        if let Some(progress) = self.moving.get(&id) {
            if now < progress.until {
                let total = progress
                    .until
                    .saturating_duration_since(progress.started)
                    .as_millis()
                    .max(1) as f32;
                let done = now.saturating_duration_since(progress.started).as_millis() as f32;
                let ratio = (done / total).clamp(0.0, 1.0);
                let lerp = |from: i16, to: i16| -> i16 {
                    (from as f32 + (to as f32 - from as f32) * ratio).round() as i16
                };
                return Some(POINTS::new(
                    lerp(progress.from.x, progress.to.x),
                    lerp(progress.from.y, progress.to.y),
                ));
            }
        }
        self.maps
            .values()
            .find_map(|map| map.thing(id).map(|thing| thing.tile))
    }

    /// 取一次移动的实时快照（gap 面板用）。
    ///
    /// `expected_tiles` 的两种含义：移动中 = 按时间算「应该走过几格」；
    /// 停稳后 = 这一程的总格数（`total_ms / per_tile_ms`）。用户把这两个数
    /// 跟画面上人物实际走的格数一比，就知道客户端动画和服务端插值差多少。
    pub fn gap_snapshot(&self, id: ThingId) -> Option<GapSnapshot> {
        let destination = self
            .maps
            .values()
            .find_map(|map| map.thing(id).map(|thing| thing.tile))?;
        let current = self.current_tile(id)?;
        let now = Instant::now();
        let Some(progress) = self.moving.get(&id).copied() else {
            return Some(GapSnapshot {
                destination,
                current,
                elapsed_ms: 0,
                expected_tiles: 0,
                total_tiles: 0,
                moving: false,
            });
        };
        let total_tiles = progress.total_tiles;
        let moving = now < progress.until;
        let per_tile_ms = progress.per_tile_ms.max(1);
        // 停稳后用整程总时长算总格数；移动中用已过时长算已走格数。
        let elapsed_ms = if moving {
            now.saturating_duration_since(progress.started).as_millis() as u64
        } else {
            progress
                .until
                .saturating_duration_since(progress.started)
                .as_millis() as u64
        };
        Some(GapSnapshot {
            destination,
            current,
            elapsed_ms,
            expected_tiles: elapsed_ms / per_tile_ms,
            total_tiles,
            moving,
        })
    }

    pub fn move_along(
        &mut self,
        id: ThingId,
        path: &[POINTS],
    ) -> Result<MoveOutcome, WorldError> {
        if path.is_empty() {
            return Err(WorldError::EmptyPath);
        }
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");

        let destination = path[path.len() - 1];
        let old_tile = {
            let thing = map.thing_mut(id).ok_or(WorldError::NotFound(id))?;
            let old_tile = thing.tile;
            // 单点路径（NPC/怪物每次只走一格）必须补上起点。客户端
            // `ThingClient!0x10016CE0` 解 0x1003 时，body 第一个 u32 是点数：
            // 1 点走 `sub_10019AC0`（动作 11，只把实体摆到该点、站着不动，
            // 对应 2009 源码 `chLen == 1` 的「服务器校正数据」分支）；
            // 2 点及以上才走 `sub_10019A70`（动作 3，播走路动画并按路径算朝向，
            // 对应 `chLen == 2` 时 `CalcDirection8_tile(path[0], path[1])`）。
            // 只发终点会导致「位置变了但朝向恒定」，看起来所有怪都朝一个方向走。
            let from = if path.len() >= 2 {
                path[path.len() - 2]
            } else {
                old_tile
            };
            thing.set_direction(hx2_proto::wire::calc_direction8_tile(from, destination));
            thing.set_action_state(ACTION_STATE_MOVE);
            thing.tile = destination;
            old_tile
        };

        map.detach(id, old_tile);
        map.attach(id, destination);

        let span = map.grid.span_grid(old_tile, destination);

        // 广播包对所有人都一样（源码里一条 TempBuf 复用给所有人）。
        // version.1 下行用 0x1003 + 「u32 点数 + 点阵列」；客户端
        // `ThingClient!0x10016CE0` 把 body 第一个 u32 当点数，多一个字节都不认。
        // 上行才是「u32 附加字段 + u32 点数」，那套只用于 decode_client_move。
        // 单点路径补成「起点 + 终点」两点，理由同上面方向那段注释：
        // 1 点会被客户端当「校正/摆位」，不播走路动画。
        let broadcast_path: Vec<POINTS> = if path.len() >= 2 {
            path.to_vec()
        } else {
            vec![old_tile, destination]
        };

        let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + 4 + broadcast_path.len() * 4];
        let len = encode_move_action(id.0, &broadcast_path, &mut packet)
            .map_err(|_| WorldError::EmptyPath)?;
        packet.truncate(len);

        // 收件人一律取「移动后位置的新九宫格」（含自己，CrtCommand.cpp:240：
        // 客户端收到自己的移动包会按 nCtrID 判断是否跳过）。
        //
        // 2026-11-28 修：原来跨格时只发给「新进入的格子」，旧格子里还在看着我的
        // 人收不到这一条移动包，模型钉在原地；紧接着又给他们发一条 0x1002 销毁，
        // 客户端把实体删掉，而服务端的 published 里这个 uid 还在，sync_view
        // 不会补发公有上下文 —— 用户看到的就是「NPC 走着走着直接消失、再进去也
        // 刷不出来」。现在旧格子的观众也能收到移动包，销毁交给 sync_view 按
        // 九宫格统一做，不乱发。
        let mut recipients = map.visible_ids(destination);
        recipients.sort();
        recipients.dedup();

        let broadcasts = vec![Broadcast {
            recipients,
            packet,
        }];

        // 记下这一段移动的进度：客户端从 old_tile 一格一格走过去，
        // 每格 `100000 / move_speed` 毫秒（Common/DHardGlobal.h:62 SPEED_DIVIDEND）。
        // 距离判定用 current_tile() 插值，避免服务端领先画面 2~12 格。
        let per_tile_ms = {
            // 玩家和怪物都走 `speed_level`：这是客户端动画帧时长的同一把尺子，
            // 服务端插值必须用它，否则「后端坐标」和「客户端画面」永远差一截。
            //
            // 以前这里读 `snapshot.nMoveSpeed`，而玩家实体根本没填过这个字段
            // （`Thing::actor` 只设了位置和 DBID），0 被 clamp 成 100 → 后端按
            // 1000ms/格插值，比客户端慢 3 倍以上。
            map.thing(id).map(|thing| thing.actor_step_ms()).unwrap_or(1_000).max(1)
        };
        // 客户端发的路径包含起点（日志实测「点数=2 首=(155,319) 末=(156,320)」，
        // 2 个点 = 1 格），所以格数 = 点数 - 1。以前按点数算会多算一格，
        // 17 格的行程按 18 格计时，面板「用时」天然偏长一格。
        let total_tiles = (broadcast_path.len().max(2) - 1) as u64;
        let total_ms = per_tile_ms.saturating_mul(total_tiles);
        let started = Instant::now();
        self.moving.insert(
            id,
            MoveProgress {
                from: old_tile,
                to: destination,
                started,
                until: started + std::time::Duration::from_millis(total_ms),
                per_tile_ms,
                total_tiles,
                remaining_tiles: total_tiles,
            },
        );

        Ok(MoveOutcome {
            moved_to: destination,
            broadcasts,
            span,
        })
    }

    /// 改一个实体的移速等级（坐骑 / 药水 / 技能 / GM 调试的统一入口）。
    ///
    /// 只改服务端状态，客户端要看到效果还得重发私有上下文并重建模型
    /// （调用方负责）。返回值是改完之后的新等级，越界会被 clamp 到 0..8。
    pub fn set_speed_level(&mut self, id: ThingId, level: u8) -> Result<u8, WorldError> {
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");
        let thing = map.thing_mut(id).ok_or(WorldError::NotFound(id))?;
        thing.set_speed_level(level);
        let new_level = thing.speed_level;
        let new_step_ms = thing.actor_step_ms().max(1);
        // 正在移动就按新步长重算剩余路程：客户端 `propMoveSpeed` 检测到
        // `IsMoving()` 会 `RestartCurState()` 立刻换速，服务端插值必须同步，
        // 否则「客户端已经跑完、服务端还在爬」。
        self.rescale_move(id, new_step_ms);
        Ok(new_level)
    }

    /// 按新的每格毫秒数重算一次移动进度，让插值速度立刻跟上。
    ///
    /// 只在「还在插值窗口内」时生效：已经停稳（`now >= until`）的直接跳过，
    /// 下次移动会用新的 `actor_step_ms()`。已经走过的那段不动，以当前插值
    /// 位置为新起点，从 `now` 起按新步长走完剩下的格数，保证画面不跳。
    fn rescale_move(&mut self, id: ThingId, new_step_ms: u64) {
        let Some(progress) = self.moving.get(&id).copied() else {
            return;
        };
        let now = Instant::now();
        if now >= progress.until {
            return;
        }
        // `POINTS` 是 `#[repr(C, packed)]`，字段先复制到局部变量再算。
        let from_x = progress.from.x;
        let from_y = progress.from.y;
        let to_x = progress.to.x;
        let to_y = progress.to.y;
        let total_tiles = progress.total_tiles;
        if total_tiles == 0 {
            return;
        }
        let total_ms = progress
            .until
            .saturating_duration_since(progress.started)
            .as_millis()
            .max(1) as u64;
        let elapsed_ms = now.saturating_duration_since(progress.started).as_millis() as u64;
        let ratio = (elapsed_ms as f64 / total_ms as f64).clamp(0.0, 1.0);
        let lerp = |from: i16, to: i16| -> i16 {
            (from as f64 + (to as f64 - from as f64) * ratio).round() as i16
        };
        let new_from = POINTS::new(lerp(from_x, to_x), lerp(from_y, to_y));
        // 用「这一段已走的格数」从剩余里扣，而不是拿整程乘比例 ——
        // 改过两次速时整程比例会重复扣同一段。
        let done_tiles = (elapsed_ms / progress.per_tile_ms.max(1)) as u64;
        let remaining_tiles = progress
            .remaining_tiles
            .saturating_sub(done_tiles)
            .max(1);
        let remaining_ms = new_step_ms.saturating_mul(remaining_tiles);
        self.moving.insert(
            id,
            MoveProgress {
                from: new_from,
                to: progress.to,
                started: now,
                until: now + std::time::Duration::from_millis(remaining_ms),
                per_tile_ms: new_step_ms,
                total_tiles: progress.total_tiles,
                remaining_tiles,
            },
        );
    }

    /// 设玩家的走/跑/坐三态，并立刻按新档重算插值步长。
    ///
    /// 和 [`World::set_speed_level`] 分开是因为两者正交：走/跑决定查哪张帧表
    /// （走表整体比跑表慢一倍），等级决定表内哪一行。切走跑时客户端会自己换
    /// 动画组，服务端必须同步换表，否则「客户端跑、服务端走」，两边节奏分裂。
    pub fn set_walk_style(&mut self, id: ThingId, style: u8) -> Result<u8, WorldError> {
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");
        let thing = map.thing_mut(id).ok_or(WorldError::NotFound(id))?;
        thing.set_walk_style(style);
        let new_style = thing.walk_style;
        let is_monster = thing.monster.is_some();
        let new_step_ms = thing.actor_step_ms().max(1);
        // 切走跑也会换查表（走表比跑表慢一倍），正在移动时要一起重算。
        // 怪物不走这套走跑逻辑（`set_walk_style` 对它们不生效），跳过。
        if !is_monster {
            self.rescale_move(id, new_step_ms);
        }
        Ok(new_style)
    }

    /// 把一个实体瞬间搬到另一格（GM 传送、服务端校正摆位）。
    ///
    /// 与 [`World::move_along`] 的关键差别：只广播**一个点**。
    /// 客户端解 0x1003 时 body 第一个 u32 是点数：1 点走 `sub_10019AC0`
    /// （动作 11，直接把实体摆到该点、不播走路动画），2 点以上才走
    /// `sub_10019A70`（动作 3，播走路动画）。所以「传送」必须发 1 点，
    /// 发两点会变成「从旧位置走过去」。
    pub fn teleport(
        &mut self,
        id: ThingId,
        destination: POINTS,
    ) -> Result<Vec<Broadcast>, WorldError> {
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");
        let old_tile = {
            let thing = map.thing_mut(id).ok_or(WorldError::NotFound(id))?;
            let old_tile = thing.tile;
            thing.tile = destination;
            thing.snapshot.ptLoc = destination;
            old_tile
        };
        if old_tile == destination {
            return Ok(Vec::new());
        }
        map.detach(id, old_tile);
        map.attach(id, destination);
        // 传送之后旧的插值进度必须丢掉，否则 `current_tile()` 还会在旧路径上慢慢爬，
        // 拾取、攻击距离一律按错的位置算。
        self.moving.remove(&id);

        let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + 4 + 4];
        let len = encode_move_action(id.0, &[destination], &mut packet)
            .map_err(|_| WorldError::EmptyPath)?;
        packet.truncate(len);

        // 旧格子的观众也要收到这一条，否则他们那边的模型会钉在原地；新格子的
        // 观众收到之后才把实体画出来。两边的九宫格都要。
        let mut recipients = map.visible_ids(old_tile);
        recipients.extend(map.visible_ids(destination));
        recipients.sort();
        recipients.dedup();
        Ok(vec![Broadcast { recipients, packet }])
    }

    /// 技能冲锋位移：更新服务端坐标与九宫格挂载，返回旧格与新格视野内玩家合集（不发 `0x1003`）。
    ///
    /// 调用方负责广播 `0x1018`（`CrtCmdChangeLocForSkill`）驱动客户端冲锋动作。
    pub fn relocate_for_skill(
        &mut self,
        id: ThingId,
        destination: POINTS,
    ) -> Result<Vec<ThingId>, WorldError> {
        let map_id = self
            .maps
            .values()
            .find(|map| map.things.contains_key(&id))
            .map(|map| map.map_id)
            .ok_or(WorldError::NotFound(id))?;
        let map = self.maps.get_mut(&map_id).expect("刚找到的地图");
        let old_tile = {
            let thing = map.thing_mut(id).ok_or(WorldError::NotFound(id))?;
            let old_tile = thing.tile;
            thing.tile = destination;
            thing.snapshot.ptLoc = destination;
            old_tile
        };
        if old_tile != destination {
            map.detach(id, old_tile);
            map.attach(id, destination);
        }
        self.moving.remove(&id);
        let mut recipients = map.visible_ids(old_tile);
        recipients.extend(map.visible_ids(destination));
        recipients.sort();
        recipients.dedup();
        Ok(recipients)
    }
}

/// `enCrt_State_Move`：移动状态。完整枚举在 `SrcServer/ThingServer/CrtState*.h`，
/// P3.5 只用到「移动」这一个值。
pub const ACTION_STATE_MOVE: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    fn world_with_map() -> World {
        let mut world = World::new();
        world.create_map(1, 1000, 800).unwrap();
        world
    }

    fn actor(world: &mut World, uid: i64, dbid: i32, tile: POINTS) -> ThingId {
        let id = ThingId(uid);
        let thing = Thing::actor(id, dbid, 1, tile, format!("p{uid}").as_bytes());
        world.enter(thing).unwrap();
        id
    }

    #[test]
    fn enter_solo_has_no_visible_and_no_announce() {
        let mut world = world_with_map();
        let outcome = world
            .enter(Thing::actor(ThingId(1), 11, 1, POINTS::new(100, 100), b"a"))
            .unwrap();
        assert_eq!(outcome.me.len(), THING_PUBLIC_HEAD_LEN + 73 + 1);
        assert!(outcome.visible.is_empty());
        assert!(outcome.announce.is_empty());
        assert_eq!(world.map(1).unwrap().len(), 1);
    }

    #[test]
    fn second_actor_sees_first_and_announces_to_first() {
        let mut world = world_with_map();
        let first = actor(&mut world, 1, 11, POINTS::new(100, 100));
        let outcome = world
            .enter(Thing::actor(ThingId(2), 22, 1, POINTS::new(110, 110), b"b"))
            .unwrap();

        assert_eq!(outcome.visible.len(), 1);
        // visible[0] 的包是 UID=1 的公共现场
        assert_eq!(&outcome.visible[0][4..12], &[1u8, 0, 0, 0, 0, 0, 0, 0][..]);

        assert_eq!(outcome.announce.len(), 1);
        assert_eq!(outcome.announce[0].recipients, vec![first]);
        assert_eq!(&outcome.announce[0].packet[4..12], &[2u8, 0, 0, 0, 0, 0, 0, 0][..]);
    }

    #[test]
    fn far_away_actors_do_not_see_each_other() {
        let mut world = world_with_map();
        actor(&mut world, 1, 11, POINTS::new(0, 0));
        // (500,500) 与 (0,0) 隔了 31 格
        let outcome = world
            .enter(Thing::actor(ThingId(2), 22, 1, POINTS::new(500, 500), b"b"))
            .unwrap();
        assert!(outcome.visible.is_empty());
        assert!(outcome.announce.is_empty());
    }

    #[test]
    fn edge_grid_is_clipped_so_corner_neighbors_still_see_each_other() {
        let mut world = world_with_map();
        // 格 (0,0) 与格 (1,0) 相邻
        actor(&mut world, 1, 11, POINTS::new(15, 15));
        let outcome = world
            .enter(Thing::actor(ThingId(2), 22, 1, POINTS::new(16, 15), b"b"))
            .unwrap();
        assert_eq!(outcome.visible.len(), 1);
        assert_eq!(outcome.announce.len(), 1);
    }

    #[test]
    fn move_inside_one_grid_broadcasts_to_nine_grid() {
        let mut world = world_with_map();
        actor(&mut world, 1, 11, POINTS::new(100, 100));
        actor(&mut world, 2, 22, POINTS::new(105, 105));

        let outcome = world
            .move_along(ThingId(1), &[POINTS::new(100, 100), POINTS::new(102, 100)])
            .unwrap();

        assert!(outcome.span.is_none());
        assert_eq!(outcome.moved_to, POINTS::new(102, 100));
        assert_eq!(outcome.broadcasts.len(), 1);
        // 九宫格内包含自己与 2 号
        let mut recipients = outcome.broadcasts[0].recipients.clone();
        recipients.sort();
        assert_eq!(recipients, vec![ThingId(1), ThingId(2)]);
        assert_eq!(&outcome.broadcasts[0].packet[12..14], &[0x03u8, 0x10][..]); // ACTION_MOVE
    }

    #[test]
    fn move_across_grid_broadcasts_only_to_entered_cells() {
        let mut world = world_with_map();
        // 1 号在格 (0,0) 的东边界；2 号在格 (2,0)，只有跨到 (1,0) 后才进它的九宫格
        actor(&mut world, 1, 11, POINTS::new(15, 15));
        actor(&mut world, 2, 22, POINTS::new(40, 15));

        let before = world.map(1).unwrap().visible_ids(POINTS::new(15, 15));
        assert_eq!(before, vec![ThingId(1)]);

        let outcome = world
            .move_along(ThingId(1), &[POINTS::new(15, 15), POINTS::new(32, 15)])
            .unwrap();
        let (left, entered) = outcome.span.clone().unwrap();
        // (0,0) -> (2,0)：新进入 x=2,3 两列各 2 格；要离开的 x=0 一列 2 格
        // （x=-1 在地图外）；y=-1 / x=3 另外算好边界，见 grid.rs 的单元测试。
        assert_eq!(left.len(), 2);
        assert_eq!(entered.len(), 4);
        // 新进入的格子里有 2 号 (40,15 在格 (2,0))
        assert!(entered.contains(&2));
        // 跨格时收件人是从「新进入格子」里捞的，自己所在的格子就在里面，
        // 所以自己也收到（客户端 OnBcmMove 会按 nCtrID 跳过自己的包）。
        let recipients = outcome.broadcasts[0].recipients.clone();
        assert_eq!(recipients, vec![ThingId(1), ThingId(2)]);
    }

    /// 移动广播的包体必须逐字节对：跨格时收件人算对了、包内容错了，客户端一样看不见人走。
    ///
    /// version.1 客户端收 0x1003 的规则是「剥掉 14 字节头后第一个 u32 就是点数，
    /// 紧跟着就是点阵列」，所以这里连点阵全部下发，不像原厂 SC_CrtMove 只发首末点。
    #[test]
    fn move_broadcast_packet_encodes_full_path() {
        let mut world = world_with_map();
        actor(&mut world, 1, 11, POINTS::new(15, 15));

        let outcome = world
            .move_along(
                ThingId(1),
                &[POINTS::new(15, 15), POINTS::new(20, 15), POINTS::new(32, 15)],
            )
            .unwrap();
        let packet = &outcome.broadcasts[0].packet;

        // 14 字节动作头 + u32 点数 + 3×4 字节点（下行没有附加字段：客户端把
        // body 第一个 u32 当点数，多写 4 字节会让它读到 0 并丢弃整包）。
        assert_eq!(packet.len(), THING_ACTION_HEAD_LEN + 4 + 3 * 4);
        assert_eq!(&packet[0..2], &[5u8, 0][..], "root = CMD_ROOT_THING");
        assert_eq!(&packet[2..4], &[5u8, 0][..], "main = THING_MAIN_ACTION");
        assert_eq!(&packet[4..8], &1i32.to_le_bytes()[..], "uid = 1 号实体");
        assert_eq!(&packet[12..14], &[0x03u8, 0x10][..]); // ACTION_MOVE
        assert_eq!(&packet[14..18], &3u32.to_le_bytes()[..], "点数是 body 第一个 u32");
        assert_eq!(&packet[18..22], &[0x0F, 0x00, 0x0F, 0x00], "首点 (15,15)");
        assert_eq!(&packet[22..26], &[0x14, 0x00, 0x0F, 0x00], "第二点 (20,15)");
        assert_eq!(&packet[26..30], &[0x20, 0x00, 0x0F, 0x00], "末点 (32,15)");
    }

    /// 单点路径必须补成「起点 + 终点」两点再广播。
    ///
    /// NPC/怪物每次只走一格，传进来的 path 只有 1 个点。客户端
    /// `ThingClient!0x10016CE0` 看到点数 == 1 会走 `sub_10019AC0`（动作 11，
    /// 只摆位置、站着不动），只有 >= 2 点才播走路动画并按路径算朝向。
    /// 一旦这里退回单点，表现就是「怪物在动，但所有怪朝同一个方向」。
    #[test]
    fn move_single_point_broadcasts_two_points() {
        let mut world = world_with_map();
        actor(&mut world, 1, 11, POINTS::new(15, 15));

        let outcome = world
            .move_along(ThingId(1), &[POINTS::new(20, 15)])
            .unwrap();
        let packet = &outcome.broadcasts[0].packet;

        assert_eq!(
            packet.len(),
            THING_ACTION_HEAD_LEN + 4 + 2 * 4,
            "单点要补成两点：头 + 点数 + 2×点"
        );
        assert_eq!(&packet[14..18], &2u32.to_le_bytes()[..], "点数补成 2");
        assert_eq!(&packet[18..22], &[0x0F, 0x00, 0x0F, 0x00], "补的起点 (15,15)");
        assert_eq!(&packet[22..26], &[0x14, 0x00, 0x0F, 0x00], "终点 (20,15)");

        // 朝向必须按「起点 → 终点」更新，不能停在出生时的值。
        let expected = hx2_proto::wire::calc_direction8_tile(
            POINTS::new(15, 15),
            POINTS::new(20, 15),
        );
        let map = world.map(1).unwrap();
        let thing = map.thing(ThingId(1)).unwrap();
        assert_eq!(thing.snapshot.nDir, expected, "单点移动也要更新朝向");
        assert_eq!(thing.tile, POINTS::new(20, 15));
    }

    #[test]
    fn move_updates_tile_and_keeps_grid_index_consistent() {
        let mut world = world_with_map();
        actor(&mut world, 1, 11, POINTS::new(0, 0));
        world
            .move_along(ThingId(1), &[POINTS::new(0, 0), POINTS::new(100, 100)])
            .unwrap();

        let map = world.map(1).unwrap();
        let thing = map.thing(ThingId(1)).unwrap();
        assert_eq!(thing.tile, POINTS::new(100, 100));
        // 旧格子必须被清空
        assert!(map.cell_things(0).is_empty());
        // 新格子能找到它
        let new_grid = map.grid.grid_id(POINTS::new(100, 100));
        assert_eq!(map.cell_things(new_grid), vec![ThingId(1)]);
    }

    /// 下线的人必须给还看得见他的人发 0x1002，否则对方屏幕上留一个不动的影子。
    #[test]
    fn leave_broadcasts_destroy_to_whoever_could_see_it() {
        let mut world = world_with_map();
        let leaving = actor(&mut world, 1, 11, POINTS::new(100, 100));
        actor(&mut world, 2, 22, POINTS::new(105, 105));

        let broadcasts = world.leave(leaving).expect("转身离开失败");
        assert_eq!(broadcasts.len(), 1);
        // 收件人里不能有已经走掉的自己
        assert_eq!(broadcasts[0].recipients, vec![ThingId(2)]);
        assert_eq!(broadcasts[0].packet.len(), THING_ACTION_HEAD_LEN);
        assert_eq!(&broadcasts[0].packet[0..2], &[5u8, 0][..]);
        assert_eq!(&broadcasts[0].packet[2..4], &[5u8, 0][..]);
        assert_eq!(&broadcasts[0].packet[12..14], &[0x02u8, 0x10][..]); // ACTION_DESTROY
    }

    #[test]
    fn leave_removes_from_grid_and_registry() {
        let mut world = world_with_map();
        let id = actor(&mut world, 1, 11, POINTS::new(0, 0));
        world.leave(id).unwrap();
        let map = world.map(1).unwrap();
        assert_eq!(map.len(), 0);
        assert!(map.cell_things(0).is_empty());
        assert_eq!(world.leave(id), Err(WorldError::NotFound(id)));
    }

    #[test]
    fn rejects_duplicate_uid_and_unknown_map() {
        let mut world = world_with_map();
        let id = actor(&mut world, 1, 11, POINTS::new(0, 0));
        let duplicate = Thing::actor(id, 12, 1, POINTS::new(5, 5), b"dup");
        assert_eq!(world.enter(duplicate), Err(WorldError::AlreadyExists(id)));

        let mut missing = world;
        let orphan = Thing::actor(ThingId(9), 90, 42, POINTS::new(0, 0), b"x");
        assert_eq!(missing.enter(orphan), Err(WorldError::MapNotFound(42)));
    }

    #[test]
    fn empty_path_is_rejected() {
        let mut world = world_with_map();
        let id = actor(&mut world, 1, 11, POINTS::new(0, 0));
        assert_eq!(world.move_along(id, &[]), Err(WorldError::EmptyPath));
        assert_eq!(world.move_along(ThingId(99), &[POINTS::new(0, 0)]), Err(WorldError::NotFound(ThingId(99))));
    }

    #[test]
    fn current_tile_stays_near_the_origin_right_after_a_move() {
        let mut world = world_with_map();
        let id = actor(&mut world, 1, 11, POINTS::new(10, 10));
        world
            .move_along(id, &[POINTS::new(10, 10), POINTS::new(20, 10)])
            .expect("移动应当成功");

        // 服务端自己记的位置已经是终点……
        let stored = world
            .all_things()
            .find(|thing| thing.id == id)
            .map(|thing| thing.tile)
            .expect("角色还在世界里");
        assert_eq!(stored, POINTS::new(20, 10));

        // ……但「画面上」的位置必须还在起点附近，否则距离判定会提前触发。
        let visible = world.current_tile(id).expect("角色还在世界里");
        assert!(
            visible.x < 12,
            "刚发包时画面还在起点，不能算出 {visible:?}"
        );
    }

    #[test]
    fn speed_change_rescales_the_remaining_move() {
        let mut world = world_with_map();
        let id = actor(&mut world, 1, 11, POINTS::new(10, 10));
        // 走档 LV3 = 619ms/格，10 格总时长 6190ms。
        // 客户端真实发包是逐格一个点，10 格就是 11 个点。
        let path: Vec<POINTS> = (0..=10).map(|step| POINTS::new(10 + step, 10)).collect();
        world.move_along(id, &path).expect("移动应当成功");
        let before = world.moving.get(&id).copied().expect("正在移动");
        assert_eq!(before.per_tile_ms, 619, "走档 LV3 应当是 619ms/格");
        assert_eq!(before.total_tiles, 10, "总格数 = 路径点数 - 1（路径含起点）");

        // 提速到走档 LV4 = 464ms/格：剩余路程要按新步长重算，总时长变短。
        world.set_speed_level(id, 4).expect("改速应当成功");
        let after = world.moving.get(&id).copied().expect("还在移动");
        assert_eq!(after.per_tile_ms, 464, "提速后应当换成新步长");
        assert!(
            after.until < before.until,
            "提速后剩余时间必须变短（before={:?} after={:?}）",
            before.until,
            after.until
        );
    }
}
