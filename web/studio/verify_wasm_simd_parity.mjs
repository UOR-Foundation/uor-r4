#!/usr/bin/env node
// Checks that the SIMD128 engine build computes exactly what the scalar build computes (D85).
//
// Builds `crates/uor-r4-native-vector/examples/wasm_simd_parity.rs` for wasm32 with and without
// SIMD128 and, in Node:
//   1. runs every SIMD kernel against scalar code on random and extreme inputs;
//   2. spoils each kernel's result in turn and requires check 1 to name it;
//   3. runs the served Butterfly V4 step against the reference step in both builds (token, hidden
//      states, carry, shift history and read memories, every step) and compares the two builds.
//
//   node web/studio/verify_wasm_simd_parity.mjs        CARGO_TARGET_DIR is honoured

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const rustupCargo = `${process.env.HOME}/.cargo/bin/cargo`;
const cargo = existsSync(rustupCargo) ? rustupCargo : 'cargo';
const targetBase = resolve(repoRoot, process.env.CARGO_TARGET_DIR || 'target', 'wasm-simd-parity');

function check(ok, message) {
    if (!ok) {
        console.error('FAIL:', message);
        process.exit(1);
    }
}

async function build(kind) {
    const targetDir = resolve(targetBase, kind);
    execFileSync(
        cargo,
        ['build', '--release', '--locked', '-p', 'uor-r4-native-vector', '--features', 'wasm-simd-parity',
            '--example', 'wasm_simd_parity', '--target', 'wasm32-unknown-unknown'],
        {
            cwd: repoRoot,
            stdio: ['ignore', 'ignore', 'inherit'],
            env: {
                ...process.env,
                CARGO_TARGET_DIR: targetDir,
                RUSTFLAGS: `-C target-feature=${kind === 'simd128' ? '+' : '-'}simd128 -C link-arg=-zstack-size=8388608`,
            },
        },
    );
    const wasm = readFileSync(resolve(targetDir, 'wasm32-unknown-unknown/release/examples/wasm_simd_parity.wasm'));
    return (await WebAssembly.instantiate(wasm)).instance.exports;
}

const simd = await build('simd128');
const scalar = await build('scalar');
check(simd.has_simd128() === 1 && scalar.has_simd128() === 0, 'the two builds are not a SIMD128 and a scalar one');

const SEEDS = [1, 2, 3, 20261207];
const ROUNDS = 16000;
for (const seed of SEEDS) {
    const bad = simd.kernel_mismatch(seed, ROUNDS, 0);
    check(bad === 0, `SIMD kernel ${bad} differs from scalar code (seed ${seed})`);
}
const kernels = simd.kernel_count();
for (let kernel = 1; kernel <= kernels; kernel += 1) {
    const named = simd.kernel_mismatch(1, 64, kernel);
    check(named === kernel, `a defect planted in kernel ${kernel} was reported as ${named}`);
}

const digests = {};
for (const [dim, steps] of [[16, 400], [64, 400], [256, 600], [1024, 64]]) {
    for (const seed of [7, 20261207]) {
        const [a, b] = [simd.model_digest(dim, steps, seed), scalar.model_digest(dim, steps, seed)];
        check(a !== 0n, `SIMD128 build: the served step differs from the reference (dim ${dim}, seed ${seed})`);
        check(b !== 0n, `scalar build: the served step differs from the reference (dim ${dim}, seed ${seed})`);
        check(a === b, `the SIMD128 and scalar builds differ (dim ${dim}, seed ${seed})`);
        digests[`${dim}x${steps}/${seed}`] = BigInt.asUintN(64, a).toString(16);
    }
}
console.log(JSON.stringify({ verdict: 'SIMD128 AND SCALAR ARE BIT-IDENTICAL', kernels, rounds: ROUNDS * SEEDS.length, plantedDefectsCaught: kernels, digests }));
