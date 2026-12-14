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
        let iterations = parse_canonical_iterations(parts.next()?)?;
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

/// 规范十进制严格解析迭代数。
///
/// 理由：本模块产出的迭代数永远是无符号十进制的规范形式
/// （`hash_password` 用 `{}` 格式化 `u32`，无 `+`、无前导零、无空白），
/// 因此带 `+`、前导零、空白或非数字的串只可能来自外部/手工构造，
/// 不应被 `u32::parse` 的宽松语义（接受 leading `+` 与前导零）放行。
/// `iterations == 1` 是合法 PBKDF2 成本（测试构造低迭代哈希依赖它），
/// 保留接受；`0` 由首字符检查拒绝，调用方的 `== 0` 检查作双保险。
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
    // 只接受小写 a-f：`to_hex` 产出恒为小写，大写只可能来自外部/手工串，
    // 按规范形式严格拒绝（verify 返回 false）。
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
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
        // Round-25: only lowercase hex is accepted (to_hex emits lowercase only).
        assert_eq!(from_hex("000FA5FF"), None);
        assert_eq!(from_hex("abc"), None);
        assert_eq!(from_hex("zz"), None);
    }

    // ---- round-r24: boundary / overflow-adjacent / malformed-input pinning ----

    #[test]
    fn verify_rejects_every_malformed_segment_shape_exactly() {
        let valid = hash_password_with_iterations("correct-password", 1);
        let salt = "00".repeat(SALT_LEN);
        let hash = "00".repeat(HASH_LEN);
        let cases: Vec<String> = vec![
            String::new(),
            "pbkdf2-sha256".into(),                            // scheme only
            format!("pbkdf2-sha256$1000${salt}"),              // missing hash segment
            format!("pbkdf2-sha256$1000${salt}${hash}$"),      // trailing empty segment
            format!("pbkdf2-sha256$1000${salt}${hash}$extra"), // extra segment
            format!("PBKDF2-SHA256$1000${salt}${hash}"),       // scheme is case-sensitive
            format!("pbkdf2-sha256$${salt}${hash}"),           // empty iterations
            format!("pbkdf2-sha256$-1${salt}${hash}"),         // negative iterations unparseable
            format!("pbkdf2-sha256$+1${salt}${hash}"),         // '+' parses as 1 in Rust...
            format!("pbkdf2-sha256$4294967296${salt}${hash}"), // u32::MAX + 1 overflows parse
            format!("pbkdf2-sha256$99999999999999999999${salt}${hash}"),
            format!("pbkdf2-sha256$ 1${salt}${hash}"), // leading-space iterations
            format!("pbkdf2-sha256$1 ${salt}${hash}"), // trailing-space iterations
            format!("pbkdf2-sha256$1${}${hash}", "0".repeat(31)), // odd-length salt hex
            format!("pbkdf2-sha256$1${}${hash}", "0".repeat(30)), // 15-byte salt
            format!("pbkdf2-sha256$1${}${hash}", "0".repeat(34)), // 17-byte salt
            format!("pbkdf2-sha256$1${salt}${}", "0".repeat(62)), // 31-byte hash
            format!("pbkdf2-sha256$1${salt}${}", "0".repeat(66)), // 33-byte hash
            format!("pbkdf2-sha256$1${salt}${hash} "), // trailing space in hash
            format!("pbkdf2-sha256$1${salt}${}", "g".repeat(64)), // non-hex hash
        ];
        // Note the '+1' case above: round-25 canonical parsing rejects a leading
        // '+' outright (previously Rust's u32 FromStr accepted it as 1).
        // Every case here must be false; none may panic.
        for encoded in &cases {
            assert!(
                !verify_password("correct-password", encoded),
                "must reject: {encoded:?}"
            );
        }
        // The '+1' encoding with the *correct* digest is also rejected (round-25).
        let mut plus = valid.clone();
        plus = plus.replacen("$1$", "$+1$", 1);
        assert!(
            !verify_password("correct-password", &plus),
            "canonical iterations reject '+1': {plus}"
        );
        // Uppercase hex is rejected (round-25: lowercase-only decoding).
        let upper = valid
            .to_ascii_uppercase()
            .replacen("PBKDF2-SHA256", PASSWORD_HASH_SCHEME, 1);
        assert!(
            !verify_password("correct-password", &upper),
            "uppercase hex rejected: {upper}"
        );
        // Empty password is a valid PBKDF2 input and round-trips.
        let empty_pw = hash_password_with_iterations("", 1);
        assert!(verify_password("", &empty_pw));
        assert!(!verify_password("x", &empty_pw));
    }

    #[test]
    fn hash_with_zero_and_one_iterations_exact() {
        // iterations=1 is the minimum accepted by verify (0 rejected in parse).
        let one = hash_password_with_iterations("pw-one", 1);
        let mut parts = one.split('$');
        assert_eq!(parts.next(), Some(PASSWORD_HASH_SCHEME));
        assert_eq!(parts.next(), Some("1"));
        assert_eq!(parts.next().map(str::len), Some(SALT_LEN * 2));
        assert!(verify_password("pw-one", &one));
        assert!(!verify_password("pw-onf", &one));
        // Release-mode semantics of hash_password_with_iterations(0): debug_assert is
        // compiled out, and pbkdf2 with iterations=0 performs exactly one HMAC round
        // (the `for _ in 1..0` loop body never runs) - same as iterations=1 given the
        // same salt. Pin that via a hand-built encoding instead of relying on salts.
        let mut digest = [0u8; HASH_LEN];
        pbkdf2_hmac_sha256(b"pw", b"salt", 0, &mut digest);
        assert_eq!(
            to_hex(&digest),
            "6f4ad8c78ec365c060e648eb694ee40dea58484b0371fbd61715ac4410b7380a"
        );
    }

    #[test]
    fn pbkdf2_empty_password_salt_and_multiblock_exact() {
        fn hex_of(password: &[u8], salt: &[u8], iterations: u32, out_len: usize) -> String {
            let mut out = vec![0u8; out_len];
            pbkdf2_hmac_sha256(password, salt, iterations, &mut out);
            to_hex(&out)
        }
        // Empty password, empty salt.
        assert_eq!(
            hex_of(b"", b"", 1, 32),
            "f7ce0b653d2d72a4108cf5abe912ffdd777616dbbb27a70e8204f3ae2d0f6fad"
        );
        // Empty salt only.
        assert_eq!(
            hex_of(b"password", b"", 1, 32),
            "c1232f10f62715fda06ae7c0a2037ca19b33cf103b727ba56d870c11f290a2ab"
        );
        // Multi-block outputs: block 2 must not repeat block 1 (block index in U1).
        assert_eq!(
            hex_of(b"password", b"salt", 1, 48),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b4dbf3a2f3dad3377264bb7b8e8330d4e"
        );
        assert_eq!(
            hex_of(b"password", b"salt", 1, 64),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b4dbf3a2f3dad3377264bb7b8e8330d4efc7451418617dabef683735361cdc18c"
        );
        assert_eq!(
            hex_of(b"password", b"salt", 1, 100),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b4dbf3a2f3dad3377264bb7b8e8330d4efc7451418617dabef683735361cdc18c22cd7fe60fa40e91c65849e1f60c0d8b62a7b2dbd0d3dfd75fb8498a5c2131ab02b66de5"
        );
        // Truncation to 33 / 1 / 0 bytes is a strict prefix of the 32-byte vector.
        assert_eq!(
            hex_of(b"password", b"salt", 1, 33),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b4d"
        );
        assert_eq!(hex_of(b"password", b"salt", 1, 1), "12");
        assert_eq!(hex_of(b"password", b"salt", 1, 0), "");
    }

    #[test]
    fn hmac_key_length_boundaries_63_64_65_and_empty() {
        // RFC 2104: keys longer than the 64-byte block are hashed first;
        // a 64-byte key is used as-is, 63/65-byte keys differ accordingly.
        assert_eq!(
            to_hex(&hmac_sha256(
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
        assert_eq!(
            to_hex(&hmac_sha256(
                &[0xaa; 64],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "84332a7580ed3cf75de83c644c8d2c1c262ad90e0190e5c5ae4b82b2102e8e75"
        );
        assert_eq!(
            to_hex(&hmac_sha256(&[b'a'; 65], b"msg")),
            "d7673dbaf2a54bca3e33667e6d8365c76ed5cb57bca284eadce56f0af6474742"
        );
        assert_eq!(
            to_hex(&hmac_sha256(&[b'a'; 64], b"msg")),
            "a999f1623f29424e2bb06144b76eda5671d4a67e448b7d35f13a316feeb67690"
        );
        assert_eq!(
            to_hex(&hmac_sha256(&[b'a'; 63], b"msg")),
            "96af966dc86f708c3275ee9cb05e6f8914b810345e38d3689bab0daa8606e03a"
        );
        assert_eq!(
            to_hex(&hmac_sha256(b"", b"msg")),
            "5f576a8d68fe4fb7eb823227246353c0870c3b0e878997341db1226b4bd88d61"
        );
        assert_eq!(
            to_hex(&hmac_sha256(b"k", b"")),
            "8bb990c40a7d61cb97597a942125025be50ac8beb74436e3735b98893a7f6620"
        );
        assert_eq!(
            to_hex(&hmac_sha256(b"", b"")),
            "b613679a0814d9ec772f95d778c35fc5ff1697c493715653c6c712144292c5ad"
        );
    }

    #[test]
    fn hex_and_constant_time_eq_boundaries_exact() {
        assert_eq!(to_hex(&[]), "");
        assert_eq!(from_hex(""), Some(vec![]));
        assert_eq!(from_hex("0"), None);
        assert_eq!(from_hex("0g"), None);
        assert_eq!(from_hex("g0"), None);
        assert_eq!(from_hex("  "), None);
        // Mixed-case hex is rejected (round-25: lowercase-only decoding).
        assert_eq!(from_hex("aBcDeF"), None);
        assert_eq!(to_hex(&[0xab, 0xcd, 0xef]), "abcdef");
        assert!(constant_time_eq(&[], &[]));
        assert!(constant_time_eq(&[0u8; 32], &[0u8; 32]));
        assert!(!constant_time_eq(&[0u8; 32], &[1u8; 32]));
        assert!(!constant_time_eq(&[0u8; 31], &[0u8; 32]));
        assert!(!constant_time_eq(&[0u8; 32], &[0u8; 31]));
        // Difference confined to the final byte must still be caught.
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        b[31] = 0x80;
        assert!(!constant_time_eq(&a, &b));
        a[31] = 0x80;
        assert!(constant_time_eq(&a, &b));
    }

    #[test]
    fn long_password_over_hmac_block_roundtrips() {
        // Passwords longer than 64 bytes exercise the hashed-key HMAC branch
        // inside PBKDF2 (hmac_sha256 hashes keys > block size).
        let long = "p".repeat(200);
        let encoded = hash_password_with_iterations(&long, 500);
        assert!(verify_password(&long, &encoded));
        assert!(!verify_password(&"p".repeat(199), &encoded));
        assert!(!verify_password(&format!("{long}q"), &encoded));
        // 64-byte and 65-byte passwords land on opposite sides of the branch.
        for len in [63usize, 64, 65] {
            let pw = "k".repeat(len);
            let enc = hash_password_with_iterations(&pw, 10);
            assert!(verify_password(&pw, &enc), "len={len}");
            assert!(!verify_password(&format!("{pw}x"), &enc), "len={len}");
        }
    }

    // ---- round-25: strict canonical iterations + lowercase-only hex ----

    #[test]
    fn verify_strict_canonical_iterations_and_lowercase_hex_exact() {
        // iterations=1 is a legitimate PBKDF2 cost and must be accepted.
        let valid1 = hash_password_with_iterations("pw-round25", 1);
        assert!(verify_password("pw-round25", &valid1));
        assert!(!verify_password("pw-round25!", &valid1));
        // Hand-built variants of the *correct* encoding: '+' / leading zero /
        // surrounding space / overflow must all be rejected (verify=false),
        // even though the digest itself would match under lenient parsing.
        for variant in [
            valid1.replacen("$1$", "$+1$", 1),
            valid1.replacen("$1$", "$01$", 1),
            valid1.replacen("$1$", "$ 1$", 1),
            valid1.replacen("$1$", "$1 $", 1),
            valid1.replacen("$1$", "$00$", 1),
            valid1.replacen("$1$", "$4294967296$", 1), // 2^32 overflows u32
        ] {
            assert!(
                !verify_password("pw-round25", &variant),
                "must reject non-canonical iterations: {variant:?}"
            );
        }
        // A real production-format hash (120_000): '+' and leading-zero
        // spellings of the same number are rejected; lowercase round-trips;
        // wrong password still false.
        let prod = hash_password("pw-round25");
        assert!(verify_password("pw-round25", &prod));
        assert!(!verify_password("wrong", &prod));
        assert!(!verify_password(
            "pw-round25",
            &prod.replacen("$120000$", "$+120000$", 1)
        ));
        assert!(!verify_password(
            "pw-round25",
            &prod.replacen("$120000$", "$0120000$", 1)
        ));
        assert!(!verify_password(
            "pw-round25",
            &prod.replacen("$120000$", "$ 120000$", 1)
        ));
        // Uppercase-hex variant of a real hash must verify false; the
        // lowercase original still verifies true.
        let upper = prod
            .to_ascii_uppercase()
            .replacen("PBKDF2-SHA256", PASSWORD_HASH_SCHEME, 1);
        assert!(!verify_password("pw-round25", &upper));
        assert!(verify_password("pw-round25", &prod));
        // Direct helper pins (no panic!/expect): canonical forms only.
        assert_eq!(parse_canonical_iterations("1"), Some(1));
        assert_eq!(parse_canonical_iterations("120000"), Some(120_000));
        assert_eq!(parse_canonical_iterations("4294967295"), Some(u32::MAX));
        assert_eq!(parse_canonical_iterations(""), None);
        assert_eq!(parse_canonical_iterations("0"), None);
        assert_eq!(parse_canonical_iterations("00"), None);
        assert_eq!(parse_canonical_iterations("01"), None);
        assert_eq!(parse_canonical_iterations("+1"), None);
        assert_eq!(parse_canonical_iterations(" 1"), None);
        assert_eq!(parse_canonical_iterations("1 "), None);
        assert_eq!(parse_canonical_iterations("4294967296"), None);
        assert_eq!(parse_canonical_iterations("-1"), None);
        assert_eq!(parse_canonical_iterations("1a"), None);
    }
}
