# V4 engineering fixture runner

Stage these seven files in an isolated input directory.

| File | Origin |
| --- | --- |
| `uor-chat` | Reviewed ordinary client release binary |
| `v4-physical-replay` | Reviewed `../replay/Cargo.toml` release build |
| `v4-engineering-verify` | This directory's locked release build |
| `checkpoint.uorbfy04` | Pinned frozen D512/L10 checkpoint |
| `tokenizer.json` | Pinned ordinary tokenizer payload |
| `chat-manifest.json` | `../evidence/chat-manifest.json` |
| `butterfly_kernels_v4.sm_89.cubin` | Audited image identified in `../replay/README.md` |

Place `device.sh` and `device-gate.sh` alongside each other. The runner takes `INPUT_DIR GO_JSON GO_SHA256 GPU_UUID FRESH_OUT`. The release JSON binds `lab` to `codex`, `unit` to the number `4386`, `decision` to `v4-engineering-fixtures`, and `gpu_uuid` to the complete observed RTX 4090 UUID. The other required fields are `runner_sha256`, `gate_sha256`, `client_sha256`, `replay_sha256`, and `verifier_sha256`. The top-session release supplies the trusted release SHA-256 independently.

The runner checks authorization and UUID, locks the established Wick GPU lock where applicable, checks the exact desktop RTX 4090 and its process query, and verifies input identities. The verifier builds the fixture IDs by directly encoding each role marker, content segment and separator with the pinned tokenizer, and inserts BOS and historical assistant EOS explicitly. Both clients run the single-turn and three-turn fixtures at caps 1 and 8. The verifier compares IDs, stop, and every prefilling and fed-token state boundary, then decodes the physical content IDs to compare ordinary stdout byte for byte. It reports the first unequal value with its field and index. Only four verified runs produce `COMPLETE`.

On a Linux device, the launcher uses Bash, jq, nvidia-smi, GNU time at `/usr/bin/time`, awk, standard GNU file utilities, and flock on Wick. Its verification and device-gate tests need no GPU.

```sh
cargo test --locked --manifest-path Cargo.toml
bash test-device-gate.sh
```
