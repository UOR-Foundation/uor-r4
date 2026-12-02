# Integer instruction and admission learner

The study reuses the preceding signed joint reader's integer source rows and exact writer. The learner accepts the frozen prior TRAIN key map and a file explicitly marked TRAIN. The file contains labelled ordinary requests, fact-only and single-role negatives, and closely matched quoted or negated commands. Fresh labels and scores are outside the fitter's inputs.

An exact prior TRAIN key binds each opening and third-period action pair to the original row inventory. The program locates the first copy action in the saved joint and confirms that the stored opening and release rows have positive votes. A separate CUDA TRAIN replay forces the same exact prior key for both horizon requests for each role. It checks that the labelled first three spans are copied in order through their original period addresses. Both route comparators fit on the same witness-qualified support. All positives remain in the phase gate, with a missing conditional observation when the source replay fails to reach the labelled third period.

CUDA rebuilds integer coordinates from token IDs using the served D11 codebook, Cl(0,6) signed axes, and the last authenticated declaration period. It computes width-zero whole instruction geometry and contiguous windows of one through four token IDs. Each candidate point stays an observed integer coordinate tuple. There is one medoid per protected class cell, chosen by minimizing the class-mean L1 distance minus the opposing class-mean L1 distance using exact signed integer products. Width selection maximizes minimum in-fold class recall, then total correct, then chooses the narrower width. Identical projections with the same label and training family can share one representative with integer multiplicity. Supervised point selection, ranking and votes exclude the entire scored family. The shared Rust rank independently checks every CUDA out-of-family match, per-target distance and native projection word.

Whole opening uses four points for the two first-copy actions and chooses the lowest route ID when two equally near targets agree on the physical opening. Equal distance across opposite first actions abstains. A third release compares two ending choices restricted to the authenticated first-copy action. Phased opening uses the same four protected cells collapsed to two first actions. Each phase-specific release compares two points for the authenticated first copy. A separate trained admission bank makes a two-class choice before the first emitted token. A tie or missing alternative earns no strict credit.

The train command records the physical TRAIN witness, all family-excluded fits and operational TRAIN replays. It saves per-category strict margins, complete matched pairs, conditional third release and the selected trajectory, including first wrong IDs and physical release addresses. The preregistered prospective gates determine the models it packs. All exported policy variants store identical banks and signed source rows at equal byte lengths. The mode words choose original, whole or phased routing and whether to consult the admission bank.

Build and run on the authorized Wick environment. Use fresh output paths and hold the shared GPU lock during device execution.

```sh
cargo build --release --locked -j 2
/usr/local/cuda/bin/nvcc --std=c++17 -O3 -gencode arch=compute_89,code=sm_89 --cudart=shared device.cu -o instruction-device
/usr/local/cuda/bin/nvcc --std=c++17 -O3 -arch=sm_89 --ptx device.cu -o instruction-device.ptx
```

```text
instruction-learner finite GPU_EXEC NEW_DIR
instruction-learner train SIGNED_PARENT SAVED_JOINT TOKENIZER PRIOR_TRAIN_KEY_MAP TRAIN_JSONL GPU_EXEC NEW_DIR
instruction-learner verify POLICY_D11 TOKENIZER ORDINARY_ROWS_JSONL GPU_EXEC NEW_DIR
```

The finite control exercises same-role and opposite-role ties, a changed release action, admission before output, an equal-ID forged copy address, and an unreached turn after an unterminated reply. For ordinary replay, Rust rebuilds the literal transcript from each user message and actual earlier assistant outputs. CUDA independently ranks the loaded policy and advances the frozen writer until EOS, exhaustion or the 48-token cap. The verifier compares integer features, policy decisions, active keys, physical copy addresses and periods, cursor state, literal state, emitted IDs and EOS against the ordinary process trace. When the policy defers, CUDA verifies zero learned emissions and the signed parent's actual output supplies the history.
