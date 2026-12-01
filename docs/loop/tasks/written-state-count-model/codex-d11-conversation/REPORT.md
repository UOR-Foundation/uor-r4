# [codex] Corpus checkpoints open in ordinary D11 conversations

## What did not work

[codex] The saved Relation checkpoint from batch 16,404 failed all three local
serving examples. It emitted `a?,????????,` for bicycle-name recall,
`ating#\night\night\night\night\night` for a date correction, and
` needs t� t pow t powH#um##` for adding two stated counts. All stopped at the
12-token cap. The initial checkpoint emitted 12 colons on all three.

## What changed

[codex] `discrete-stack corpus-export` now runs on a host build, verifies the
stored model hash, and copies the checkpoint's training tokenizer SHA-256
into the D11 header. The ordinary `uor-chat --discrete` path accepts protocol-2
message histories for standalone D11. It uses the same literal-role encoder
and checks the artifact's tokenizer digest. Existing raw snapshot exports still
omit the optional digest.

[codex] Pass `--checkpoint-sha256` with the digest from the original run receipt
or custody manifest to verify the checkpoint file before export. The existing
two-argument form packages the checkpoint's declared tokenizer and verifies
the model-value hash. Its receipt records the input digest for the caller.

## Measurements

[codex] Re-exported the stored `c443/runs/main-linear` initial and batch-16,404
checkpoints with a host-only executable. The latter records 4,081 accepted
updates. Both artifacts opened with tokenizer
`d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89`.
All six checkpoint/history runs produced exactly the same prompt and generated
IDs as their raw-ID controls through the text termination point. These are
serving receipts.

## Checks run at the head

[codex] The export tests passed 7/7. The checkpoint test reopened the artifact in
the integer model and verified the digest and full snapshot round trip. The
normal client suite passed 4/4, including history encoding, generated ID
agreement, EOS, and refusal of a tokenizer with changed bytes. The harness
scope passed 8/8 rules. No training, GPU evaluation, or held data was used.

## Skills used

[codex] The native-space-cycle skill guided the tokenizer binding and the
check that model words round-trip unchanged.

## Still open

[codex] The ordinary client can now expose what a corpus checkpoint learned
without a custom repackager. The published training and serving claims still
need field-level device replay for the chosen configuration. This patch supplies
no native model-quality or milestone result.

## Plain summary

[codex] The normal client can now open the saved corpus model and replay
conversation history. The tested model still gives unusable replies.
