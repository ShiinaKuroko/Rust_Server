//! 容器的写操作：能不能放、放进去、拿出来、移动、交换、合并、拆分。
//!
//! 只读访问器在 `container.rs`，这里全部会改状态。

use crate::goods::{Goods, GoodsUidAllocator};

use crate::container::{Container, ContainerError};

impl Container {
    /// 这一格能不能放进去。放不下时返回具体原因，不做任何改动。
    pub fn can_accept(&self, goods: &Goods, location: i32, allow_pile: bool) -> Result<i32, ContainerError> {
        let capacity = self.capacity() as i32;
        if location >= capacity {
            return Err(ContainerError::OutOfRange {
                container: self.id,
                location,
                capacity: self.capacity(),
            });
        }
        if location < 0 {
            // 自动找位：先看能不能并到已有的同种物品上，再找空格。
            if allow_pile {
                for (index, existing) in self.iter() {
                    if existing.is_stackable_with(goods) && existing.pile_room() >= goods.number {
                        return Ok(index);
                    }
                }
            }
            return self.find_empty().ok_or(ContainerError::Full { container: self.id });
        }
        let index = self.index(location)?;
        match &self.slots[index] {
            None => Ok(location),
            Some(existing) => {
                if allow_pile && existing.is_stackable_with(goods) && existing.pile_room() >= goods.number {
                    Ok(location)
                } else {
                    Err(ContainerError::Occupied {
                        container: self.id,
                        location,
                        uid: existing.uid,
                    })
                }
            }
        }
    }

    /// 放进一格。location < 0 表示自动找位。
    ///
    /// 失败时把物品原样退回，调用方可以换一格再试或落地上 ——
    /// 不能因为放不进去就把玩家东西吞掉（CRealyGoods::SplitRealyGoods
    /// 里每一处失败都在还原数量并销毁新物品，同一个道理）。
    pub fn add(
        &mut self,
        goods: Goods,
        location: i32,
        allow_pile: bool,
    ) -> Result<i32, (Goods, ContainerError)> {
        let target = match self.can_accept(&goods, location, allow_pile) {
            Ok(target) => target,
            Err(error) => return Err((goods, error)),
        };
        let index = target as usize;
        match self.slots[index].as_mut() {
            Some(existing) => {
                // can_accept 已经保证叠得下
                existing.number += goods.number;
                self.need_save = true;
                Ok(target)
            }
            None => {
                self.slots[index] = Some(goods);
                self.need_save = true;
                Ok(target)
            }
        }
    }

    /// 把某格的东西整个拿出来。
    pub fn remove(&mut self, location: i32) -> Option<Goods> {
        let index = usize::try_from(location).ok()?;
        let taken = self.slots.get_mut(index)?.take();
        if taken.is_some() {
            self.need_save = true;
        }
        taken
    }

    /// 按 uid 拿出来，返回格位号和物品。
    pub fn take_uid(&mut self, uid: i64) -> Option<(i32, Goods)> {
        let location = self.find_uid(uid)?;
        let goods = self.remove(location)?;
        Some((location, goods))
    }

    /// 同一个容器内换格位。目标格必须空着。
    pub fn move_within(&mut self, from: i32, to: i32) -> Result<(), ContainerError> {
        let from_index = self.index(from)?;
        let to_index = self.index(to)?;
        if self.slots[from_index].is_none() {
            return Err(ContainerError::EmptySlot {
                container: self.id,
                location: from,
            });
        }
        if let Some(occupant) = &self.slots[to_index] {
            return Err(ContainerError::Occupied {
                container: self.id,
                location: to,
                uid: occupant.uid,
            });
        }
        self.slots.swap(from_index, to_index);
        self.need_save = true;
        Ok(())
    }

    /// 同容器内对调两格（目标格可以已经有东西）。
    ///
    /// 与 `move_within` 的区别：那个要求目标空，这个允许两边都有东西。
    /// 拖到已占用的格子、两件又不能叠放时走这条。
    pub fn swap_within(&mut self, from: i32, to: i32) -> Result<(), ContainerError> {
        let from_index = self.index(from)?;
        let to_index = self.index(to)?;
        if from_index == to_index {
            return Err(ContainerError::BadCount { have: 0, want: 0 });
        }
        if self.slots[from_index].is_none() {
            return Err(ContainerError::EmptySlot {
                container: self.id,
                location: from,
            });
        }
        self.slots.swap(from_index, to_index);
        self.need_save = true;
        Ok(())
    }

    /// 同容器内叠加：把 `from` 那一堆的 `count` 个并进 `to` 那一堆，返回实际转移数量。
    ///
    /// 受目标堆的叠放上限约束（`Goods::pile_room`），塞不下的留在源格；
    /// 源格被搬空时顺手清掉。
    pub fn merge_within(&mut self, from: i32, to: i32, count: i32) -> Result<i32, ContainerError> {
        let from_index = self.index(from)?;
        let to_index = self.index(to)?;
        if from_index == to_index {
            return Err(ContainerError::BadCount { have: 0, want: count });
        }
        // 先把要用的数读完，不可变借用到下面就不能再用了。
        let (have, room, stackable) = match (&self.slots[from_index], &self.slots[to_index]) {
            (Some(source), Some(target)) => {
                (source.number, target.pile_room(), source.is_stackable_with(target))
            }
            (None, _) => {
                return Err(ContainerError::EmptySlot {
                    container: self.id,
                    location: from,
                })
            }
            (_, None) => {
                return Err(ContainerError::EmptySlot {
                    container: self.id,
                    location: to,
                })
            }
        };
        if !stackable {
            return Err(ContainerError::NotStackable {
                container: self.id,
                location: to,
            });
        }
        let moved = count.min(have).min(room);
        if moved <= 0 {
            return Err(ContainerError::BadCount { have, want: count });
        }
        if let Some(target) = self.slots[to_index].as_mut() {
            target.number += moved;
        }
        let emptied = match self.slots[from_index].as_mut() {
            Some(source) => {
                source.number -= moved;
                source.number <= 0
            }
            None => false,
        };
        if emptied {
            self.slots[from_index] = None;
        }
        self.need_save = true;
        Ok(moved)
    }

    /// 把某格的东西搬到另一个容器。目标格必须空着（要叠放请用 add）。
    pub fn move_to(
        &mut self,
        from: i32,
        target: &mut Container,
        to: i32,
    ) -> Result<i32, ContainerError> {
        if self.slots.get(from as usize).map_or(true, |slot| slot.is_none()) {
            return Err(ContainerError::EmptySlot {
                container: self.id,
                location: from,
            });
        }
        let destination = target.index(to)?;
        if let Some(occupant) = &target.slots[destination] {
            return Err(ContainerError::Occupied {
                container: target.id,
                location: to,
                uid: occupant.uid,
            });
        }
        let goods = self.remove(from).expect("上面刚检查过非空");
        target.slots[destination] = Some(goods);
        target.need_save = true;
        Ok(to)
    }

    /// 拆出一部分送到另一个容器，返回新物品的 uid。
    ///
    /// 顺序照 CRealyGoods::SplitRealyGoods：
    ///   1. 找目标格（-1 自动找），找不到直接拒，不动源物品；
    ///   2. 拆（0 < count < 本堆数量，拆全部要走走位不走这里）；
    ///   3. 放进目标格。
    /// 第 1 步先做，所以第 3 步不会失败，不需要回滚逻辑。
    pub fn split_to(
        &mut self,
        from: i32,
        count: i32,
        target: &mut Container,
        to: i32,
        allocator: &mut GoodsUidAllocator,
    ) -> Result<i64, ContainerError> {
        let from_index = self.index(from)?;
        let have = match &self.slots[from_index] {
            Some(goods) => goods.number,
            None => {
                return Err(ContainerError::EmptySlot {
                    container: self.id,
                    location: from,
                })
            }
        };
        if count <= 0 || count >= have {
            return Err(ContainerError::BadCount { have, want: count });
        }

        let destination = if to < 0 {
            target.find_empty().ok_or(ContainerError::Full {
                container: target.id,
            })?
        } else {
            let index = target.index(to)?;
            if let Some(occupant) = &target.slots[index] {
                return Err(ContainerError::Occupied {
                    container: target.id,
                    location: to,
                    uid: occupant.uid,
                });
            }
            to
        };

        let new_uid = allocator.allocate();
        let piece = {
            let goods = self.slots[from_index]
                .as_mut()
                .expect("上面刚检查过非空");
            match goods.split(count, new_uid) {
                Some(piece) => piece,
                None => return Err(ContainerError::BadCount { have, want: count }),
            }
        };
        self.need_save = true;
        target.slots[destination as usize] = Some(piece);
        target.need_save = true;
        Ok(new_uid)
    }

    fn index(&self, location: i32) -> Result<usize, ContainerError> {
        let capacity = self.capacity() as i32;
        if location < 0 || location >= capacity {
            return Err(ContainerError::OutOfRange {
                container: self.id,
                location,
                capacity: self.capacity(),
            });
        }
        Ok(location as usize)
    }
}
