//! 消息订阅与派发。
//!
//! 源码依据：`SrcServer/GameServer/MessageDispatch.cpp:70-225`。
//!
//! # C 版的结构
//!
//! ```c
//! #define ROOTCMD_MAX_KEY   128
//! #define THINGCMD_MAX_KEY  128
//! #define CENTERCMD_MAX_KEY 128
//!
//! list<IMsgRootDispatchSink*>     m_pMessageRootSink[ROOTCMD_MAX_KEY];      // 按 wKeyRoot
//! list<IRootThingDispatchSink*>   m_pMessageThingSink[THINGCMD_MAX_KEY];    // 按 wKeyMain
//! list<ICenterServerDispatchSink*> m_pMessageCenterSink[CENTERCMD_MAX_KEY];
//! list<ICenterActorDispatchSink*>  m_pMessageCenterActorSink[CENTERCMD_MAX_KEY];
//!
//! // 订阅：插到链表头部
//! m_pMessageRootSink[wRootCmd].insert(m_pMessageRootSink[wRootCmd].begin(), pSink);
//!
//! // 派发：从头部遍历到尾部
//! for (it = list.begin(); it != list.end(); ++it) { (*it)->OnRecv(pActor, buf, nLen); }
//! ```
//!
//! # 必须照抄的三条语义
//!
//! 1. **后订阅者先收到**（`insert(begin)` + 顺序遍历 = LIFO）。
//! 2. **不短路**：一次派发会调用该命令的**所有**订阅者，没有「谁先处理完就停」。
//! 3. **越界即丢弃**：`wCmd >= 128` 的订阅和派发都被静默忽略，不报错。
//!
//! # 与 C 版的两处差异（都是修 bug，写在这里以免以后有人以为是漏抄）
//!
//! 1. C 的 `AddMessageSink` 不查重，同一个 sink 订阅两次就会被调用两次。
//!    这里加了幂等判断（已经在表里就返回 `false`），因为重复注册只会放大副作用。
//! 2. C 把 sink 存成裸指针，生命周期完全靠调用方保证；这里存 [`SinkId`]（u32 句柄），
//!    真正的对象由调用方用自己的容器持有。这样派发时不必持有 `&mut`，也就不需要 `unsafe`。

pub const ROOTCMD_MAX_KEY: usize = 128;  // `ROOTCMD_MAX_KEY`：按 `wKeyRoot` 订阅的桶数。
pub const THINGCMD_MAX_KEY: usize = 128;  // `THINGCMD_MAX_KEY`：按 `wKeyMain` 订阅的桶数。
pub const CENTERCMD_MAX_KEY: usize = 128;  // `CENTERCMD_MAX_KEY`：中心服消息的桶数。

pub type SinkId = u32;  // 订阅者句柄。调用方自己维护 `SinkId -> 对象` 的映射。

/// 一张订阅表：`N` 个命令桶，每个桶里存按 LIFO 排序的订阅者。
///
/// `N` 由 C 的宏决定（root/thing/center 都是 128）。
#[derive(Debug)]
pub struct SinkTable<const N: usize> {
    buckets: [Vec<SinkId>; N],
}

impl<const N: usize> Default for SinkTable<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> SinkTable<N> {
    pub fn new() -> Self {
        Self {
            buckets: std::array::from_fn(|_| Vec::new()),
        }
    }

    /// 订阅命令 `cmd`。返回 `false` 表示越界、或该 sink 已经订阅过。
    ///
    pub fn subscribe(&mut self, cmd: u16, sink: SinkId) -> bool {  // 插入到桶首，与 C 的 `insert(begin())` 一致，保证后订阅者先收到。
        let index = cmd as usize;
        if index >= N {
            return false;
        }
        if self.buckets[index].contains(&sink) {
            return false;
        }
        self.buckets[index].insert(0, sink);
        true
    }

    pub fn unsubscribe(&mut self, cmd: u16, sink: SinkId) -> bool {  // 取消订阅。返回 `false` 表示越界或本来就没订阅。
        let index = cmd as usize;
        if index >= N {
            return false;
        }
        match self.buckets[index].iter().position(|s| *s == sink) {
            Some(position) => {
                self.buckets[index].remove(position);
                true
            }
            None => false,
        }
    }

    /// 该命令的订阅者，**按派发顺序**（后订阅的在前）。
    ///
    pub fn subscribers(&self, cmd: u16) -> &[SinkId] {  // 调用方必须遍历完整切片——C 版不短路，这里也不提供「取第一个」的快捷方法。
        let index = cmd as usize;
        if index >= N {
            return &[];
        }
        &self.buckets[index]
    }

    pub fn subscriber_count(&self, cmd: u16) -> usize {  // 某个命令桶里有多少订阅者。
        self.subscribers(cmd).len()
    }

    pub fn total_subscriptions(&self) -> usize {  // 整张表里所有订阅关系的总数（调试用）。
        self.buckets.iter().map(|bucket| bucket.len()).sum()
    }
}

/// C 的 `CMessageDispatch`：四张表放在一起。
#[derive(Debug, Default)]
pub struct MessageDispatch {
    pub root: SinkTable<ROOTCMD_MAX_KEY>,  // 对应 `m_pMessageRootSink`：玩家客户端包按 `wKeyRoot` 路由。
    pub thing: SinkTable<THINGCMD_MAX_KEY>,  // 对应 `m_pMessageThingSink`：`CMD_ROOT_THING` 下的包再按 `wKeyMain` 路由。
    pub center: SinkTable<CENTERCMD_MAX_KEY>,  // 对应 `m_pMessageCenterSink`：中心服消息。
    pub center_actor: SinkTable<CENTERCMD_MAX_KEY>,  // 对应 `m_pMessageCenterActorSink`：`SendDataToActor` 的消息。
}

impl MessageDispatch {
    pub fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_subscriber_runs_first() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        assert!(table.subscribe(5, 1));
        assert!(table.subscribe(5, 2));
        assert!(table.subscribe(5, 3));
        // C 的 insert(begin) + 顺序遍历 => 3, 2, 1
        assert_eq!(table.subscribers(5), &[3, 2, 1]);
    }

    #[test]
    fn dispatch_calls_every_subscriber_not_just_first() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        table.subscribe(7, 10);
        table.subscribe(7, 11);
        let order: Vec<SinkId> = table.subscribers(7).to_vec();
        assert_eq!(order.len(), 2, "两个订阅者都要被调用，不能短路");
        assert_eq!(order, vec![11, 10]);
    }

    #[test]
    fn out_of_range_command_is_ignored() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        assert!(!table.subscribe(128, 1));
        assert_eq!(table.subscriber_count(128), 0);
        assert!(!table.unsubscribe(128, 1));
    }

    #[test]
    fn subscribe_is_idempotent() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        assert!(table.subscribe(3, 42));
        assert!(!table.subscribe(3, 42), "重复订阅应返回 false");
        assert_eq!(table.subscriber_count(3), 1);
    }

    #[test]
    fn unsubscribe_removes_only_that_sink() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        table.subscribe(9, 1);
        table.subscribe(9, 2);
        table.subscribe(9, 3);
        assert!(table.unsubscribe(9, 2));
        assert_eq!(table.subscribers(9), &[3, 1]);
        assert!(!table.unsubscribe(9, 2), "已经移除过了");
    }

    #[test]
    fn resubscribe_moves_sink_to_front() {
        let mut table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        table.subscribe(1, 100);
        table.subscribe(1, 200);
        assert!(table.unsubscribe(1, 100));
        assert!(table.subscribe(1, 100));
        assert_eq!(table.subscribers(1), &[100, 200]);
    }

    #[test]
    fn empty_table_reports_nothing() {
        let table: SinkTable<ROOTCMD_MAX_KEY> = SinkTable::new();
        assert!(table.subscribers(0).is_empty());
        assert_eq!(table.total_subscriptions(), 0);
    }

    #[test]
    fn four_tables_are_independent() {
        let mut dispatch = MessageDispatch::new();
        dispatch.root.subscribe(5, 1);
        dispatch.thing.subscribe(5, 2);
        dispatch.center.subscribe(5, 3);
        dispatch.center_actor.subscribe(5, 4);
        assert_eq!(dispatch.root.subscribers(5), &[1]);
        assert_eq!(dispatch.thing.subscribers(5), &[2]);
        assert_eq!(dispatch.center.subscribers(5), &[3]);
        assert_eq!(dispatch.center_actor.subscribers(5), &[4]);
    }
}
