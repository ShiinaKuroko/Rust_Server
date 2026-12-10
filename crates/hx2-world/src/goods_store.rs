//! 物品账本的存档互转：`SGoodsGet_GetSet` 行 ↔ 运行期 `Goods`。
//!
//! 只做字段搬运，不做规则判定。认不出的 goods_id 照样保留，越界格位直接丢。

use hx2_config::goods::GoodsTable;
use hx2_proto::contracts_db::SGoodsGet_GetSet;

use crate::goods::Goods;
use crate::goods_book::GoodsBook;

/// 物品实例 uid：由「容器 + 格位 + 物品内容」算出的稳定指纹。
///
/// 为什么不用自增分配：物品账本每次从数据库重建（`load_goods_book`），自增分配
/// 每重建一次就发出全新的一批 uid，客户端回传的 uid 永远对不上账本 —— 拖动会被
/// 判成「物品不存在」而整包重发，玩家看到的是「拖完弹回去」。
///
/// 为什么不能只用「容器 + 格位」当 uid（旧做法 `0x10000 + 容器*64 + 格位`）：
/// 同一格换内容时 uid 不变，客户端 `CContainer::OnUpdate`
/// （ContainerClient.dll!`0x10001750`）命中 `if (v16 == v29) { SetAux; continue; }`
/// 不重建对象 —— 装备拖到原来放药水的格子上，图标还是药水。
/// 把内容一起喂进指纹，换内容必然换 uid。
fn stable_goods_uid(actor_id: i32, record: &SGoodsGet_GetSet) -> i64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a 64 位偏移基数
    for bytes in [
        actor_id.to_le_bytes().as_slice(),
        record.lGoodsID.to_le_bytes().as_slice(),
        record.lNum.to_le_bytes().as_slice(),
        record.lTime.to_le_bytes().as_slice(),
        record.ItemName.as_slice(),
    ] {
        feed_fnv1a(&mut hash, bytes);
    }
    feed_fnv1a(&mut hash, &[record.lContainerID, record.lPlace]);
    // 必须落在 32 位内：协议里 uid_low 是 u32（`ContainerRecord::uid_low`、
    // 上行 `ContainerMoveRequest.uid_low` 都是），超出的高位在下发时被截断，
    // 客户端回传的就是截断后的值，账本里永远找不到 —— 表现是「拖不动」。
    // uid 0 在协议里表示「无」，所以 0 抬成 1。
    (hash as u32).max(1) as i64
}

fn feed_fnv1a(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash ^= byte as u64;
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

impl GoodsBook {
    pub fn from_records(actor_id: i32, records: &[SGoodsGet_GetSet], table: &GoodsTable) -> Self {
        let mut book = Self::new(actor_id);
        for record in records {
            let container_id = record.lContainerID as u32;
            let place = record.lPlace as i32;
            let uid = stable_goods_uid(actor_id, record);
            let goods = Goods::from_db(uid, record, table.get(record.lGoodsID));
            let Some(container) = book.containers.get_mut(&container_id) else {
                continue;
            };
            // 原样放：allow_pile = false，存档里每行是独立实体，不能合并。
            let _ = container.add(goods, place, false);
        }
        book
    }

    /// 导出成存档行。只有 `need_save` 的容器会被写回。
    pub fn to_records(&self) -> Vec<SGoodsGet_GetSet> {
        let mut rows = Vec::new();
        for (id, container) in &self.containers {
            if !container.need_save {
                continue;
            }
            for (place, goods) in container.iter() {
                rows.push(goods.to_db(*id as u8, place as u8));
            }
        }
        rows
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(container_id: u8, place: u8, goods_id: i32, number: i16) -> SGoodsGet_GetSet {
        let mut row = SGoodsGet_GetSet::default();
        row.lContainerID = container_id;
        row.lPlace = place;
        row.lGoodsID = goods_id;
        row.lNum = number;
        row
    }

    #[test]
    fn same_content_keeps_same_uid() {
        let row = record(2, 0, 2000, 50);
        assert!(stable_goods_uid(16, &row) > 0);
        // uid_low 是 u32，指纹必须落在这个范围内，否则下发被截断、客户端回传对不上。
        assert!(stable_goods_uid(16, &row) <= u32::MAX as i64);
        assert_eq!(stable_goods_uid(16, &row), stable_goods_uid(16, &row));
    }

    #[test]
    fn changing_slot_content_changes_uid() {
        // 同一格换内容（药水 → 装备）必须换 uid，否则客户端不重建对象，图标停在旧物品上。
        assert_ne!(
            stable_goods_uid(16, &record(2, 0, 2000, 50)),
            stable_goods_uid(16, &record(2, 0, 1900, 1)),
        );
        // 同一件东西换格子也必须换 uid，否则两个格子撞 key。
        assert_ne!(
            stable_goods_uid(16, &record(2, 0, 2000, 50)),
            stable_goods_uid(16, &record(2, 1, 2000, 50)),
        );
        // 两个角色各有一件一模一样的东西，uid 不能撞。
        assert_ne!(
            stable_goods_uid(16, &record(2, 0, 2000, 50)),
            stable_goods_uid(17, &record(2, 0, 2000, 50)),
        );
        // 数量变了也要换 uid（喝掉一瓶，客户端得刷新数字）。
        assert_ne!(
            stable_goods_uid(16, &record(2, 0, 2000, 50)),
            stable_goods_uid(16, &record(2, 0, 2000, 49)),
        );
    }
}
