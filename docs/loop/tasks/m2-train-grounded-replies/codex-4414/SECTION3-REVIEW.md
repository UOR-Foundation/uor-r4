# Independent CHARTER section 3 readiness review — codex-4414

Reviewer: `codex-independent-4411`
Registered head: `8c1a65448baa186ca25d6a88ec857e8c56f6b1c0`
Scope: static source, artifact, dependency and executable-path review only. No model, GPU, fit, capture, or grader execution.

## Disposition

`HOLD_NO_FIT` for both the target-free ordinary endpoint and the four-token conditional localization endpoint. The registered ORDER and SHEET distinguish those endpoints correctly, but the currently staged backend and ordinary-client closures are not yet admissible under CHARTER sections 3.2–3.4, 3.6 and 3.7.

## Verified blockers

1. The initial backend stage claimed the #4353 P4-only graph but its staged runner selected `p1-count-serving`, whose staged integer Cargo manifest selected `serving-wasm`. That includes `serving_root.rs`, the historical graph #4353 explicitly excluded. The stage is being superseded and must not be authorized.
2. Exact #4353 `p4-only-client` is still too broad for an all-compiled-path qualification. At `de8256bf13bafcfefe04d2dae73b2f33920819a3`, `native_geometry.rs` compiles every `not(feature = "serving-wasm")` module under P4-only. That includes `fbs_pair_rows.rs` and `fbs_snapshot.rs`, which contain active `f32`/`f64`, square root, float orbit construction, and float row-dot code. Final-link dead stripping does not cure a compiled-module presence violation.
3. The initial backend stage bundled `third_party/cudarc-0.19.10`, including NVRTC, cuBLAS and an explicit matmul example. CHARTER 3.4 separately names a vendor path, so an unselected prohibited implementation inside the run's vendor closure remains in scope. The replacement must omit this vendor tree.
4. The ordinary measurement stage was built while `score.rs` was a stub. Its build log reports the capture constants unused. The later 197-line `score.rs` has no `run` function even though `main.rs` calls `score::run`; source and executable therefore disagree, and the current source cannot build. It requires completion, fresh host tests/build, source closure and member seal.
5. The ordinary validator reports device parity `NOT_RUN_BY_ORDINARY`. The eventual joined receipt must compare exact GPU and ordinary winner, carry code, four addresses, prior Q48, signed score, emitted original ID and stop at registered conditional and self-fed positions; it must also authenticate frozen/zero equality.

## Boundaries and verified non-blockers

- CHARTER 3.4 says banned code may not exist in any compiled or loaded module or vendor path. A project-bundled `third_party` dependency is a vendor path. An incidental installed CUDA toolkit directory is not part of the run merely because it exists on the host; it enters scope only if project code compiles or loads it. Likewise, generic allocator or loader facilities inside the system CUDA driver do not prove that the project invoked a prohibited operator. Review the project's effective imports, loaded images and launched functions; do not claim qualification of closed-source firmware or the general-purpose driver implementation.
- A minimal adapter linked to the system CUDA driver is defensible when the project imports only device/context identity, primary context, cubin module load/function lookup, allocation/free, synchronous copies/memset, kernel launch and synchronization; the run must bind those imports and the exact loaded cubins/functions.
- The two inherited project cubins are ELF64 little-endian CUDA executables for SM89. `cuobjdump --dump-ptx` returned zero bytes. A SASS mnemonic scan found no `FADD`, `FMUL`, `FFMA`, `DADD`, `DMUL`, `DFMA`, `HMMA`, `MUFU`, `RCP`, `EX2` or `LG2` instructions.
- `p4.sm_89.cubin` SHA-256 is `7b12da42688cdd704ca042d1a0d928683ca21178eca124e011b2f58afeffaa74`. Its only text sections are the project kernels `p4_bar_a_windows_kernel` and `p4_parity_batch_kernel`; 4414 uses the parity kernel.
- `lexical.sm_89.cubin` SHA-256 is `0347248a0e4dde7daad1fc50334b96fc33129ca3da62cccabc4b1664ae09c5b2`. Its only text sections are `lexical_capture`, `lexical_fit` and `lexical_evaluate`.
- The P4 CUDA implementation is not a 4,096-by-22 dense GEMV. It forms one constant-size default mixture, then applies exact KN and sparse ML, Pick, S3, S2 and cache deltas. Full-vocabulary loops perform integer lookup/election and remain a cost to report, but are not a dense parameter contraction. The 22-weight scalar expert reduction is integer mixture bookkeeping, permitted by the current section 3.3 matrix-multiplication boundary.
- The 4414 blind packet does not leak fit targets into ordinary inference. The capture writes only literal role messages and invokes the client with those messages. Fit and truth IDs are detached. The four shared response IDs belong only to the explicitly conditional diagnostic and cannot support an ordinary-success or transfer claim.
- Packet pins observed: packet manifest `929eb633929098c503c72dbc17b71754e0a2a2f7b926369c45e434392aecaf82`, blind `0ec8584fe02d24c859c917123689d4c9d4b2d3669dd3ed14dc09224e47131d9c`, truth `10a6fa2695b36ee59656e47a55c5223969c0d079b729c5c4ef78dd24fa9b0453`, tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, frozen P4 `e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776`, bound state `368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778`.

## Repair acceptance criteria

1. Seal a minimal P4 client compile graph that excludes the historical serving root and every unused float/reference module; supply the selected Cargo feature tree plus archive and final-executable scans.
2. Seal the project-owned CUDA adapter without a bundled CUDA vendor tree. Record its effective system-driver imports, the exact two loaded cubins, the exact four launched functions used by the fit path (`p4_parity_batch_kernel`, `lexical_capture`, `lexical_fit`, `lexical_evaluate`), device identity and launch shapes. Refuse malformed/non-SM89/non-ELF images, absent or extra required functions, wrong device capability, argument/context mismatch and asynchronous launch error.
3. Complete and rebuild the ordinary capture/grader stage; seal source, dependency closure, binary and controls.
4. Join device and ordinary receipts at raw integer fields before grading any reply outcome. A mismatch is instrument failure.

## Smaller pure-discrete alternative

A separate D11 lexical-only configuration could use the same four signed i16 banks and orbit/codebook addresses over a uniform or zero integer prior, avoiding the 3.99 GB P4 carrier. It is not presently FIT-ready: there is no registered shared trainer/ordinary artifact, serialization receipt or bit-identical replay for that base, and changing the prior changes the registered comparison. It requires a separate preregistration and qualification if the P4 closure repair is abandoned.
