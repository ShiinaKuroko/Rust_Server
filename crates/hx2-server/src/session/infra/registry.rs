//! 在线会话注册表：把「世界里的实体」映射到「能给客户端发包的管道」。
//!
//! 世界层只认得 `ThingId`，不认识 TCP。广播时按 ThingId 查通道，
//! 由通道末端那条连接专属的写线程真正落盘到 socket。
//!
//! 为什么要单写线程：`TcpStream::write_all` 不保证一次整包原子，主线程发
//! 协议应答、广播线程发别人进出，两边同时写会把包撕开。所以约定
//! **一条连接只有一个写者** —— 主线程也往这条通道投包。

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::Mutex;

/// 一个在线玩家的发包通道表。
#[derive(Default)]
pub struct SessionRegistry {
    senders: Mutex<HashMap<i64, Sender<Vec<u8>>>>,
}

impl SessionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, thing_id: i64, sender: Sender<Vec<u8>>) {
        if let Ok(mut senders) = self.senders.lock() {
            senders.insert(thing_id, sender);
        }
    }

    pub fn unregister(&self, thing_id: i64) {
        if let Ok(mut senders) = self.senders.lock() {
            senders.remove(&thing_id);
        }
    }

    /// 发给一个会话；通道已断（对端走了、写线程退了）就返回 false。
    pub fn send(&self, thing_id: i64, packet: &[u8]) -> bool {
        let Ok(senders) = self.senders.lock() else {
            return false;
        };
        match senders.get(&thing_id) {
            Some(sender) => sender.send(packet.to_vec()).is_ok(),
            None => false,
        }
    }

    /// 借出某个会话的写通道（`Sender` 可 Clone）。调用方在锁外自己发，
    /// 这样可以一次投递多个包而不用反复加锁。
    pub fn sender_of(&self, thing_id: i64) -> Option<Sender<Vec<u8>>> {
        let senders = self.senders.lock().ok()?;
        senders.get(&thing_id).cloned()
    }

    /// 群发，返回投递成功的条数。收件人不在线算失败，不算错。
    pub fn send_many(&self, thing_ids: &[i64], packet: &[u8]) -> usize {
        thing_ids
            .iter()
            .filter(|thing_id| self.send(**thing_id, packet))
            .count()
    }

    pub fn online_count(&self) -> usize {
        self.senders
            .lock()
            .map(|senders| senders.len())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broadcasts_only_to_registered_sessions() {
        let registry = SessionRegistry::new();
        let (one_tx, one_rx) = std::sync::mpsc::channel();
        let (two_tx, two_rx) = std::sync::mpsc::channel();
        registry.register(1, one_tx);
        registry.register(2, two_tx);

        assert_eq!(registry.online_count(), 2);
        // 3 号不在线，不能算投递成功
        assert_eq!(registry.send_many(&[1, 2, 3], b"hi"), 2);
        assert_eq!(one_rx.try_recv().unwrap(), b"hi".to_vec());
        assert_eq!(two_rx.try_recv().unwrap(), b"hi".to_vec());
    }

    #[test]
    fn unregister_stops_delivery() {
        let registry = SessionRegistry::new();
        let (tx, rx) = std::sync::mpsc::channel();
        registry.register(7, tx);
        registry.unregister(7);
        assert!(!registry.send(7, b"gone"));
        assert_eq!(registry.online_count(), 0);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn sender_of_hands_out_a_usable_channel() {
        let registry = SessionRegistry::new();
        let (tx, rx) = std::sync::mpsc::channel();
        registry.register(11, tx);

        let sender = registry.sender_of(11).expect("在线角色应该有通道");
        sender.send(b"pushed".to_vec()).unwrap();
        assert_eq!(rx.try_recv().unwrap(), b"pushed".to_vec());

        // 不在线的角色拿不到通道，调用方据此决定「只写库、不推送」
        assert!(registry.sender_of(12).is_none());
    }
}
