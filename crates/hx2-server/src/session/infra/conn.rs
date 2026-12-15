//! 一条客户端连接的收发封装：TCP 字节流 ↔ 明文协议包。
//!
//! 两个方向用的不是同一套加密，别搞混：
//!
//! - 客户端 → 服务端：`MEncrypter`，8 字节 DES 头 + 圆整到 4 的正文 + CRC，
//!   见 `hx2_proto::crypt_stream::decrypt_client_packet`。
//! - 服务端 → 客户端：`CStreamEncrypter(FALSE)` 弱加密，无头、无 CRC、不圆整，
//!   见 `hx2_proto::crypt_stream::encrypt_server_body`。
//!
//! 两个方向都套 `[u16 LE 密文长度][密文]` 的帧头（`hx2_net::frame`），长度不含帧头本身。

use std::io::{self, Read, Write};
use std::net::TcpStream;

use hx2_net::frame::{FrameDecoder, FrameError, MAX_RECVBUF_LEN};
use hx2_proto::crypt::{des_key_schedule, DES_KEY_HX2};
use hx2_proto::crypt_stream::{decrypt_client_packet, encrypt_server_body, CryptoError};

pub struct Connection {  // 一条连接。一个 TCP 流一个实例，内部记住 `byFlag` 递推状态。
    stream: TcpStream,
    decoder: FrameDecoder,
    schedule: [u32; 32],
    /// 上一个收到的 `byFlag`；新连接从 0 起，因为客户端 `MEncrypter` 构造时
    /// `m_byLastSendFlag = 0`、发包前先自增（`MEncrypter.cpp` 构造函数与 `Encrypt`），
    last_flag: u8,  // 所以**第一个包的 byFlag 是 1 而不是 0**。
}

impl Connection {
    pub fn new(stream: TcpStream) -> io::Result<Self> {
        // 局域网小包交互为主，关 Nagle 免得 64ms tick 里攒包。
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            decoder: FrameDecoder::new(),
            schedule: des_key_schedule(&DES_KEY_HX2),
            last_flag: 0,
        })
    }

    pub fn peer(&self) -> String {  // 对端地址，只用于日志。
        self.stream
            .peer_addr()
            .map(|address| address.to_string())
            .unwrap_or_else(|_| "unknown".to_string())
    }

    /// 阻塞读一次并解出本批明文包。对端正常关闭返回 `Ok(None)`。
    ///
    pub fn recv(&mut self) -> io::Result<Option<Vec<Vec<u8>>>> {  // 一次读可能切出 0 个包（半包留在 `FrameDecoder` 里），也可能切出多个（粘包）。
        let mut raw = [0u8; MAX_RECVBUF_LEN];
        let count = self.stream.read(&mut raw)?;
        if count == 0 {
            return Ok(None);
        }

        let frames = self.decoder.feed(&raw[..count]).map_err(frame_to_io)?;
        let mut packets = Vec::with_capacity(frames.len());
        for frame in frames {
            let mut plain = [0u8; MAX_RECVBUF_LEN];
            let (length, flag) =
                decrypt_client_packet(&self.schedule, &frame, self.last_flag, &mut plain)
                    .map_err(crypto_to_io)?;
            self.last_flag = flag;
            packets.push(plain[..length].to_vec());
        }
        Ok(Some(packets))
    }

    pub fn send(&mut self, body: &[u8]) -> io::Result<()> {  // 发一个明文包（已含 root + main 头）。内部负责弱加密和加帧头。
        let frame = frame_packet(body)?;
        self.stream.write_all(&frame)
    }

    /// 复制一条底层流，给专门的写线程用。
    ///
    /// 服务端 → 客户端是弱加密、无 byFlag 状态，所以写线程独立加密不会和
    /// 读线程的 DES 序号打起来。但**同一时刻只能有一个写者**：
    pub fn try_clone_stream(&self) -> io::Result<TcpStream> {  // 拿到副本之后，主线程就别再直接调 `send` 了，否则包会被撕开。
        self.stream.try_clone()
    }
}

pub fn frame_packet(body: &[u8]) -> io::Result<Vec<u8>> {  // 把明文包装成「u16 长度 + 弱加密正文」。写线程和 `Connection::send` 共用。
    let mut cipher = vec![0u8; body.len()];
    let length = encrypt_server_body(body, &mut cipher).map_err(crypto_to_io)?;
    let mut frame = (length as u16).to_le_bytes().to_vec();
    frame.extend_from_slice(&cipher[..length]);
    Ok(frame)
}

fn frame_to_io(error: FrameError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("切帧失败: {error:?}"))
}

fn crypto_to_io(error: CryptoError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("加解密失败: {error:?}"))
}
