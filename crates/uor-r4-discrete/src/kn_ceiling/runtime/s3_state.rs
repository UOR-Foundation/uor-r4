/// Shared pure-integer D85 S3 geometric state-row runtime (`UORS3T01`):
/// Conway-Sloane E8 240-root snapping, Starling k-neighbour miss reads,
/// E8 output Pick alignment, and equal-byte fair controls.
pub const E8_BLOCK_LEN: usize = 8;
pub const E8_ROOTS: usize = 240;
const E8_INTEGER_ROOTS: usize = 112;
pub const E8_ADJACENT_COUNT: usize = 56;
pub const PRODUCT_KEYS: usize = E8_ROOTS * E8_ROOTS;
pub const STARLING_NEIGHBOURS: usize = 7;
pub const S3_VOCABULARY: usize = 4096;
pub const S3_Q48_ONE: u64 = 1u64 << 48;
pub const S3_Q16_ONE: u32 = 1u32 << 16;
pub const MAGIC_S3: &[u8; 8] = b"UORS3T01";
const S3_VERSION: u32 = 1;
const S3_HEADER_BYTES: usize = 72;
const S3_PRIMARY_CTX_BYTES: usize = 18;
const S3_BACKOFF_CTX_BYTES: usize = 16;
const S3_ROW_BYTES: usize = 7;

/// Exact Conway-Sloane nearest E8 root (`0..240`) to an integer 8-block,
/// matching `uor_r4_integer::fbs_address::e8_cell` bit-for-bit.
pub fn e8_snap_240(block: &[i32; E8_BLOCK_LEN]) -> u8 {
    let mut magnitude = [0i64; E8_BLOCK_LEN];
    let mut negative = [false; E8_BLOCK_LEN];
    for ((m, n), v) in magnitude.iter_mut().zip(negative.iter_mut()).zip(block) {
        *m = i64::from(*v).abs();
        *n = *v < 0;
    }
    let (mut first, mut second, mut eighth) = (0usize, 0usize, 0usize);
    for i in 0..E8_BLOCK_LEN {
        let place = (0..E8_BLOCK_LEN)
            .filter(|&j| magnitude[j] > magnitude[i] || (j < i && magnitude[j] == magnitude[i]))
            .count();
        match place {
            0 => first = i,
            1 => second = i,
            7 => eighth = i,
            _ => {}
        }
    }
    let total: i64 = magnitude.iter().sum();
    let odd = negative.iter().filter(|n| **n).count() % 2 == 1;
    let two_entries = 2 * (magnitude[first] + magnitude[second]);
    let halves = total - if odd { 2 * magnitude[eighth] } else { 0 };
    if two_entries >= halves {
        let (lo, hi) = if first < second {
            (first, second)
        } else {
            (second, first)
        };
        let pair = lo * (15 - lo) / 2 + hi - lo - 1;
        return (4 * pair + 2 * usize::from(negative[lo]) + usize::from(negative[hi])) as u8;
    }
    let mut cell = E8_INTEGER_ROOTS;
    for (i, n) in negative.iter().enumerate().take(E8_BLOCK_LEN - 1) {
        if *n {
            cell += 1 << i;
        }
    }
    if odd && eighth + 1 < E8_BLOCK_LEN {
        if negative[eighth] {
            cell -= 1 << eighth;
        } else {
            cell += 1 << eighth;
        }
    }
    cell as u8
}

/// Exact 2x-scaled integer E8 root coordinates (`norm^2 = 8`) for `cell < 240`.
pub fn e8_root_coords_2x(cell: u8) -> Result<[i8; E8_BLOCK_LEN]> {
    let c = usize::from(cell);
    if c >= E8_ROOTS {
        return Err(invalid(format!("E8 root {cell} out of range 0..240")));
    }
    let mut r = [0i8; E8_BLOCK_LEN];
    if c < E8_INTEGER_ROOTS {
        let (pair, signs) = (c / 4, c % 4);
        let mut k = 0usize;
        for lo in 0..E8_BLOCK_LEN {
            for hi in (lo + 1)..E8_BLOCK_LEN {
                if k == pair {
                    r[lo] = if signs & 2 != 0 { -2 } else { 2 };
                    r[hi] = if signs & 1 != 0 { -2 } else { 2 };
                    return Ok(r);
                }
                k += 1;
            }
        }
    }
    let code = c - E8_INTEGER_ROOTS;
    let mut minus = 0usize;
    for (i, entry) in r.iter_mut().enumerate().take(E8_BLOCK_LEN - 1) {
        if (code >> i) & 1 == 1 {
            *entry = -1;
            minus += 1;
        } else {
            *entry = 1;
        }
    }
    r[7] = if minus % 2 == 1 { -1 } else { 1 };
    Ok(r)
}

/// Exact 2x integer inner product between E8 roots `a` and `b` in `{-8, -4, 0, 4, 8}`.
pub fn e8_root_dot_2x(a: u8, b: u8) -> Result<i32> {
    let ca = e8_root_coords_2x(a)?;
    let cb = e8_root_coords_2x(b)?;
    Ok(ca
        .iter()
        .zip(cb.iter())
        .map(|(&x, &y)| i32::from(x) * i32::from(y))
        .sum())
}

/// Exact 56 nearest root neighbours (`dot_2x == 4`) in ascending root index order.
pub fn e8_root_neighbours_56(cell: u8) -> Result<[u8; E8_ADJACENT_COUNT]> {
    let _ = e8_root_coords_2x(cell)?;
    let mut out = [0u8; E8_ADJACENT_COUNT];
    let mut count = 0usize;
    for candidate in 0..E8_ROOTS {
        let cand_u8 = candidate as u8;
        if e8_root_dot_2x(cell, cand_u8)? == 4 {
            if count >= E8_ADJACENT_COUNT {
                return Err(invalid("E8 root has more than 56 neighbours"));
            }
            out[count] = cand_u8;
            count += 1;
        }
    }
    if count != E8_ADJACENT_COUNT {
        return Err(invalid(format!(
            "E8 root {cell} had {count} neighbours, expected {E8_ADJACENT_COUNT}"
        )));
    }
    Ok(out)
}

/// Starling k-neighbour hard ranking over the 56 nearest roots of `root`,
/// ordered by descending integer block inner product and ascending root index tie-break.
pub fn starling_k_neighbours(block: &[i32; E8_BLOCK_LEN], root: u8, k: usize) -> Result<Vec<u8>> {
    let neighbours = e8_root_neighbours_56(root)?;
    let mut scored = [(0i64, 0u8); E8_ADJACENT_COUNT];
    for (idx, &n) in neighbours.iter().enumerate() {
        let coords = e8_root_coords_2x(n)?;
        let score: i64 = block
            .iter()
            .zip(coords.iter())
            .map(|(&b, &c)| i64::from(b) * i64::from(c))
            .sum();
        scored[idx] = (score, n);
    }
    scored.sort_unstable_by(|&(sa, ra), &(sb, rb)| sb.cmp(&sa).then_with(|| ra.cmp(&rb)));
    Ok(scored
        .iter()
        .take(k.min(E8_ADJACENT_COUNT))
        .map(|&(_, r)| r)
        .collect())
}

/// Output Pick expert: pure-integer E8 alignment weight in Q16 (`4096..=65536`).
pub fn output_pick_score_q16(predicted_root: u8, candidate_root: u8) -> Result<u32> {
    let dot = e8_root_dot_2x(predicted_root, candidate_root)?;
    match dot {
        8 => Ok(65_536),
        4 => Ok(32_768),
        0 => Ok(16_384),
        -4 => Ok(8_192),
        -8 => Ok(4_096),
        _ => Err(invalid(format!("invalid E8 dot product {dot}"))),
    }
}

fn splitmix64_step(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn root_permutation(seed: u64) -> [u8; E8_ROOTS] {
    let mut perm = [0u8; E8_ROOTS];
    for (i, slot) in perm.iter_mut().enumerate() {
        *slot = i as u8;
    }
    let mut rng = seed;
    for i in (1..E8_ROOTS).rev() {
        let j = (splitmix64_step(&mut rng) % (i as u64 + 1)) as usize;
        perm.swap(i, j);
    }
    perm
}

/// Treatment vs registered equal-byte control arms from DECISION §4 P2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S3AddressArm {
    E8Product,
    TokenContext { k: u8 },
    RandomTransport { seed: u64 },
    SplitMixPrefix { seed: u64 },
}

impl S3AddressArm {
    pub fn encode_parts(self) -> Result<(u8, u8, u64)> {
        match self {
            Self::E8Product => Ok((0, 0, 0)),
            Self::TokenContext { k } => {
                if !(1..=12).contains(&k) {
                    return Err(invalid("TokenContext arm requires k in 1..=12"));
                }
                Ok((1, k, 0))
            }
            Self::RandomTransport { seed } => Ok((2, 0, seed)),
            Self::SplitMixPrefix { seed } => Ok((3, 0, seed)),
        }
    }

    pub fn from_parts(code: u8, param: u8, seed: u64) -> Result<Self> {
        match code {
            0 if param == 0 && seed == 0 => Ok(Self::E8Product),
            1 if (1..=12).contains(&param) && seed == 0 => Ok(Self::TokenContext { k: param }),
            2 if param == 0 => Ok(Self::RandomTransport { seed }),
            3 if param == 0 => Ok(Self::SplitMixPrefix { seed }),
            _ => Err(invalid(format!(
                "invalid S3AddressArm header ({code}, {param}, {seed})"
            ))),
        }
    }

    pub fn product_key(
        self,
        block_a: &[i32; E8_BLOCK_LEN],
        block_b: &[i32; E8_BLOCK_LEN],
        prefix: &[u16],
    ) -> Result<(u16, u8, u8)> {
        match self {
            Self::E8Product => {
                let ra = e8_snap_240(block_a);
                let rb = e8_snap_240(block_b);
                Ok((u16::from(ra) * (E8_ROOTS as u16) + u16::from(rb), ra, rb))
            }
            Self::RandomTransport { seed } => {
                let perm = root_permutation(seed);
                let ra = perm[usize::from(e8_snap_240(block_a))];
                let rb = perm[usize::from(e8_snap_240(block_b))];
                Ok((u16::from(ra) * (E8_ROOTS as u16) + u16::from(rb), ra, rb))
            }
            Self::TokenContext { k } => {
                let start = prefix.len().saturating_sub(usize::from(k));
                let mut h = 0x517C_C1B7_2722_0A95u64 ^ u64::from(k);
                for &tok in &prefix[start..] {
                    h ^= u64::from(tok).wrapping_add(1);
                    h = splitmix64_step(&mut h);
                }
                let pk = (h % (PRODUCT_KEYS as u64)) as u16;
                Ok((
                    pk,
                    (pk / E8_ROOTS as u16) as u8,
                    (pk % E8_ROOTS as u16) as u8,
                ))
            }
            Self::SplitMixPrefix { seed } => {
                let start = prefix.len().saturating_sub(16);
                let mut h = seed ^ (prefix.len() as u64);
                for &tok in &prefix[start..] {
                    h ^= u64::from(tok).wrapping_add(1);
                    h = splitmix64_step(&mut h);
                }
                let pk = (h % (PRODUCT_KEYS as u64)) as u16;
                Ok((
                    pk,
                    (pk / E8_ROOTS as u16) as u8,
                    (pk % E8_ROOTS as u16) as u8,
                ))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S3HitKind {
    ExactPrimary,
    ExactBackoff,
    StarlingMiss,
    UniformFallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct S3LookupResult {
    pub hit_kind: S3HitKind,
    pub product_key: u16,
    pub raw_count: u64,
    pub total_count: u64,
    pub mass_q48: u64,
    pub predicted_root: u8,
    pub output_pick_q16: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct S3RowEntry {
    pub next_token: u16,
    pub count: u32,
    pub err_i8: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct S3PrimaryContext {
    pub key: u32,
    pub total: u64,
    pub row_start: u32,
    pub row_len: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct S3BackoffContext {
    pub product_key: u16,
    pub total: u64,
    pub row_start: u32,
    pub row_len: u16,
}

pub fn s3_primary_key(product_key: u16, last_token: u16) -> u32 {
    (u32::from(product_key) << 16) | u32::from(last_token)
}

pub fn encoded_s3_bytes(
    primary_ctxs: usize,
    primary_rows: usize,
    backoff_ctxs: usize,
    backoff_rows: usize,
) -> usize {
    S3_HEADER_BYTES
        + S3_VOCABULARY
        + primary_ctxs * S3_PRIMARY_CTX_BYTES
        + primary_rows * S3_ROW_BYTES
        + backoff_ctxs * S3_BACKOFF_CTX_BYTES
        + backoff_rows * S3_ROW_BYTES
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3StateTable {
    arm: S3AddressArm,
    train_sha: [u8; 32],
    token_e8_roots: [u8; S3_VOCABULARY],
    primary_ctxs: Vec<S3PrimaryContext>,
    primary_rows: Vec<S3RowEntry>,
    backoff_ctxs: Vec<S3BackoffContext>,
    backoff_rows: Vec<S3RowEntry>,
}

fn read_u16_le(bytes: &[u8], off: &mut usize) -> Result<u16> {
    let slice = bytes
        .get(*off..*off + 2)
        .ok_or_else(|| invalid("truncated UORS3T01 u16"))?;
    *off += 2;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], off: &mut usize) -> Result<u32> {
    let slice = bytes
        .get(*off..*off + 4)
        .ok_or_else(|| invalid("truncated UORS3T01 u32"))?;
    *off += 4;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64_le(bytes: &[u8], off: &mut usize) -> Result<u64> {
    let slice = bytes
        .get(*off..*off + 8)
        .ok_or_else(|| invalid("truncated UORS3T01 u64"))?;
    *off += 8;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

impl S3StateTable {
    pub fn arm(&self) -> S3AddressArm {
        self.arm
    }

    pub fn primary_context_count(&self) -> usize {
        self.primary_ctxs.len()
    }

    pub fn primary_row_count(&self) -> usize {
        self.primary_rows.len()
    }

    pub fn backoff_context_count(&self) -> usize {
        self.backoff_ctxs.len()
    }

    pub fn backoff_row_count(&self) -> usize {
        self.backoff_rows.len()
    }

    pub fn token_e8_root(&self, token: u16) -> Result<u8> {
        self.token_e8_roots
            .get(usize::from(token))
            .copied()
            .ok_or_else(|| invalid(format!("S3 token {token} outside vocabulary 0..4096")))
    }

    /// Encode sorted primary and backoff context/row tables into lossless `UORS3T01` wire format.
    pub fn encode_bytes(
        arm: S3AddressArm,
        train_sha: [u8; 32],
        token_e8_roots: [u8; S3_VOCABULARY],
        primary: &[(u32, &[(u16, u32, i8)])],
        backoff: &[(u16, &[(u16, u32, i8)])],
    ) -> Result<Vec<u8>> {
        let (arm_code, arm_param, seed) = arm.encode_parts()?;
        for &r in &token_e8_roots {
            if usize::from(r) >= E8_ROOTS {
                return Err(invalid(format!("token E8 root {r} >= {E8_ROOTS}")));
            }
        }
        let primary_row_count: usize = primary.iter().map(|(_, rows)| rows.len()).sum();
        let backoff_row_count: usize = backoff.iter().map(|(_, rows)| rows.len()).sum();
        let total_bytes = encoded_s3_bytes(
            primary.len(),
            primary_row_count,
            backoff.len(),
            backoff_row_count,
        );
        let mut out = Vec::with_capacity(total_bytes);
        out.extend_from_slice(MAGIC_S3);
        out.extend_from_slice(&S3_VERSION.to_le_bytes());
        out.push(arm_code);
        out.push(arm_param);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&seed.to_le_bytes());
        out.extend_from_slice(&train_sha);
        out.extend_from_slice(&(primary.len() as u32).to_le_bytes());
        out.extend_from_slice(&(primary_row_count as u32).to_le_bytes());
        out.extend_from_slice(&(backoff.len() as u32).to_le_bytes());
        out.extend_from_slice(&(backoff_row_count as u32).to_le_bytes());
        out.extend_from_slice(&token_e8_roots);

        let mut p_off = 0u32;
        let mut prev_pk: Option<u32> = None;
        for &(key, rows) in primary {
            let pk = (key >> 16) as usize;
            if pk >= PRODUCT_KEYS {
                return Err(invalid("primary S3 product_key >= 57600"));
            }
            if prev_pk.is_some_and(|prev| key <= prev) {
                return Err(invalid("primary S3 contexts not strictly ascending"));
            }
            if rows.is_empty() || rows.len() > usize::from(u16::MAX) {
                return Err(invalid("primary S3 context has invalid row count"));
            }
            prev_pk = Some(key);
            let total: u64 = rows.iter().map(|&(_, c, _)| u64::from(c)).sum();
            if total == 0 {
                return Err(invalid("primary S3 context has zero total"));
            }
            out.extend_from_slice(&key.to_le_bytes());
            out.extend_from_slice(&total.to_le_bytes());
            out.extend_from_slice(&p_off.to_le_bytes());
            out.extend_from_slice(&(rows.len() as u16).to_le_bytes());
            p_off += rows.len() as u32;
        }
        for &(_, rows) in primary {
            let mut prev_tok: Option<u16> = None;
            for &(next_token, count, err_i8) in rows {
                if usize::from(next_token) >= S3_VOCABULARY || count == 0 {
                    return Err(invalid("invalid primary S3 follower token or zero count"));
                }
                if prev_tok.is_some_and(|prev| next_token <= prev) {
                    return Err(invalid("primary S3 follower tokens not strictly ascending"));
                }
                prev_tok = Some(next_token);
                out.extend_from_slice(&next_token.to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
                out.push(err_i8 as u8);
            }
        }

        let mut b_off = 0u32;
        let mut prev_bk: Option<u16> = None;
        for &(pk, rows) in backoff {
            if usize::from(pk) >= PRODUCT_KEYS {
                return Err(invalid("backoff S3 product_key >= 57600"));
            }
            if prev_bk.is_some_and(|prev| pk <= prev) {
                return Err(invalid("backoff S3 contexts not strictly ascending"));
            }
            if rows.is_empty() || rows.len() > usize::from(u16::MAX) {
                return Err(invalid("backoff S3 context has invalid row count"));
            }
            prev_bk = Some(pk);
            let total: u64 = rows.iter().map(|&(_, c, _)| u64::from(c)).sum();
            if total == 0 {
                return Err(invalid("backoff S3 context has zero total"));
            }
            out.extend_from_slice(&pk.to_le_bytes());
            out.extend_from_slice(&total.to_le_bytes());
            out.extend_from_slice(&b_off.to_le_bytes());
            out.extend_from_slice(&(rows.len() as u16).to_le_bytes());
            b_off += rows.len() as u32;
        }
        for &(_, rows) in backoff {
            let mut prev_tok: Option<u16> = None;
            for &(next_token, count, err_i8) in rows {
                if usize::from(next_token) >= S3_VOCABULARY || count == 0 {
                    return Err(invalid("invalid backoff S3 follower token or zero count"));
                }
                if prev_tok.is_some_and(|prev| next_token <= prev) {
                    return Err(invalid("backoff S3 follower tokens not strictly ascending"));
                }
                prev_tok = Some(next_token);
                out.extend_from_slice(&next_token.to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
                out.push(err_i8 as u8);
            }
        }
        if out.len() != total_bytes {
            return Err(invalid("internal UORS3T01 byte length mismatch"));
        }
        Ok(out)
    }

    /// Decode and fail-closed validate `UORS3T01` bytes against pinned train/payload digests.
    pub fn from_bytes(
        bytes: &[u8],
        expected_train_sha: [u8; 32],
        expected_bytes_sha: [u8; 32],
    ) -> Result<Self> {
        let actual_sha: [u8; 32] = Sha256::digest(bytes).into();
        if actual_sha != expected_bytes_sha {
            return Err(invalid("UORS3T01 payload SHA-256 mismatch"));
        }
        if bytes.len() < S3_HEADER_BYTES + S3_VOCABULARY || &bytes[..8] != MAGIC_S3 {
            return Err(invalid("invalid UORS3T01 header or magic"));
        }
        let mut off = 8usize;
        let version = read_u32_le(bytes, &mut off)?;
        if version != S3_VERSION {
            return Err(invalid(format!("unsupported UORS3T01 version {version}")));
        }
        let arm_code = bytes[off];
        let arm_param = bytes[off + 1];
        off += 2;
        let reserved = read_u16_le(bytes, &mut off)?;
        if reserved != 0 {
            return Err(invalid("nonzero reserved field in UORS3T01 header"));
        }
        let seed = read_u64_le(bytes, &mut off)?;
        let arm = S3AddressArm::from_parts(arm_code, arm_param, seed)?;
        let train_sha: [u8; 32] = bytes[off..off + 32]
            .try_into()
            .map_err(|_| invalid("truncated train sha in UORS3T01"))?;
        off += 32;
        if train_sha != expected_train_sha {
            return Err(invalid("UORS3T01 train SHA-256 mismatch"));
        }
        let p_ctx_len = read_u32_le(bytes, &mut off)? as usize;
        let p_row_len = read_u32_le(bytes, &mut off)? as usize;
        let b_ctx_len = read_u32_le(bytes, &mut off)? as usize;
        let b_row_len = read_u32_le(bytes, &mut off)? as usize;

        let expected_len = encoded_s3_bytes(p_ctx_len, p_row_len, b_ctx_len, b_row_len);
        if bytes.len() != expected_len {
            return Err(invalid(format!(
                "UORS3T01 byte length {} != expected {expected_len}",
                bytes.len()
            )));
        }

        let mut token_e8_roots = [0u8; S3_VOCABULARY];
        token_e8_roots.copy_from_slice(&bytes[off..off + S3_VOCABULARY]);
        off += S3_VOCABULARY;
        for &r in &token_e8_roots {
            if usize::from(r) >= E8_ROOTS {
                return Err(invalid(format!("UORS3T01 token root {r} >= {E8_ROOTS}")));
            }
        }

        let mut primary_ctxs = Vec::with_capacity(p_ctx_len);
        let mut cursor_p = 0u32;
        let mut prev_p_key: Option<u32> = None;
        for _ in 0..p_ctx_len {
            let key = read_u32_le(bytes, &mut off)?;
            let total = read_u64_le(bytes, &mut off)?;
            let row_start = read_u32_le(bytes, &mut off)?;
            let row_len = read_u16_le(bytes, &mut off)?;
            if (key >> 16) as usize >= PRODUCT_KEYS
                || row_len == 0
                || total == 0
                || row_start != cursor_p
                || prev_p_key.is_some_and(|p| key <= p)
            {
                return Err(invalid("corrupt primary S3 context table"));
            }
            prev_p_key = Some(key);
            cursor_p = cursor_p
                .checked_add(u32::from(row_len))
                .ok_or_else(|| invalid("primary S3 row span overflow"))?;
            primary_ctxs.push(S3PrimaryContext {
                key,
                total,
                row_start,
                row_len,
            });
        }
        if cursor_p as usize != p_row_len {
            return Err(invalid("primary S3 row count mismatch"));
        }

        let mut primary_rows = Vec::with_capacity(p_row_len);
        for ctx in &primary_ctxs {
            let mut sum = 0u64;
            let mut prev_tok: Option<u16> = None;
            for _ in 0..ctx.row_len {
                let next_token = read_u16_le(bytes, &mut off)?;
                let count = read_u32_le(bytes, &mut off)?;
                let err_i8 = bytes[off] as i8;
                off += 1;
                if usize::from(next_token) >= S3_VOCABULARY
                    || count == 0
                    || prev_tok.is_some_and(|p| next_token <= p)
                {
                    return Err(invalid("corrupt primary S3 row entry"));
                }
                prev_tok = Some(next_token);
                sum += u64::from(count);
                primary_rows.push(S3RowEntry {
                    next_token,
                    count,
                    err_i8,
                });
            }
            if sum != ctx.total {
                return Err(invalid("primary S3 context total != sum of row counts"));
            }
        }

        let mut backoff_ctxs = Vec::with_capacity(b_ctx_len);
        let mut cursor_b = 0u32;
        let mut prev_b_key: Option<u16> = None;
        for _ in 0..b_ctx_len {
            let product_key = read_u16_le(bytes, &mut off)?;
            let total = read_u64_le(bytes, &mut off)?;
            let row_start = read_u32_le(bytes, &mut off)?;
            let row_len = read_u16_le(bytes, &mut off)?;
            if usize::from(product_key) >= PRODUCT_KEYS
                || row_len == 0
                || total == 0
                || row_start != cursor_b
                || prev_b_key.is_some_and(|p| product_key <= p)
            {
                return Err(invalid("corrupt backoff S3 context table"));
            }
            prev_b_key = Some(product_key);
            cursor_b = cursor_b
                .checked_add(u32::from(row_len))
                .ok_or_else(|| invalid("backoff S3 row span overflow"))?;
            backoff_ctxs.push(S3BackoffContext {
                product_key,
                total,
                row_start,
                row_len,
            });
        }
        if cursor_b as usize != b_row_len {
            return Err(invalid("backoff S3 row count mismatch"));
        }

        let mut backoff_rows = Vec::with_capacity(b_row_len);
        for ctx in &backoff_ctxs {
            let mut sum = 0u64;
            let mut prev_tok: Option<u16> = None;
            for _ in 0..ctx.row_len {
                let next_token = read_u16_le(bytes, &mut off)?;
                let count = read_u32_le(bytes, &mut off)?;
                let err_i8 = bytes[off] as i8;
                off += 1;
                if usize::from(next_token) >= S3_VOCABULARY
                    || count == 0
                    || prev_tok.is_some_and(|p| next_token <= p)
                {
                    return Err(invalid("corrupt backoff S3 row entry"));
                }
                prev_tok = Some(next_token);
                sum += u64::from(count);
                backoff_rows.push(S3RowEntry {
                    next_token,
                    count,
                    err_i8,
                });
            }
            if sum != ctx.total {
                return Err(invalid("backoff S3 context total != sum of row counts"));
            }
        }
        if off != bytes.len() {
            return Err(invalid("trailing bytes in UORS3T01"));
        }

        Ok(Self {
            arm,
            train_sha,
            token_e8_roots,
            primary_ctxs,
            primary_rows,
            backoff_ctxs,
            backoff_rows,
        })
    }

    fn primary_slice(&self, key: u32) -> Option<(u64, &[S3RowEntry])> {
        let idx = self
            .primary_ctxs
            .binary_search_by_key(&key, |c| c.key)
            .ok()?;
        let ctx = self.primary_ctxs[idx];
        let start = ctx.row_start as usize;
        let end = start + usize::from(ctx.row_len);
        Some((ctx.total, &self.primary_rows[start..end]))
    }

    fn backoff_slice(&self, product_key: u16) -> Option<(u64, &[S3RowEntry])> {
        let idx = self
            .backoff_ctxs
            .binary_search_by_key(&product_key, |c| c.product_key)
            .ok()?;
        let ctx = self.backoff_ctxs[idx];
        let start = ctx.row_start as usize;
        let end = start + usize::from(ctx.row_len);
        Some((ctx.total, &self.backoff_rows[start..end]))
    }

    fn predicted_root_from_rows(&self, rows: &[S3RowEntry]) -> Result<u8> {
        let mut acc = [0i32; E8_BLOCK_LEN];
        for row in rows {
            let coords = e8_root_coords_2x(self.token_e8_roots[usize::from(row.next_token)])?;
            let w = (row.count.min(65_535)) as i32;
            for (dst, &c) in acc.iter_mut().zip(coords.iter()) {
                *dst = dst.saturating_add(w.saturating_mul(i32::from(c)));
            }
        }
        Ok(e8_snap_240(&acc))
    }

    /// Look up target in S3 state rows (primary -> exact backoff -> Starling 7-neighbour miss -> uniform fallback).
    pub fn lookup_q48(
        &self,
        block_a: &[i32; E8_BLOCK_LEN],
        block_b: &[i32; E8_BLOCK_LEN],
        prefix: &[u16],
        target: u16,
    ) -> Result<S3LookupResult> {
        let cand_root = self.token_e8_root(target)?;
        let (product_key, ra, rb) = self.arm.product_key(block_a, block_b, prefix)?;
        let last_token = *prefix.last().unwrap_or(&0);
        let prim_key = s3_primary_key(product_key, last_token);

        if let Some((total, rows)) = self.primary_slice(prim_key) {
            let raw_count = rows
                .binary_search_by_key(&target, |r| r.next_token)
                .ok()
                .map_or(0, |i| u64::from(rows[i].count));
            let mass_q48 = (((u128::from(raw_count) * u128::from(S3_Q48_ONE)) / u128::from(total))
                .max(1)
                .min(u128::from(S3_Q48_ONE))) as u64;
            let predicted_root = self.predicted_root_from_rows(rows)?;
            let output_pick_q16 = output_pick_score_q16(predicted_root, cand_root)?;
            return Ok(S3LookupResult {
                hit_kind: S3HitKind::ExactPrimary,
                product_key,
                raw_count,
                total_count: total,
                mass_q48,
                predicted_root,
                output_pick_q16,
            });
        }

        if let Some((total, rows)) = self.backoff_slice(product_key) {
            let raw_count = rows
                .binary_search_by_key(&target, |r| r.next_token)
                .ok()
                .map_or(0, |i| u64::from(rows[i].count));
            let mass_q48 = (((u128::from(raw_count) * u128::from(S3_Q48_ONE)) / u128::from(total))
                .max(1)
                .min(u128::from(S3_Q48_ONE))) as u64;
            let predicted_root = self.predicted_root_from_rows(rows)?;
            let output_pick_q16 = output_pick_score_q16(predicted_root, cand_root)?;
            return Ok(S3LookupResult {
                hit_kind: S3HitKind::ExactBackoff,
                product_key,
                raw_count,
                total_count: total,
                mass_q48,
                predicted_root,
                output_pick_q16,
            });
        }

        if matches!(self.arm, S3AddressArm::E8Product) {
            let na = starling_k_neighbours(block_a, ra, STARLING_NEIGHBOURS)?;
            let nb = starling_k_neighbours(block_b, rb, STARLING_NEIGHBOURS)?;
            let base_b = e8_root_coords_2x(rb)?;
            let base_a = e8_root_coords_2x(ra)?;
            let score_block = |blk: &[i32; E8_BLOCK_LEN], r: u8| -> Result<i64> {
                let c = e8_root_coords_2x(r)?;
                Ok(blk
                    .iter()
                    .zip(c.iter())
                    .map(|(&x, &y)| i64::from(x) * i64::from(y))
                    .sum())
            };
            let sa_base: i64 = block_a
                .iter()
                .zip(base_a.iter())
                .map(|(&x, &y)| i64::from(x) * i64::from(y))
                .sum();
            let sb_base: i64 = block_b
                .iter()
                .zip(base_b.iter())
                .map(|(&x, &y)| i64::from(x) * i64::from(y))
                .sum();

            let mut probes: Vec<(i64, u16)> = Vec::with_capacity(na.len() + nb.len());
            for &ra_alt in &na {
                let pk = u16::from(ra_alt) * (E8_ROOTS as u16) + u16::from(rb);
                probes.push((score_block(block_a, ra_alt)? + sb_base, pk));
            }
            for &rb_alt in &nb {
                let pk = u16::from(ra) * (E8_ROOTS as u16) + u16::from(rb_alt);
                probes.push((sa_base + score_block(block_b, rb_alt)?, pk));
            }
            probes
                .sort_unstable_by(|&(sa, pka), &(sb, pkb)| sb.cmp(&sa).then_with(|| pka.cmp(&pkb)));

            let mut sum_count = 0u64;
            let mut sum_total = 0u64;
            let mut root_acc = [0i32; E8_BLOCK_LEN];
            for &(_, alt_pk) in probes.iter().take(STARLING_NEIGHBOURS) {
                if let Some((tot, rows)) = self.backoff_slice(alt_pk) {
                    sum_total += tot;
                    if let Ok(idx) = rows.binary_search_by_key(&target, |r| r.next_token) {
                        sum_count += u64::from(rows[idx].count);
                    }
                    for row in rows {
                        let coords =
                            e8_root_coords_2x(self.token_e8_roots[usize::from(row.next_token)])?;
                        let w = (row.count.min(4_095)) as i32;
                        for (dst, &c) in root_acc.iter_mut().zip(coords.iter()) {
                            *dst = dst.saturating_add(w.saturating_mul(i32::from(c)));
                        }
                    }
                }
            }
            if sum_total > 0 {
                let mass_q48 = (((u128::from(sum_count) * u128::from(S3_Q48_ONE))
                    / u128::from(sum_total))
                .max(1)
                .min(u128::from(S3_Q48_ONE))) as u64;
                let predicted_root = e8_snap_240(&root_acc);
                let output_pick_q16 = output_pick_score_q16(predicted_root, cand_root)?;
                return Ok(S3LookupResult {
                    hit_kind: S3HitKind::StarlingMiss,
                    product_key,
                    raw_count: sum_count,
                    total_count: sum_total,
                    mass_q48,
                    predicted_root,
                    output_pick_q16,
                });
            }
        }

        let uniform_mass = S3_Q48_ONE / (S3_VOCABULARY as u64);
        let output_pick_q16 = output_pick_score_q16(ra, cand_root)?;
        Ok(S3LookupResult {
            hit_kind: S3HitKind::UniformFallback,
            product_key,
            raw_count: 0,
            total_count: 0,
            mass_q48: uniform_mass,
            predicted_root: ra,
            output_pick_q16,
        })
    }
}

/// Deterministic equal-byte S3 builder: accumulates primary and backoff counts,
/// then prunes lowest-count entries until encoded `UORS3T01` fits inside `max_bytes`.
pub fn build_equal_byte_s3_table(
    arm: S3AddressArm,
    train_sha: [u8; 32],
    token_e8_roots: [u8; S3_VOCABULARY],
    observations: &[(&[i32; E8_BLOCK_LEN], &[i32; E8_BLOCK_LEN], &[u16], u16)],
    max_bytes: usize,
) -> Result<Vec<u8>> {
    use std::collections::BTreeMap;

    let mut prim: BTreeMap<(u32, u16), u32> = BTreeMap::new();
    let mut back: BTreeMap<(u16, u16), u32> = BTreeMap::new();
    for &(blk_a, blk_b, prefix, next_tok) in observations {
        if usize::from(next_tok) >= S3_VOCABULARY {
            return Err(invalid("S3 observation token outside 0..4096"));
        }
        let (pk, _, _) = arm.product_key(blk_a, blk_b, prefix)?;
        let last_tok = *prefix.last().unwrap_or(&0);
        let pkey = s3_primary_key(pk, last_tok);
        let p_slot = prim.entry((pkey, next_tok)).or_insert(0);
        *p_slot = p_slot.saturating_add(1);
        let b_slot = back.entry((pk, next_tok)).or_insert(0);
        *b_slot = b_slot.saturating_add(1);
    }

    let mut p_ctx_counts: BTreeMap<u32, usize> = BTreeMap::new();
    for &(pkey, _) in prim.keys() {
        *p_ctx_counts.entry(pkey).or_insert(0) += 1;
    }
    let mut b_ctx_counts: BTreeMap<u16, usize> = BTreeMap::new();
    for &(bk, _) in back.keys() {
        *b_ctx_counts.entry(bk).or_insert(0) += 1;
    }

    // Order candidates ascending by (count, kind_order, key_u64, next_token) to prune deterministically.
    // kind_order = 0 (primary) before 1 (backoff) preserves coarse backoff support longer.
    let mut candidates: Vec<(u32, u8, u64, u16)> = Vec::with_capacity(prim.len() + back.len());
    for (&(pkey, tok), &cnt) in &prim {
        candidates.push((cnt, 0, u64::from(pkey), tok));
    }
    for (&(bk, tok), &cnt) in &back {
        candidates.push((cnt, 1, u64::from(bk), tok));
    }
    candidates.sort_unstable();

    let mut p_ctxs = p_ctx_counts.len();
    let mut p_rows = prim.len();
    let mut b_ctxs = b_ctx_counts.len();
    let mut b_rows = back.len();
    let mut current_bytes = encoded_s3_bytes(p_ctxs, p_rows, b_ctxs, b_rows);

    for &(_, kind, key_u64, tok) in &candidates {
        if current_bytes <= max_bytes {
            break;
        }
        if kind == 0 {
            let pkey = key_u64 as u32;
            if prim.remove(&(pkey, tok)).is_some() {
                p_rows -= 1;
                if let Some(c) = p_ctx_counts.get_mut(&pkey) {
                    *c -= 1;
                    if *c == 0 {
                        p_ctx_counts.remove(&pkey);
                        p_ctxs -= 1;
                    }
                }
            }
        } else {
            let bk = key_u64 as u16;
            if back.remove(&(bk, tok)).is_some() {
                b_rows -= 1;
                if let Some(c) = b_ctx_counts.get_mut(&bk) {
                    *c -= 1;
                    if *c == 0 {
                        b_ctx_counts.remove(&bk);
                        b_ctxs -= 1;
                    }
                }
            }
        }
        current_bytes = encoded_s3_bytes(p_ctxs, p_rows, b_ctxs, b_rows);
    }

    if current_bytes > max_bytes {
        return Err(invalid(format!(
            "max_bytes {max_bytes} below minimum UORS3T01 header+table size {current_bytes}"
        )));
    }

    let mut prim_grouped: Vec<(u32, Vec<(u16, u32, i8)>)> = Vec::new();
    for ((pkey, tok), cnt) in prim {
        match prim_grouped.last_mut() {
            Some((last_k, rows)) if *last_k == pkey => rows.push((tok, cnt, 0)),
            _ => prim_grouped.push((pkey, vec![(tok, cnt, 0)])),
        }
    }
    let mut back_grouped: Vec<(u16, Vec<(u16, u32, i8)>)> = Vec::new();
    for ((bk, tok), cnt) in back {
        match back_grouped.last_mut() {
            Some((last_k, rows)) if *last_k == bk => rows.push((tok, cnt, 0)),
            _ => back_grouped.push((bk, vec![(tok, cnt, 0)])),
        }
    }
    let prim_refs: Vec<(u32, &[(u16, u32, i8)])> = prim_grouped
        .iter()
        .map(|(k, r)| (*k, r.as_slice()))
        .collect();
    let back_refs: Vec<(u16, &[(u16, u32, i8)])> = back_grouped
        .iter()
        .map(|(k, r)| (*k, r.as_slice()))
        .collect();
    S3StateTable::encode_bytes(arm, train_sha, token_e8_roots, &prim_refs, &back_refs)
}
