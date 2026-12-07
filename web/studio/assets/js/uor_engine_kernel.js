// Picks and starts the integer engine build this browser can run.
//
// `web/studio/build_serve_wasm.sh` builds `crates/uor-r4-integer` twice from one source: with
// integer SIMD128 (`pkg/uor_r4_integer.js`) and scalar (`pkg/uor_r4_integer_scalar.js`). A browser
// without SIMD128 refuses the whole first module, so the choice is made before either is fetched.
// The two are bit-identical (`web/studio/verify_wasm_simd_parity.mjs`).

// The 64-byte integer module of `detectWasmCapabilities()` in `uor-r4-runtime.mjs`:
// two `v128.const 0` and one `i32x4.dot_i16x8_s`.
const SIMD128_PROBE = new Uint8Array([
    0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
    0x03, 0x02, 0x01, 0x00,
    0x0a, 0x2c, 0x01, 0x2a, 0x00,
    0xfd, 0x0c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0xfd, 0x0c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0xfd, 0xba, 0x01,
    0x1a, 0x0b,
]);

export function selectIntegerKernel(wasmApi = globalThis.WebAssembly) {
    try {
        return wasmApi.validate(SIMD128_PROBE) === true ? 'simd128' : 'scalar';
    } catch {
        return 'scalar';
    }
}

/** Imports and starts the matching build. `__UOR_WASM_BYTES__` (Node checks) must be that build's. */
export async function loadIntegerEngine() {
    const mod = selectIntegerKernel() === 'simd128'
        ? await import('../../pkg/uor_r4_integer.js')
        : await import('../../pkg/uor_r4_integer_scalar.js');
    if (globalThis.__UOR_WASM_BYTES__) {
        await mod.default({ module_or_path: globalThis.__UOR_WASM_BYTES__ });
    } else {
        await mod.default();
    }
    return mod;
}
