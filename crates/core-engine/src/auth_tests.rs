use super::*;

#[test]
fn hash_format_and_roundtrip() {
    let encoded = hash_password("correct horse battery staple");
    let mut parts = encoded.split('$');
    assert_eq!(parts.next(), Some(PASSWORD_HASH_SCHEME));
    let expected_iterations = PBKDF2_ITERATIONS.to_string();
    assert_eq!(parts.next(), Some(expected_iterations.as_str()));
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
fn dummy_hash_is_valid_production_iterations_and_never_matches() {
    // dummy 哈希须为合法编码且迭代数与生产一致，否则 verify 会提前
    // 返回 false 使匀时失效；且任意密码都不得与占位摘要匹配。
    let mut parts = DUMMY_PASSWORD_HASH.split('$');
    assert_eq!(parts.next(), Some(PASSWORD_HASH_SCHEME));
    let expected_iterations = PBKDF2_ITERATIONS.to_string();
    assert_eq!(parts.next(), Some(expected_iterations.as_str()));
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
    assert!(!verify_password("x", "pbkdf2-sha256$1000$zz$zz"));
    assert!(!verify_password("x", "pbkdf2-sha256$1000$00$00"));
    assert!(!verify_password("x", "pbkdf2-sha256$1000$00$00$extra"));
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
    let valid = hash_password_with_iterations("correct-password", MIN_PBKDF2_ITERATIONS);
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
        format!("pbkdf2-sha256$+1000${salt}${hash}"),      // '+' parses as integer in Rust...
        format!("pbkdf2-sha256$4294967296${salt}${hash}"), // u32::MAX + 1 overflows parse
        format!("pbkdf2-sha256$99999999999999999999${salt}${hash}"),
        format!("pbkdf2-sha256$ 1000${salt}${hash}"), // leading-space iterations
        format!("pbkdf2-sha256$1000 ${salt}${hash}"), // trailing-space iterations
        format!("pbkdf2-sha256$1000${}${hash}", "0".repeat(31)), // odd-length salt hex
        format!("pbkdf2-sha256$1000${}${hash}", "0".repeat(30)), // 15-byte salt
        format!("pbkdf2-sha256$1000${}${hash}", "0".repeat(34)), // 17-byte salt
        format!("pbkdf2-sha256$1000${salt}${}", "0".repeat(62)), // 31-byte hash
        format!("pbkdf2-sha256$1000${salt}${}", "0".repeat(66)), // 33-byte hash
        format!("pbkdf2-sha256$1000${salt}${hash} "), // trailing space in hash
        format!("pbkdf2-sha256$1000${salt}${}", "g".repeat(64)), // non-hex hash
    ];
    // Note the '+1000' case above: round-25 canonical parsing rejects a leading
    // '+' outright (previously Rust's u32 FromStr accepted it).
    // Every case here must be false; none may panic.
    for encoded in &cases {
        assert!(
            !verify_password("correct-password", encoded),
            "must reject: {encoded:?}"
        );
    }
    // The '+1000' encoding with the *correct* digest is also rejected (round-25).
    let mut plus = valid.clone();
    plus = plus.replacen(
        &format!("${MIN_PBKDF2_ITERATIONS}$"),
        &format!("$+{MIN_PBKDF2_ITERATIONS}$"),
        1,
    );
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
    let empty_pw = hash_password_with_iterations("", MIN_PBKDF2_ITERATIONS);
    assert!(verify_password("", &empty_pw));
    assert!(!verify_password("x", &empty_pw));
}

#[test]
fn hash_iteration_bounds_reject_weak_and_expensive_encodings() {
    let min = hash_password_with_iterations("pw-min", MIN_PBKDF2_ITERATIONS);
    assert!(verify_password("pw-min", &min));
    assert!(!verify_password(
        "pw-min",
        &min.replacen(
            &format!("${MIN_PBKDF2_ITERATIONS}$"),
            &format!("${}$", MIN_PBKDF2_ITERATIONS - 1),
            1,
        )
    ));
    // 0 与低于下限的编码在校验前即被拒绝，不进入 PBKDF2 计算。
    let salt = "00".repeat(SALT_LEN);
    let hash = "00".repeat(HASH_LEN);
    for bad_iterations in [0u32, MIN_PBKDF2_ITERATIONS - 1] {
        let encoded = format!("pbkdf2-sha256${bad_iterations}${salt}${hash}");
        assert!(
            !verify_password("pw", &encoded),
            "iterations={bad_iterations}"
        );
    }
    // 超大迭代数（高于 MAX 或溢出 u32）在解析阶段拒绝，避免 CPU DoS。
    for bad_iterations in [MAX_PBKDF2_ITERATIONS + 1, u32::MAX] {
        let encoded = format!("pbkdf2-sha256${bad_iterations}${salt}${hash}");
        assert!(
            !verify_password("pw", &encoded),
            "iterations={bad_iterations}"
        );
    }
    const {
        assert!(MAX_PBKDF2_ITERATIONS >= PBKDF2_ITERATIONS);
        assert!(MIN_PBKDF2_ITERATIONS <= PBKDF2_ITERATIONS);
    }
    // 0 迭代的原始 PBKDF2 向量（内部函数语义，不经过 schema 校验）。
    let mut digest = [0u8; HASH_LEN];
    pbkdf2_hmac_sha256(b"pw", b"salt", 0, &mut digest);
    assert_eq!(
        to_hex(&digest),
        "6f4ad8c78ec365c060e648eb694ee40dea58484b0371fbd61715ac4410b7380a"
    );
    assert!(std::panic::catch_unwind(|| hash_password_with_iterations("pw", 0)).is_err());
    assert!(std::panic::catch_unwind(|| {
        hash_password_with_iterations("pw", MAX_PBKDF2_ITERATIONS + 1)
    })
    .is_err());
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
    let encoded = hash_password_with_iterations(&long, MIN_PBKDF2_ITERATIONS);
    assert!(verify_password(&long, &encoded));
    assert!(!verify_password(&"p".repeat(199), &encoded));
    assert!(!verify_password(&format!("{long}q"), &encoded));
    // 64-byte and 65-byte passwords land on opposite sides of the branch.
    for len in [63usize, 64, 65] {
        let pw = "k".repeat(len);
        let enc = hash_password_with_iterations(&pw, MIN_PBKDF2_ITERATIONS);
        assert!(verify_password(&pw, &enc), "len={len}");
        assert!(!verify_password(&format!("{pw}x"), &enc), "len={len}");
    }
}

// ---- round-25: strict canonical iterations + lowercase-only hex ----

#[test]
fn verify_strict_canonical_iterations_and_lowercase_hex_exact() {
    // MIN_PBKDF2_ITERATIONS is the lowest accepted PBKDF2 cost and must be accepted.
    let valid_min = hash_password_with_iterations("pw-round25", MIN_PBKDF2_ITERATIONS);
    assert!(verify_password("pw-round25", &valid_min));
    assert!(!verify_password("pw-round25!", &valid_min));
    // Hand-built variants of the *correct* encoding: '+' / leading zero /
    // surrounding space / overflow must all be rejected (verify=false),
    // even though the digest itself would match under lenient parsing.
    for variant in [
        valid_min.replacen(
            &format!("${MIN_PBKDF2_ITERATIONS}$"),
            &format!("$+{MIN_PBKDF2_ITERATIONS}$"),
            1,
        ),
        valid_min.replacen(
            &format!("${MIN_PBKDF2_ITERATIONS}$"),
            &format!("$0{MIN_PBKDF2_ITERATIONS}$"),
            1,
        ),
        valid_min.replacen(
            &format!("${MIN_PBKDF2_ITERATIONS}$"),
            &format!("$ {MIN_PBKDF2_ITERATIONS}$"),
            1,
        ),
        valid_min.replacen(
            &format!("${MIN_PBKDF2_ITERATIONS}$"),
            &format!("${MIN_PBKDF2_ITERATIONS} $"),
            1,
        ),
        valid_min.replacen(&format!("${MIN_PBKDF2_ITERATIONS}$"), "$00$", 1),
        valid_min.replacen(&format!("${MIN_PBKDF2_ITERATIONS}$"), "$4294967296$", 1), // 2^32 overflows u32
    ] {
        assert!(
            !verify_password("pw-round25", &variant),
            "must reject non-canonical iterations: {variant:?}"
        );
    }
    // A real production-format hash: '+' and leading-zero spellings of the
    // same number are rejected; lowercase round-trips; wrong password still false.
    let prod = hash_password("pw-round25");
    let prod_iter = format!("${PBKDF2_ITERATIONS}$");
    assert!(verify_password("pw-round25", &prod));
    assert!(!verify_password("wrong", &prod));
    assert!(!verify_password(
        "pw-round25",
        &prod.replacen(&prod_iter, &format!("$+{PBKDF2_ITERATIONS}$"), 1)
    ));
    assert!(!verify_password(
        "pw-round25",
        &prod.replacen(&prod_iter, &format!("$0{PBKDF2_ITERATIONS}$"), 1)
    ));
    assert!(!verify_password(
        "pw-round25",
        &prod.replacen(&prod_iter, &format!("$ {PBKDF2_ITERATIONS}$"), 1)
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

#[test]
fn password_hash_needs_rehash_only_for_valid_lower_iterations() {
    let legacy = hash_password_with_iterations("pw", MIN_PBKDF2_ITERATIONS);
    assert!(password_hash_needs_rehash(&legacy));
    let parsed = ParsedHash::parse(&legacy).expect("legacy hash must parse");
    assert_eq!(parsed.iterations, MIN_PBKDF2_ITERATIONS);
    let current = hash_password("pw");
    assert!(!password_hash_needs_rehash(&current));
    assert!(!password_hash_needs_rehash("not-a-hash"));
    assert!(password_hash_needs_rehash(&format!(
        "pbkdf2-sha256${}${}${}",
        PBKDF2_ITERATIONS - 1,
        "00".repeat(SALT_LEN),
        "00".repeat(HASH_LEN)
    )));
    assert!(!password_hash_needs_rehash(&format!(
        "pbkdf2-sha256${}${}${}",
        PBKDF2_ITERATIONS + 1,
        "00".repeat(SALT_LEN),
        "00".repeat(HASH_LEN)
    )));
    // 低于最小校验下限的编码不会被 verify 接受，也不会触发 rehash。
    assert!(!password_hash_needs_rehash(&format!(
        "pbkdf2-sha256${}${}${}",
        MIN_PBKDF2_ITERATIONS - 1,
        "00".repeat(SALT_LEN),
        "00".repeat(HASH_LEN)
    )));
}
