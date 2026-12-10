//! TCP 字节流 → 完整帧的切分。
//!
//! 源码依据：`SrcServer/SocketSystem/SingleRecver.cpp:128-255`（`CSingleRecver::OnRecv`）。
//!
//! # 线格式
//!
//! ```text
//! +--------+---------------------------+
//! | u16 LE |  declared 字节的密文包      |
//! +--------+---------------------------+
//!          ^ 8 字节 DES 头 + 圆整到 4 的正文（见 hx2-proto::crypt_stream）
//! ```
//!
//! 长度字段是**密文包**的长度，**不含**这 2 字节前缀。这一点从 C 源码可以确定：
//!
//! ```c
//! wCmdLen = *((WORD*)buf);                       // 读前 2 字节
//! if (nLen - sizeof(WORD) >= wCmdLen) {          // 剩余要够 wCmdLen
//!     buf += sizeof(WORD); nLen -= sizeof(WORD);
//!     ProcFullPackage((BYTE*)buf, wCmdLen);      // 正文指针 + 正文长度
//! }
//! ```
//!
//! # 与 C 版的已知差异
//!
//! 1. C 的组包缓冲 `m_Buffer` 是固定 `MAX_RECVBUF_LEN`（4096）字节，但半包路径最多要
//!    存 `2 + 4095` 字节；这里用 `Vec` 不受该限制，另设 2 倍上限防内存被灌爆。
//! 2. C 在「声明的长度 > 4096」时，半包分支 `closesocket` 关连接，而首次接收分支只是
//!    `return` 静默丢弃整批数据。静默丢弃会让后续字节流错位（下一次从包体中间开始读长度），
//!    所以这里统一返回 [`FrameError::LengthTooLarge`]，由调用方关连接。
//! 3. C 有 `m_nRecvLeavedLen == sizeof(BYTE)`（只剩 1 字节）的特殊分支：先补 1 字节凑够
//!    长度字段再判断。这里是顺序解析，天然处理任意切分点，不需要该分支。

pub const MAX_RECVBUF_LEN: usize = 4096;  // 单个包的最大长度，`DSocketSystem.h:5` 的 `MAX_RECVBUF_LEN`。

pub const LENGTH_PREFIX_LEN: usize = 2;  // 长度前缀的宽度。

/// 帧切分失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    LengthTooLarge { declared: u16 },  // 声明的包长超过 [`MAX_RECVBUF_LEN`]。调用方应当关闭连接。
    BufferOverflow { pending: usize },  // 未成帧的字节堆积过多（超过 2 个最大包），说明对端没按格式发。
}

/// 把连续的 TCP 字节流切成一个个密文包。
///
/// 一个连接一个实例；`feed` 可以被任意切分地反复调用（半包留在内部）。
#[derive(Debug, Default)]
pub struct FrameDecoder {
    pending: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self { pending: Vec::new() }
    }

    pub fn pending_len(&self) -> usize {  // 当前还没凑成完整帧的字节数。
        self.pending.len()
    }

    /// 喂入新到的字节，返回本次凑出的全部完整帧（密文包，不含 2 字节长度前缀）。
    ///
    pub fn feed(&mut self, bytes: &[u8]) -> Result<Vec<Vec<u8>>, FrameError> {  // 一次 `feed` 可能切出 0 个、1 个或多个帧（粘包）。
        self.pending.extend_from_slice(bytes);
        let mut frames = Vec::new();
        let mut offset = 0;

        loop {
            let rest = &self.pending[offset..];
            if rest.len() < LENGTH_PREFIX_LEN {
                break;
            }

            let declared = u16::from_le_bytes([rest[0], rest[1]]) as usize;
            if declared > MAX_RECVBUF_LEN {
                return Err(FrameError::LengthTooLarge {
                    declared: declared as u16,
                });
            }

            if rest.len() < LENGTH_PREFIX_LEN + declared {
                break;
            }

            frames.push(rest[LENGTH_PREFIX_LEN..LENGTH_PREFIX_LEN + declared].to_vec());
            offset += LENGTH_PREFIX_LEN + declared;
        }

        self.pending.drain(..offset);

        if self.pending.len() > MAX_RECVBUF_LEN * 2 {
            return Err(FrameError::BufferOverflow {
                pending: self.pending.len(),
            });
        }

        Ok(frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn framed(payload: &[u8]) -> Vec<u8> {
        let mut out = (payload.len() as u16).to_le_bytes().to_vec();
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn single_complete_frame() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&framed(&[1, 2, 3, 4])).unwrap();
        assert_eq!(frames, vec![vec![1, 2, 3, 4]]);
        assert_eq!(decoder.pending_len(), 0);
    }

    #[test]
    fn sticky_frames_in_one_feed() {
        let mut stream = framed(&[1, 2, 3]);
        stream.extend(framed(&[9]));
        stream.extend(framed(&[7, 7]));
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&stream).unwrap();
        assert_eq!(frames, vec![vec![1, 2, 3], vec![9], vec![7, 7]]);
    }

    #[test]
    fn split_across_feeds() {
        let mut decoder = FrameDecoder::new();
        let whole = framed(&[0xAA, 0xBB, 0xCC]);

        // 先给 1 字节：连长度都读不出
        assert!(decoder.feed(&whole[0..1]).unwrap().is_empty());
        assert_eq!(decoder.pending_len(), 1);

        // 再给 2 字节：长度读出来了，但体不够
        assert!(decoder.feed(&whole[1..3]).unwrap().is_empty());
        assert_eq!(decoder.pending_len(), 3);

        // 给剩下的
        let frames = decoder.feed(&whole[3..]).unwrap();
        assert_eq!(frames, vec![vec![0xAA, 0xBB, 0xCC]]);
        assert_eq!(decoder.pending_len(), 0);
    }

    #[test]
    fn zero_length_frame_is_legal() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[0x00, 0x00]).unwrap();
        assert_eq!(frames, vec![Vec::<u8>::new()]);
    }

    #[test]
    fn length_prefix_is_little_endian() {
        // 0x0102 = 258，小端字节序是 02 01
        let mut payload = vec![0u8; 258];
        payload[0] = 0x5A;
        payload[257] = 0xA5;
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&framed(&payload)).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].len(), 258);
        assert_eq!(frames[0][0], 0x5A);
        assert_eq!(frames[0][257], 0xA5);
    }

    #[test]
    fn rejects_oversized_declared_length() {
        let mut decoder = FrameDecoder::new();
        let mut bytes = ((MAX_RECVBUF_LEN + 1) as u16).to_le_bytes().to_vec();
        bytes.extend_from_slice(&[0u8; 8]);
        assert_eq!(
            decoder.feed(&bytes),
            Err(FrameError::LengthTooLarge {
                declared: (MAX_RECVBUF_LEN + 1) as u16
            })
        );
    }

    #[test]
    fn accepts_exactly_max_length() {
        let payload = vec![0x11u8; MAX_RECVBUF_LEN];
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&framed(&payload)).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].len(), MAX_RECVBUF_LEN);
    }

    #[test]
    fn keeps_pending_when_frame_incomplete() {
        let mut decoder = FrameDecoder::new();
        let partial = vec![0x05, 0x00, 0x01]; // 声明 5 字节，只给了 1 字节
        assert!(decoder.feed(&partial).unwrap().is_empty());
        assert_eq!(decoder.pending_len(), 3);
    }
}
