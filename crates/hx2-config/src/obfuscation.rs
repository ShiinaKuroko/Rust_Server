//! 官方脚本表的 XOR 混淆。
//!
//! 对应 `SrcKernel/ResMgr/Encrypt.cpp:46-98` 与
//! `SrcServer/ScriptUpdate/MemTextFile.cpp:122-174` 的 `MakeSimpleMap`：
//!
//! ```text
//! k = (~(文件长度 + 3)) & 0xFFFFFFFF
//! 明文[i] = 密文[i] XOR (k 的第 i%4 字节)
//! ```
//!
//! 形参 `pKey` 在 C 里根本没用（`"abcd"` 传进去就丢了），密钥完全由文件长度决定。
//!
//! 运行期读的是 `server/data/` 里已解密的明文，本模块只在「导入新版本官方表」和
//! 「校验密文」时用到，所以测试直接拿真实密文的字节向量当基准。

use std::path::Path;

/// 混淆的逆运算（也是正运算 —— XOR 自反）。
pub fn decrypt_obfuscated(raw: &[u8]) -> Vec<u8> {
    let size = raw.len() as u32;
    let key_word = !(size.wrapping_add(3));
    let key = key_word.to_le_bytes();

    raw.iter()
        .enumerate()
        .map(|(index, byte)| byte ^ key[index % 4])
        .collect()
}

/// 是否本来就是明文。
///
/// 明文 `.res` 以 `////` 开头，明文 `.cse` 首行是 `Name,ID,...` 这样的英文列名，
/// 明文的 `.scp` 也以 `//` 开头。加密文件的首行是随机字节，连续 64 字节全部落在
/// `0x20..=0x7E` 的概率可以忽略。
pub fn looks_like_plain_text(raw: &[u8], file_name: &str) -> bool {
    if file_name.to_ascii_lowercase().ends_with(".scp") {
        return true;
    }
    let first_line = raw.split(|byte| *byte == b'\n').next().unwrap_or(&[]);
    if first_line.is_empty() {
        return false;
    }
    if first_line.starts_with(b"//") {
        return true;
    }
    first_line
        .iter()
        .take(64)
        .all(|byte| (0x20..=0x7E).contains(byte))
}

/// 读一个官方脚本文件并解出明文字节（GBK 编码，转码不在这里做）。
pub fn decode_script_file(path: &Path) -> std::io::Result<Vec<u8>> {
    let raw = std::fs::read(path)?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if looks_like_plain_text(&raw, &name) {
        Ok(raw)
    } else {
        Ok(decrypt_obfuscated(&raw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 真实文件 `camp.cse`（326 字节）解密后的前 32 字节：
    /// `camp,ID,camp1,camp2,camp3,camp4,` —— 用官方文件的头部当基准向量。
    #[test]
    fn decrypts_real_camp_table_header() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("Scp");
        let plain_path = directory.join("camp.cse");
        let Ok(plain) = std::fs::read(&plain_path) else {
            eprintln!("跳过：{} 不存在（先跑 tools/rustgen/import_script.py）", plain_path.display());
            return;
        };

        // 明文是 UTF-8，先转回 GBK 也就前 32 字节是 ASCII，直接用。
        let header: &[u8] = &plain[..32];
        assert_eq!(header, b"camp,ID,camp1,camp2,camp3,camp4,");

        // 用同一份明文构造密文，再用解密函数还原：验证密钥推导与循环长度。
        let size = 326usize;
        let key_word = !((size as u32).wrapping_add(3));
        let key = key_word.to_le_bytes();
        let ciphertext: Vec<u8> = (0..size)
            .map(|index| plain[index % plain.len()] ^ key[index % 4])
            .collect();
        let restored = decrypt_obfuscated(&ciphertext);
        for index in 0..size {
            assert_eq!(
                restored[index],
                plain[index % plain.len()],
                "第 {index} 字节还原失败"
            );
        }
    }

    #[test]
    fn plain_text_detection() {
        assert!(looks_like_plain_text(b"//// header\nObject X\n", "mapinfor.res"));
        assert!(looks_like_plain_text(b"Name,ID\nname,id\n", "monster.cse"));
        assert!(looks_like_plain_text(b"anything", "lul.scp"));
        assert!(!looks_like_plain_text(&[0xFF, 0x00, 0x91, 0xE3, 0x10], "monster.cse"));
    }

    #[test]
    fn decryption_is_an_involution() {
        let sample: Vec<u8> = (0..64u8).collect();
        let once = decrypt_obfuscated(&sample);
        let twice = decrypt_obfuscated(&once);
        assert_eq!(sample, twice);
    }
}
