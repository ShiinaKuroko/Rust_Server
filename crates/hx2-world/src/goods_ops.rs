//! 账本上的操作：拆分、格内移动、跨容器移动、拖拽（含合并与交换）。
//!
//! 全部建立在 `Container` 之上，所以「放不放得下」「能不能叠」的判断只有这一处。

use crate::container::ContainerError;
use crate::goods_book::{DragKind, GoodsBook};

impl GoodsBook {
    /// 拆出 `count` 个送到目标容器的目标格（-1 = 自动找空格），返回新物品 uid。
    ///
    /// 顺序照 `CRealyGoods::SplitRealyGoods`：**先定目标格，再拆，再放**。
    /// 第一步就把「放不下」拦掉，所以拆完不会再失败、也就不需要回滚。
    pub fn split(
        &mut self,
        from_container: u32,
        from_place: i32,
        count: i32,
        to_container: u32,
        to_place: i32,
    ) -> Result<i64, ContainerError> {
        let have = self
            .containers
            .get(&from_container)
            .ok_or(ContainerError::OutOfRange {
                container: from_container,
                location: from_place,
                capacity: 0,
            })?
            .get(from_place)
            .ok_or(ContainerError::EmptySlot {
                container: from_container,
                location: from_place,
            })?
            .number;
        if count <= 0 || count >= have {
            return Err(ContainerError::BadCount { have, want: count });
        }

        // 第一步：定目标格。
        let target = self
            .containers
            .get(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location: to_place,
                capacity: 0,
            })?;
        let location = if to_place < 0 {
            target.find_empty().ok_or(ContainerError::Full {
                container: to_container,
            })?
        } else {
            if to_place >= target.capacity() as i32 {
                return Err(ContainerError::OutOfRange {
                    container: to_container,
                    location: to_place,
                    capacity: target.capacity(),
                });
            }
            if let Some(occupant) = target.get(to_place) {
                return Err(ContainerError::Occupied {
                    container: to_container,
                    location: to_place,
                    uid: occupant.uid,
                });
            }
            to_place
        };

        // 第二步：拆。
        let uid = self.allocator.allocate();
        let mut part = self
            .containers
            .get_mut(&from_container)
            .and_then(|container| container.get_mut(from_place))
            .ok_or(ContainerError::EmptySlot {
                container: from_container,
                location: from_place,
            })?
            .split(count, uid)
            .ok_or(ContainerError::BadCount { have, want: count })?;
        part.uid = uid;

        // 第三步：放。目标格第一步已经验过是空的，这里不会再失败。
        self.containers
            .get_mut(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location,
                capacity: 0,
            })?
            .add(part, location, false)
            .map_err(|(_, error)| error)?;
        Ok(uid)
    }

    /// 同一容器内换格位，返回目标格号。
    pub fn move_within(
        &mut self,
        container_id: u32,
        from: i32,
        to: i32,
    ) -> Result<i32, ContainerError> {
        self.containers
            .get_mut(&container_id)
            .ok_or(ContainerError::OutOfRange {
                container: container_id,
                location: from,
                capacity: 0,
            })?
            .move_within(from, to)?;
        Ok(to)
    }

    /// 跨容器搬一件（整堆），返回目标格号。
    ///
    /// 目标格必须先验空：先摘再放的话，放失败还得把物品塞回源格，
    /// 那是两处可能出错的地方；先验过就只剩一处。
    pub fn move_to(
        &mut self,
        from_container: u32,
        from_place: i32,
        to_container: u32,
        to_place: i32,
    ) -> Result<i32, ContainerError> {
        if from_container == to_container {
            return self.move_within(from_container, from_place, to_place);
        }
        let source = self
            .containers
            .get(&from_container)
            .ok_or(ContainerError::OutOfRange {
                container: from_container,
                location: from_place,
                capacity: 0,
            })?;
        if source.get(from_place).is_none() {
            return Err(ContainerError::EmptySlot {
                container: from_container,
                location: from_place,
            });
        }
        let target = self
            .containers
            .get(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location: to_place,
                capacity: 0,
            })?;
        let location = if to_place < 0 {
            target.find_empty().ok_or(ContainerError::Full {
                container: to_container,
            })?
        } else {
            if to_place >= target.capacity() as i32 {
                return Err(ContainerError::OutOfRange {
                    container: to_container,
                    location: to_place,
                    capacity: target.capacity(),
                });
            }
            if let Some(occupant) = target.get(to_place) {
                return Err(ContainerError::Occupied {
                    container: to_container,
                    location: to_place,
                    uid: occupant.uid,
                });
            }
            to_place
        };
        let goods = self
            .containers
            .get_mut(&from_container)
            .and_then(|container| container.remove(from_place))
            .ok_or(ContainerError::EmptySlot {
                container: from_container,
                location: from_place,
            })?;
        self.containers
            .get_mut(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location,
                capacity: 0,
            })?
            .add(goods, location, false)
            .map_err(|(_, error)| error)?;
        Ok(location)
    }

    /// 一次拖动：把 `source_place` 的东西拖到 `target_place`。
    ///
    /// 客户端只发一条移动请求（(5,7,0) 的 ContainerMoveRequest），四种语义
    /// 由**目标格当前状态**决定，不需要客户端另发指令：
    ///   - 目标空 + 整堆 → 移动；
    ///   - 目标空 + 部分 → 拆分（`number` 是拆出的数量；0 或负数按整堆算，
    ///     不能因为客户端填 0 就把东西吞掉）；
    ///   - 目标有同类可叠 → 叠加，受目标堆叠放上限约束，塞不下的留在源格；
    ///   - 目标有其它东西 → 对调（只支持整堆，部分交换没有语义）。
    pub fn drag(
        &mut self,
        source_container: u32,
        source_place: i32,
        target_container: u32,
        target_place: i32,
        number: i32,
    ) -> Result<DragKind, ContainerError> {
        if source_container == target_container && source_place == target_place {
            return Err(ContainerError::BadCount {
                have: 0,
                want: number,
            });
        }
        let source = self
            .containers
            .get(&source_container)
            .and_then(|container| container.get(source_place))
            .ok_or(ContainerError::EmptySlot {
                container: source_container,
                location: source_place,
            })?
            .clone();
        let have = source.number;
        let want = if number <= 0 { have } else { number.min(have) };

        let occupant = self
            .containers
            .get(&target_container)
            .and_then(|container| container.get(target_place))
            .cloned();
        match occupant {
            None => {
                if want < have {
                    self.split(source_container, source_place, want, target_container, target_place)?;
                    Ok(DragKind::Split { count: want })
                } else {
                    self.move_to(source_container, source_place, target_container, target_place)?;
                    Ok(DragKind::Move)
                }
            }
            Some(occupant) => {
                if source.is_stackable_with(&occupant) && occupant.pile_room() > 0 {
                    let moved = if source_container == target_container {
                        self.containers
                            .get_mut(&source_container)
                            .ok_or(ContainerError::OutOfRange {
                                container: source_container,
                                location: source_place,
                                capacity: 0,
                            })?
                            .merge_within(source_place, target_place, want)?
                    } else {
                        self.merge_across(source_container, source_place, want, target_container, target_place)?
                    };
                    Ok(DragKind::Merge { count: moved })
                } else if want >= have {
                    self.swap_across(source_container, source_place, target_container, target_place)?;
                    Ok(DragKind::Swap)
                } else {
                    // 拆一半再对调没有语义：客户端要么整堆换、要么拆到空格。
                    Err(ContainerError::BadCount { have, want })
                }
            }
        }
    }

    /// 跨容器叠加：先验后动，避免「拿走再放失败」把东西卡在中间。
    fn merge_across(
        &mut self,
        from_container: u32,
        from_place: i32,
        count: i32,
        to_container: u32,
        to_place: i32,
    ) -> Result<i32, ContainerError> {
        let (have, room, stackable) = {
            let source = self
                .containers
                .get(&from_container)
                .and_then(|container| container.get(from_place))
                .ok_or(ContainerError::EmptySlot {
                    container: from_container,
                    location: from_place,
                })?;
            let target = self
                .containers
                .get(&to_container)
                .and_then(|container| container.get(to_place))
                .ok_or(ContainerError::EmptySlot {
                    container: to_container,
                    location: to_place,
                })?;
            (
                source.number,
                target.pile_room(),
                source.is_stackable_with(target),
            )
        };
        if !stackable {
            return Err(ContainerError::NotStackable {
                container: to_container,
                location: to_place,
            });
        }
        let moved = count.min(have).min(room);
        if moved <= 0 {
            return Err(ContainerError::BadCount { have, want: count });
        }
        if let Some(target) = self
            .containers
            .get_mut(&to_container)
            .and_then(|container| container.get_mut(to_place))
        {
            target.number += moved;
        }
        let emptied = match self
            .containers
            .get_mut(&from_container)
            .and_then(|container| container.get_mut(from_place))
        {
            Some(source) => {
                source.number -= moved;
                source.number <= 0
            }
            None => false,
        };
        if emptied {
            if let Some(container) = self.containers.get_mut(&from_container) {
                container.remove(from_place);
            }
        }
        Ok(moved)
    }

    /// 跨容器对调两格。两件都先摘下来再各自放回，源格空了就不放。
    fn swap_across(
        &mut self,
        from_container: u32,
        from_place: i32,
        to_container: u32,
        to_place: i32,
    ) -> Result<(), ContainerError> {
        if from_container == to_container {
            return self
                .containers
                .get_mut(&from_container)
                .ok_or(ContainerError::OutOfRange {
                    container: from_container,
                    location: from_place,
                    capacity: 0,
                })?
                .swap_within(from_place, to_place);
        }
        let target_capacity = self
            .containers
            .get(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location: to_place,
                capacity: 0,
            })?
            .capacity();
        if to_place < 0 || to_place >= target_capacity as i32 {
            return Err(ContainerError::OutOfRange {
                container: to_container,
                location: to_place,
                capacity: target_capacity,
            });
        }
        let from_goods = self
            .containers
            .get_mut(&from_container)
            .and_then(|container| container.remove(from_place))
            .ok_or(ContainerError::EmptySlot {
                container: from_container,
                location: from_place,
            })?;
        let to_goods = self
            .containers
            .get_mut(&to_container)
            .and_then(|container| container.remove(to_place));
        self.containers
            .get_mut(&to_container)
            .ok_or(ContainerError::OutOfRange {
                container: to_container,
                location: to_place,
                capacity: 0,
            })?
            .add(from_goods, to_place, false)
            .map_err(|(_, error)| error)?;
        if let Some(goods) = to_goods {
            self.containers
                .get_mut(&from_container)
                .ok_or(ContainerError::OutOfRange {
                    container: from_container,
                    location: from_place,
                    capacity: 0,
                })?
                .add(goods, from_place, false)
                .map_err(|(_, error)| error)?;
        }
        Ok(())
    }

}
