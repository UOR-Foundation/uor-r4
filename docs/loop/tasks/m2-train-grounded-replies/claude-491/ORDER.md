# claude-491 order — the claude-490 name-end probe on Stage 2's fresh trunk [claude]

M2, #2030. Headline: R1 blind panel, today's best **21/128** (claude-484); the bar is **52/128**. This unit is a $0 CPU probe. It does not move R1. It answers one question: does the fresh attention trunk that Stage 2 (claude-488, PR #4486) is pretraining carry a name's identity at the name end, and can a read find it without being told where the name is?

## Why
- claude-490 A1 (PR #4490): on the old frozen checkpoint `672d5f37`, an integer read at the name-end frames picks the right fact **24/24** on the strict heldout panel. The model's own read got 12/24.
- claude-490 A1b: with the positions taken away (max over a 12-frame window and 6 lags), it fell to **19/24**, with only 4/24 winners at the name end. KILL.
- Stage 2's probe479 sees **606‰** on the trunk at `Assistant:` and **847–883‰** on the prompt average. The averaged state carries more than the last one. So the averaged read is tested here too.

## Recon (11:48–12:00 UTC, read-only)
- Wick was not loaded: Stage 2 was at 100 % GPU and 4,941 tok/s, stage 4 of 6, and no probe was running.
- Stage 2 snapshots, all UORBFY04 at 20,605,530 bytes, dim 512, with a trained KV read (probe479 `trained_read: true`):
  - `stage1.uorbfy04` `13af7f6d…`, gstep 1522, s50;
  - `stage2.uorbfy04` `cbde35a2…`, gstep 3044, s100;
  - `stage3.uorbfy04` `c35f974e…`, gstep 4566, s150.
- probe479 outputs are in `~/work/claude/c488/gate/s{50,100,150}/`.
- `crates/uor-r4-native-vector` and `crates/uor-r4-tokenizer` are byte-identical between `9cc91e069` (the commit Stage 2 was built from) and this branch's base. The A1 scorer's loader (`ButterflyV4Model::from_bytes`, `step_greedy`, `KvStepCache.n`) is the same code that writes these files. The A1 frame `n[..64]` exists in them.
- The old checkpoint had dim 1024, so A1's `n[..64]` was a 64-coordinate slice there too.

## Work
Protocol `A1-FRESH-PROTOCOL.md` first, pushed before any scorer exists. Then the scorer under `claude-491/fresh/`, reusing claude-490's `a1` and `a1b` code, pushed before the run. Then one run on Wick: CPU only, 4 pinned cores, nice 10, Stage 2 tok/s recorded before and after. Results go in REPORT.md, negatives first.

## Constraints
No GPU, no CUDA, no training. Do not start, stop or slow Stage 2. No softmax, no matmul, no trained parameter, no gold index. TEST, lexical and extra panels stay sealed. Keys are never printed. Codex branches are read-only. Nothing on `main` changes except through this PR.
