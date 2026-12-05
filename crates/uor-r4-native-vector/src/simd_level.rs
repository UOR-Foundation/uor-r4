//! Runtime x86-64 instruction-set level for the butterfly serve path (claude-496, workstream E2).
//!
//! The integer arithmetic is the same at every level: the compiler emits wider vector
//! instructions for the same integer operations, so every level gives bit-identical
//! outputs (D85). No hand-written intrinsics. The level is detected once with
//! `is_x86_feature_detected!` (the pattern of `crates/uor-r4-simd`) and cached; a hot call reads
//! one byte.
//!
//! `UOR_R4_SIMD=baseline|v3|v4` forces a level so one binary can run every level for a parity
//! check. An unknown value, or a level this CPU lacks, panics at first use: there is no silent
//! fallback. When the variable is set, the selected level is printed to stderr once.
//!
//! On every other architecture (aarch64, wasm32) this module only reports `Baseline` and the
//! dispatching functions compile exactly as before.

/// An x86-64 instruction-set level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimdLevel {
    /// The target's own baseline (SSE2 on x86-64; every non-x86 target).
    Baseline,
    /// x86-64-v3: AVX2, BMI1, BMI2, FMA, LZCNT, MOVBE.
    V3,
    /// x86-64-v4: v3 plus AVX-512 F, BW, CD, DQ, VL.
    V4,
}

impl SimdLevel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::V3 => "v3",
            Self::V4 => "v4",
        }
    }

    /// Whether this CPU can run the level.
    pub fn available(self) -> bool {
        match self {
            Self::Baseline => true,
            #[cfg(target_arch = "x86_64")]
            Self::V3 => {
                std::is_x86_feature_detected!("avx2")
                    && std::is_x86_feature_detected!("bmi1")
                    && std::is_x86_feature_detected!("bmi2")
                    && std::is_x86_feature_detected!("fma")
                    && std::is_x86_feature_detected!("lzcnt")
                    && std::is_x86_feature_detected!("movbe")
            }
            #[cfg(target_arch = "x86_64")]
            Self::V4 => {
                Self::V3.available()
                    && std::is_x86_feature_detected!("avx512f")
                    && std::is_x86_feature_detected!("avx512bw")
                    && std::is_x86_feature_detected!("avx512cd")
                    && std::is_x86_feature_detected!("avx512dq")
                    && std::is_x86_feature_detected!("avx512vl")
            }
            #[cfg(not(target_arch = "x86_64"))]
            _ => false,
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "baseline" => Some(Self::Baseline),
            "v3" => Some(Self::V3),
            "v4" => Some(Self::V4),
            _ => None,
        }
    }
}

/// The level the dispatching functions use in this process.
#[inline]
pub fn simd_level() -> SimdLevel {
    *LEVEL.get_or_init(init_level)
}

static LEVEL: std::sync::OnceLock<SimdLevel> = std::sync::OnceLock::new();

#[cold]
fn init_level() -> SimdLevel {
    match std::env::var("UOR_R4_SIMD") {
        Ok(v) => {
            let lvl = SimdLevel::parse(&v).unwrap_or_else(|| {
                panic!("UOR_R4_SIMD={v:?}: expected baseline, v3 or v4")
            });
            assert!(
                lvl.available(),
                "UOR_R4_SIMD={v}: this CPU does not support that level"
            );
            eprintln!("[uor-r4-native-vector] SIMD level {} (forced by UOR_R4_SIMD)", lvl.name());
            lvl
        }
        Err(std::env::VarError::NotPresent) => {
            if SimdLevel::V4.available() {
                SimdLevel::V4
            } else if SimdLevel::V3.available() {
                SimdLevel::V3
            } else {
                SimdLevel::Baseline
            }
        }
        Err(e) => panic!("UOR_R4_SIMD: {e}"),
    }
}

/// Defines safe `#[target_feature]` methods `$v3` / `$v4` that run `$body` compiled for
/// x86-64-v3 / v4. They hold no `unsafe` code, so the calling modules keep
/// `forbid(unsafe_code)`; only [`call2`]..[`call4`] in this module call them.
macro_rules! simd_level_methods {
    ($vis:vis fn $v3:ident, $v4:ident (&self $(, $arg:ident : $ty:ty)*) $(-> $ret:ty)? => $body:ident) => {
        #[cfg(target_arch = "x86_64")]
        #[target_feature(enable = "avx2,bmi1,bmi2,fma,lzcnt,movbe")]
        $vis fn $v3(&self $(, $arg: $ty)*) $(-> $ret)? {
            self.$body($($arg),*)
        }
        #[cfg(target_arch = "x86_64")]
        #[target_feature(
            enable = "avx2,bmi1,bmi2,fma,lzcnt,movbe,avx512f,avx512bw,avx512cd,avx512dq,avx512vl"
        )]
        $vis fn $v4(&self $(, $arg: $ty)*) $(-> $ret)? {
            self.$body($($arg),*)
        }
    };
}

/// `simd_dispatch!(callN; body, v3, v4; args...)`: runs the variant for the cached level.
/// On non-x86 targets it calls `body` directly.
macro_rules! simd_dispatch {
    ($call:ident; $body:expr, $v3:expr, $v4:expr; $($arg:expr),*) => {{
        #[cfg(target_arch = "x86_64")]
        let r = $crate::simd_level::$call($($arg,)* $body, $v3, $v4);
        #[cfg(not(target_arch = "x86_64"))]
        let r = ($body)($($arg),*);
        r
    }};
}

pub(crate) use simd_dispatch;
pub(crate) use simd_level_methods;

macro_rules! define_calls {
    ($($name:ident, $name_at:ident($($a:ident: $t:ident),*);)*) => {$(
        /// Calls `v4`/`v3` when the cached level is V4/V3, else `base`.
        #[cfg(target_arch = "x86_64")]
        #[inline(always)]
        pub(crate) fn $name<$($t,)* R>(
            $($a: $t,)*
            base: fn($($t),*) -> R,
            v3: unsafe fn($($t),*) -> R,
            v4: unsafe fn($($t),*) -> R,
        ) -> R {
            match simd_level() {
                // SAFETY: `simd_level()` returns V4 only when `SimdLevel::V4.available()` held.
                SimdLevel::V4 => unsafe { v4($($a),*) },
                // SAFETY: as above, for V3.
                SimdLevel::V3 => unsafe { v3($($a),*) },
                SimdLevel::Baseline => base($($a),*),
            }
        }

        /// Test hook: runs one named level; panics if this CPU lacks it.
        #[cfg(all(test, target_arch = "x86_64"))]
        #[allow(dead_code)]
        pub(crate) fn $name_at<$($t,)* R>(
            level: SimdLevel,
            $($a: $t,)*
            base: fn($($t),*) -> R,
            v3: unsafe fn($($t),*) -> R,
            v4: unsafe fn($($t),*) -> R,
        ) -> R {
            assert!(level.available(), "SIMD level {} not available", level.name());
            match level {
                // SAFETY: availability asserted above.
                SimdLevel::V4 => unsafe { v4($($a),*) },
                // SAFETY: availability asserted above.
                SimdLevel::V3 => unsafe { v3($($a),*) },
                SimdLevel::Baseline => base($($a),*),
            }
        }
    )*};
}

define_calls! {
    call2, call2_at(a: A, b: B);
    call3, call3_at(a: A, b: B, c: C);
    call4, call4_at(a: A, b: B, c: C, d: D);
}
