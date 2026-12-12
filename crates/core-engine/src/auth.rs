//! 认证相关的密码哈希工具。
//!
//! 密码格式：`pbkdf2-sha256$<iterations>$<salt_hex>$<hash_hex>`。
//! - `iterations` = 120_000
//! - `salt` 为 `uuid::Uuid::new_v4()` 的 16 字节，手写小写 hex 编码
//! - `hash` 为 32 字节 PBKDF2-HMAC-SHA256 输出，手写小写 hex 编码
//!
//! 不引入 `hmac` / `hex` / `chrono` 等额外依赖：HMAC-SHA256 基于 `sha2::Sha256`
//! 手写，hex 编解码手写，比较使用常量时间。

use sha2::{Digest, Sha256};

/// PBKDF2 迭代次数。
pub const PBKDF2_ITERATIONS: u32 = 120_000;
/// 密码哈希算法标识。
pub const PASSWORD_HASH_SCHEME: &str = "pbkdf2-sha256";
/// 盐长度（字节），来自 `Uuid::new_v4()`。
const SALT_LEN: usize = 16;

/// 登录防枚举的常量 dummy 哈希：用户不存在时对其密码跑一次完整
/// PBKDF2 校验（120_000 迭代，与真实账号同成本），匀化响应时序，
/// 避免攻击者以耗时区分用户名是否存在。盐与摘要均为固定占位值，
/// 不对应任何真实密码；合法格式 `pbkdf2-sha256$120000$<32 hex>$<64 hex>`。
pub const DUMMY_PASSWORD_HASH: &str = "pbkdf2-sha256$120000$00000000000000000000000000000000$0000000000000000000000000000000000000000000000000000000000000000";
/// SHA-256 输出长度（字节）。
const HASH_LEN: usize = 32;
/// HMAC 块大小（SHA-256 为 64 字节）。
const HMAC_BLOCK_LEN: usize = 64;

/// 对密码做 PBKDF2-HMAC-SHA256 哈希，返回 `pbkdf2-sha256$iter$salt_hex$hash_hex`。
pub fn hash_password(password: &str) -> String {
    hash_password_with_iterations(password, PBKDF2_ITERATIONS)
}

/// 按指定迭代次数哈希。生产代码只用 [`hash_password`]（120_000）；
/// 本函数仅供测试造低成本哈希：`verify_password` 按编码串中的迭代数计算，
/// 低迭代哈希可正常校验，绝不得用于生产路径。
pub fn hash_password_with_iterations(password: &str, iterations: u32) -> String {
    debug_assert!(iterations > 0, "PBKDF2 iterations must be positive");
    let salt = uuid::Uuid::new_v4();
    let salt = salt.as_bytes();
    let mut hash = [0u8; HASH_LEN];
    pbkdf2_hmac_sha256(password.as_bytes(), salt, iterations, &mut hash);
    format!(
        "{}${}${}${}",
        PASSWORD_HASH_SCHEME,
        iterations,
        to_hex(salt),
        to_hex(&hash)
    )
}

/// 校验密码与已编码的哈希是否匹配。格式非法或参数无法解析时返回 `false`。
pub fn verify_password(password: &str, encoded: &str) -> bool {
    let Some(parsed) = ParsedHash::parse(encoded) else {
        return false;
    };
    let mut computed = vec![0u8; parsed.hash.len()];
    pbkdf2_hmac_sha256(
        password.as_bytes(),
        &parsed.salt,
        parsed.iterations,
        &mut computed,
    );
    constant_time_eq(&computed, &parsed.hash)
}

struct ParsedHash {
    iterations: u32,
    salt: Vec<u8>,
    hash: Vec<u8>,
}

impl ParsedHash {
    fn parse(encoded: &str) -> Option<Self> {
        let mut parts = encoded.split('$');
        let scheme = parts.next()?;
        if scheme != PASSWORD_HASH_SCHEME {
            return None;
        }
        let iterations: u32 = parts.next()?.parse().ok()?;
        if iterations == 0 {
            return None;
        }
        let salt = from_hex(parts.next()?)?;
        let hash = from_hex(parts.next()?)?;
        if salt.len() != SALT_LEN || hash.len() != HASH_LEN {
            return None;
        }
        // 不允许多余的段。
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            iterations,
            salt,
            hash,
        })
    }
}

/// 常量时间比较，避免按字节短路泄露信息。
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for index in 0..left.len() {
        diff |= left[index] ^ right[index];
    }
    diff == 0
}

/// PBKDF2（PKCS#5 v2.1），PRF = HMAC-SHA256。
fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32, output: &mut [u8]) {
    let block_len = HASH_LEN;
    let blocks = output.len().div_ceil(block_len);
    for block_index in 1..=blocks {
        // U1 = PRF(password, salt || INT_32_BE(block_index))
        let mut salted = Vec::with_capacity(salt.len() + 4);
        salted.extend_from_slice(salt);
        salted.extend_from_slice(&(block_index as u32).to_be_bytes());

        let mut u = hmac_sha256(password, &salted);
        let mut block = u;
        for _ in 1..iterations {
            u = hmac_sha256(password, &u);
            for byte in 0..block_len {
                block[byte] ^= u[byte];
            }
        }

        let start = (block_index - 1) * block_len;
        let end = (start + block_len).min(output.len());
        output[start..end].copy_from_slice(&block[..end - start]);
    }
}

/// HMAC-SHA256（RFC 2104）。
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; HASH_LEN] {
    let mut key_block = [0u8; HMAC_BLOCK_LEN];
    if key.len() > HMAC_BLOCK_LEN {
        key_block[..HASH_LEN].copy_from_slice(&sha256(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner_pad = [0x36u8; HMAC_BLOCK_LEN];
    let mut outer_pad = [0x5cu8; HMAC_BLOCK_LEN];
    for index in 0..HMAC_BLOCK_LEN {
        inner_pad[index] ^= key_block[index];
        outer_pad[index] ^= key_block[index];
    }

    let mut inner = Sha256::new();
    inner.update(inner_pad);
    inner.update(message);
    let inner = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(outer_pad);
    outer.update(inner);
    let out = outer.finalize();

    let mut result = [0u8; HASH_LEN];
    result.copy_from_slice(&out);
    result
}

fn sha256(data: &[u8]) -> [u8; HASH_LEN] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let out = hasher.finalize();
    let mut result = [0u8; HASH_LEN];
    result.copy_from_slice(&out);
    result
}

/// 手写小写 hex 编码。
fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// 手写 hex 解码，非法输入返回 `None`。
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut chunks = bytes.chunks_exact(2);
    for pair in &mut chunks {
        let high = hex_val(pair[0])?;
        let low = hex_val(pair[1])?;
        out.push((high << 4) | low);
    }
    Some(out)
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_format_and_roundtrip() {
        let encoded = hash_password("correct horse battery staple");
        let mut parts = encoded.split('$');
        assert_eq!(parts.next(), Some(PASSWORD_HASH_SCHEME));
        assert_eq!(parts.next(), Some("120000"));
        assert_eq!(parts.next().unwrap().len(), SALT_LEN * 2);
        assert_eq!(parts.next().unwrap().len(), HASH_LEN * 2);
        assert!(parts.next().is_none());

        assert!(verify_password("correct horse battery staple", &encoded));
        assert!(!verify_password("wrong password", &encoded));
    }

    #[test]
    fn hashing_uses_random_salt() {
        let a = hash_password("same-password-1");
        let b = hash_password("same-password-1");
        assert_ne!(a, b, "每次哈希应使用随机盐");
        assert!(verify_password("same-password-1", &a));
        assert!(verify_password("same-password-1", &b));
    }

    #[test]
    fn dummy_hash_is_valid_120k_and_never_matches() {
        // dummy 哈希须为合法编码且迭代数与生产一致，否则 verify 会提前
        // 返回 false 使匀时失效；且任意密码都不得与占位摘要匹配。
        let mut parts = DUMMY_PASSWORD_HASH.split('$');
        assert_eq!(parts.next(), Some(PASSWORD_HASH_SCHEME));
        assert_eq!(parts.next(), Some("120000"));
        assert_eq!(parts.next().unwrap().len(), SALT_LEN * 2);
        assert_eq!(parts.next().unwrap().len(), HASH_LEN * 2);
        assert!(parts.next().is_none());
        assert!(!verify_password("password123", DUMMY_PASSWORD_HASH));
        assert!(!verify_password("", DUMMY_PASSWORD_HASH));
    }

    #[test]
    fn verify_rejects_malformed_encodings() {
        assert!(!verify_password("x", ""));
        assert!(!verify_password("x", "not-a-hash"));
        assert!(!verify_password("x", "bcrypt$1$aa$bb"));
        assert!(!verify_password("x", "pbkdf2-sha256$0$00$00"));
        assert!(!verify_password("x", "pbkdf2-sha256$1$zz$zz"));
        assert!(!verify_password("x", "pbkdf2-sha256$1$00$00"));
        assert!(!verify_password("x", "pbkdf2-sha256$1$00$00$extra"));
    }

    // PBKDF2-HMAC-SHA256 已知测试向量（RFC 风格），验证手写 HMAC/PBKDF2 的正确性。
    #[test]
    fn pbkdf2_matches_known_vectors() {
        fn hex_of(password: &[u8], salt: &[u8], iterations: u32) -> String {
            let mut out = [0u8; 32];
            pbkdf2_hmac_sha256(password, salt, iterations, &mut out);
            to_hex(&out)
        }

        assert_eq!(
            hex_of(b"password", b"salt", 1),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"
        );
        assert_eq!(
            hex_of(b"password", b"salt", 2),
            "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43"
        );
        assert_eq!(
            hex_of(b"password", b"salt", 4096),
            "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a"
        );
    }

    #[test]
    fn hmac_matches_known_vector() {
        // RFC 4231 Test Case 1
        let out = hmac_sha256(&[0x0b; 20], b"Hi There");
        assert_eq!(
            to_hex(&out),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn hex_roundtrip() {
        assert_eq!(to_hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        assert_eq!(from_hex("000fa5ff"), Some(vec![0x00, 0x0f, 0xa5, 0xff]));
        assert_eq!(from_hex("000FA5FF"), Some(vec![0x00, 0x0f, 0xa5, 0xff]));
        assert_eq!(from_hex("abc"), None);
        assert_eq!(from_hex("zz"), None);
    }
}
