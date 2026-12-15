//! 包投递：把已组好的字节交给这条连接唯一的写队列。

use std::io;
use std::sync::mpsc::Sender;

/// 把包投进这条连接唯一的写队列。写线程已退出就当连接断了。
pub(crate) fn send_via(writer: &Sender<Vec<u8>>, packet: &[u8]) -> io::Result<()> {
    writer
        .send(packet.to_vec())
        .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "写线程已退出"))
}
