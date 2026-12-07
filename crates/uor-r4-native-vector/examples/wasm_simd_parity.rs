//! The exports `web/studio/verify_wasm_simd_parity.mjs` calls, in a wasm32 build with SIMD128 and
//! in one without. See `uor_r4_native_vector::butterfly_v4_simd_parity`.

use uor_r4_native_vector::butterfly_v4_simd_parity as parity;

/// 1 when this build uses the SIMD128 kernels.
#[no_mangle]
pub extern "C" fn has_simd128() -> u32 {
    u32::from(cfg!(all(target_arch = "wasm32", target_feature = "simd128")))
}

#[no_mangle]
pub extern "C" fn kernel_count() -> u32 {
    parity::KERNELS
}

/// 0 when every kernel agrees with scalar code, else the number of the first that does not.
/// `planted` in `1..=kernel_count()` spoils that kernel's result, which must be reported.
#[no_mangle]
pub extern "C" fn kernel_mismatch(seed: u32, rounds: u32, planted: u32) -> u32 {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return parity::kernel_mismatch(u64::from(seed), rounds, planted);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        let _ = (seed, rounds, planted);
        0
    }
}

/// A digest of the served state over `steps` tokens, or 0 when the served step and the reference
/// step disagree.
#[no_mangle]
pub extern "C" fn model_digest(dim: u32, steps: u32, seed: u32) -> u64 {
    parity::model_digest(dim as usize, steps as usize, u64::from(seed)).unwrap_or(0)
}
