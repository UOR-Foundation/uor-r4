# Wick replay and evidence

The run root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-key-swap`. Its predecessor is the sibling `20261121-codex-post-job`. Use a new results directory for each replay. The [capture recipe](capture/README.md) regenerates the ordinary conversations and seals. Gold and original assistant addresses are grading-only files.

| Input | SHA-256 |
|---|---|
| Frozen D11 | `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` |
| Predecessor frozen diagnostic | `77cceb1183364beec0cd4f849a7bbd1598063d1a50255d1797885f43cb30b634` |
| Sealed key-swap diagnostic | `d29bb48c6a0b02ebd9bdfbcbd29d5cc0cd54549238cd9d0ac8234304bb835643` |
| Fresh strict input | `bb103f253d0ddd5ab08f065933a6a968fe3129083ec4b4cfab522998dced11a1` |
| Final predispatch FIT manifest | `1d9aa454685cd08c25efab8cf62fd32054a1421e1a6786b4dc60e4f27697b642` |

1. Build the [Rust key-swap diagnostic](../../../../labs/question-causal-state/post-job-key-swap/README.md) from the sealed predecessor source, then calibrate on the predecessor input. Native and explicit same-key traces must match the predecessor in full after removing only the added `post_job.key_swap` field. Verify the unchanged D11, input and executable identity in the [final FIT](FIT.md). The held runs used the separately sealed executable in `audit/fit-final`.
2. Run the [dispatch script](evidence/dispatch-wick.sh) with the run root, frozen predecessor executable, sealed candidate executable and final FIT manifest path. Each invocation uses identical input and sets one constant state, `nothing` or `home`. The dispatch script seals all eight raw packets before the grading step. Run `sha256sum -c raw.sha256` inside the results directory. [Fresh raw hashes](evidence/raw.sha256)
3. Run [grade-wick.sh](evidence/grade-wick.sh) with the run root, independent `audit/reference.json` and a new empty output path. Use the generated `native.json`, `same.json` and `swap.json` with [transitions.jq](evidence/transitions.jq) to produce the matched first-pass and retained ledger. The independent second grader also checks actual selector and inventory keys, original addresses, terminal state, and prefix invariance for each state separately. [Audit](AUDIT.md) · [Independent audit manifest](evidence/AUDIT.sha256)

The raw archive is on Wick ZFS in `/mnt/plexpool/uor-r4-corpus/archives/codex-post-job-key-swap-20261121/`. The verified local mirror is `~/uor-r4/local/codex/post-job-key-swap-20261121/`. The archive includes the superseded preflight and both fresh and historical calibration records. [Archive digest](evidence/archive.sha256) · [Readback](evidence/archive-check.txt)

The private Hugging Face dataset rejected this upload because the account's storage limit was reached. The final archive passed full byte comparison of all 789 extracted files against the Wick originals and a separate SHA-256 check on the local mirror.
