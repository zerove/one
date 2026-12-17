//! 认证相关的密码哈希工具。
//!
//! 密码格式：`pbkdf2-sha256$<iterations>$<salt_hex>$<hash_hex>`。
//! - `iterations` = 600_000（OWASP PBKDF2-HMAC-SHA256 建议量级；旧 120_000 哈希仍可校验并在登录后 rehash）
//! - `salt` 为 `uuid::Uuid::new_v4()` 的 16 字节，手写小写 hex 编码
//! - `hash` 为 32 字节 PBKDF2-HMAC-SHA256 输出，手写小写 hex 编码
//!
//! 不引入 `hmac` / `hex` / `chrono` 等额外依赖：HMAC-SHA256 基于 `sha2::Sha256`
//! 手写，hex 编解码手写，比较使用常量时间。

use sha2::{Digest, Sha256};

/// PBKDF2 迭代次数（当前生产参数）。
pub const PBKDF2_ITERATIONS: u32 = 600_000;
/// 校验时接受的最小迭代次数：低于此值的编码视为弱哈希/非法（测试也须用 ≥ 此值）。
pub const MIN_PBKDF2_ITERATIONS: u32 = 1_000;
/// 校验时接受的最大迭代次数：防止外部构造超大迭代数引发 CPU DoS。
pub const MAX_PBKDF2_ITERATIONS: u32 = 2_000_000;
/// 密码哈希算法标识。
pub const PASSWORD_HASH_SCHEME: &str = "pbkdf2-sha256";
/// 盐长度（字节），来自 `Uuid::new_v4()`。
const SALT_LEN: usize = 16;

/// 登录防枚举的常量 dummy 哈希：用户不存在时对其密码跑一次完整
/// PBKDF2 校验（600_000 迭代，与真实账号同成本），匀化响应时序，
/// 避免攻击者以耗时区分用户名是否存在。盐与摘要均为固定占位值，
/// 不对应任何真实密码；合法格式 `pbkdf2-sha256$600000$<32 hex>$<64 hex>`。
pub const DUMMY_PASSWORD_HASH: &str = "pbkdf2-sha256$600000$00000000000000000000000000000000$0000000000000000000000000000000000000000000000000000000000000000";
/// SHA-256 输出长度（字节）。
const HASH_LEN: usize = 32;
/// HMAC 块大小（SHA-256 为 64 字节）。
const HMAC_BLOCK_LEN: usize = 64;

/// 对密码做 PBKDF2-HMAC-SHA256 哈希，返回 `pbkdf2-sha256$iter$salt_hex$hash_hex`。
pub fn hash_password(password: &str) -> String {
    hash_password_with_iterations(password, PBKDF2_ITERATIONS)
}

/// 按指定迭代次数哈希。生产代码只用 [`hash_password`]（600_000）；
/// 本函数供测试造低成本哈希（须在 `MIN..=MAX_PBKDF2_ITERATIONS` 内才能校验），
/// 绝不得在生产路径用低迭代参数。
pub fn hash_password_with_iterations(password: &str, iterations: u32) -> String {
    assert!(
        (MIN_PBKDF2_ITERATIONS..=MAX_PBKDF2_ITERATIONS).contains(&iterations),
        "PBKDF2 iterations must be within accepted range"
    );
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

/// 登录成功后是否需要按当前生产参数 rehash（旧 120_000 等低迭代哈希升级）。
/// 无法解析的编码返回 `false`（`verify_password` 本就会拒绝，不会走到 rehash）。
pub fn password_hash_needs_rehash(encoded: &str) -> bool {
    ParsedHash::parse(encoded).is_some_and(|parsed| parsed.iterations < PBKDF2_ITERATIONS)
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
        let iterations = parse_canonical_iterations(parts.next()?)?;
        if !(MIN_PBKDF2_ITERATIONS..=MAX_PBKDF2_ITERATIONS).contains(&iterations) {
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

/// 规范十进制严格解析迭代数。
///
/// 理由：本模块产出的迭代数永远是无符号十进制的规范形式
/// （`hash_password` 用 `{}` 格式化 `u32`，无 `+`、无前导零、无空白），
/// 因此带 `+`、前导零、空白或非数字的串只可能来自外部/手工构造，
/// 不应被 `u32::parse` 的宽松语义（接受 leading `+` 与前导零）放行。
/// 只负责规范十进制解析；安全区间（`MIN..=MAX_PBKDF2_ITERATIONS`）由
/// [`ParsedHash::parse`] 在调用后检查，避免超大迭代数造成 CPU DoS。
fn parse_canonical_iterations(text: &str) -> Option<u32> {
    let bytes = text.as_bytes();
    if bytes.is_empty() || bytes[0] == b'0' {
        return None;
    }
    if !bytes.iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok()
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
///
/// HMAC 的 ipad/opad 基态只构造一次并每轮 clone，避免高迭代次数下重复
/// 压低密钥块；语义与逐次调用 `hmac_sha256` 完全一致。
fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32, output: &mut [u8]) {
    let block_len = HASH_LEN;
    let blocks = output.len().div_ceil(block_len);
    let prf = HmacSha256::new(password);
    for block_index in 1..=blocks {
        // U1 = PRF(password, salt || INT_32_BE(block_index))
        let mut salted = Vec::with_capacity(salt.len() + 4);
        salted.extend_from_slice(salt);
        salted.extend_from_slice(&(block_index as u32).to_be_bytes());

        let mut u = prf.mac(&salted);
        let mut block = u;
        for _ in 1..iterations {
            u = prf.mac(&u);
            for byte in 0..block_len {
                block[byte] ^= u[byte];
            }
        }

        let start = (block_index - 1) * block_len;
        let end = (start + block_len).min(output.len());
        output[start..end].copy_from_slice(&block[..end - start]);
    }
}

/// 预计算 ipad/opad 基态的 HMAC-SHA256（RFC 2104）。
struct HmacSha256 {
    inner_base: Sha256,
    outer_base: Sha256,
}

impl HmacSha256 {
    fn new(key: &[u8]) -> Self {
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

        let mut inner_base = Sha256::new();
        inner_base.update(inner_pad);
        let mut outer_base = Sha256::new();
        outer_base.update(outer_pad);
        Self {
            inner_base,
            outer_base,
        }
    }

    fn mac(&self, message: &[u8]) -> [u8; HASH_LEN] {
        let mut inner = self.inner_base.clone();
        inner.update(message);
        let inner = inner.finalize();

        let mut outer = self.outer_base.clone();
        outer.update(inner);
        let out = outer.finalize();

        let mut result = [0u8; HASH_LEN];
        result.copy_from_slice(&out);
        result
    }
}

/// HMAC-SHA256（RFC 2104）。仅供单测对照 RFC 4231 向量；生产路径直接复用
/// 预计算基态的 [`HmacSha256`]。
#[cfg(test)]
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; HASH_LEN] {
    HmacSha256::new(key).mac(message)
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
    // 只接受小写 a-f：`to_hex` 产出恒为小写，大写只可能来自外部/手工串，
    // 按规范形式严格拒绝（verify 返回 false）。
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
