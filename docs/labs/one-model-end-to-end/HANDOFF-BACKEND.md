# Handoff: backend corpus, data root, and checkpoint format

For the product line (`uor-r4-discrete`, `uor-chat`, continued training). Everything here is measured
and hash-pinned; nothing is a plan.

## The corpus

`/mnt/plexpool/uor-r4-corpus/tokens-8k-reasoning/` — on ZFS, and uploaded privately as
`caseyallard/uor-r4-corpus-8k-reasoning`.

    tokens.u16            1,881,664,992 B   940,832,464 tokens   sha256 7c78463e2254ffc707447a3906aa1a13b92d2de827d83cbf5c40ab2f5f69ebcb
    response_mask.u8        940,832,464 B   833,446,491 response  sha256 a54a67fb7b3b576781bd92e88e8c03c29d2a5a4a6c61d6836e8f9b2ddc9006a3
    manifest.json, attempt.json                build record

433,402 rows, vocabulary 8,192, `max_tokens` 8,192 per row.

**Each assistant turn is `reasoning`, a blank line, then `answer`.** The earlier corpus
(`tokens-8k-clean-2026-11-17`, 385,284,895 tokens) kept the answers only and carried 31 % of the
donor's generated tokens. This one carries 95 %. The donor accounting for the 225 shards is
141,093,485 prompt + 873,477,242 generated = 1,014,570,727; the 5 % difference is rows whose
reasoning exceeded the row cap.

Built with `prepare-chat-jsonl reasoning=keep` from `m2-donor-corpus-2026-11-16/api-a/shard-*.jsonl.zst`
(225 shards, 1,012 MB compressed, 3.95 GB raw). `reasoning=answer` reproduces the old rows.

## Tokenizer — pinned, and the pin matters

    /mnt/plexpool/uor-r4-corpus/runs/20261122-slot-name/tokenizer-8k.json   (226 KB)
    sha256 7d1d0ce286ad0ed190272410d6add285a2d74f3be09ce05342b3d3ef8547603b

`train-in-space` refuses a tokenizer.json that differs from its built-in pin, so a run on this corpus
must export:

    export UOR4_TOKENIZER_SHA256=7d1d0ce286ad0ed190272410d6add285a2d74f3be09ce05342b3d3ef8547603b

## Data root

    /mnt/plexpool/uor-r4-corpus/data-root/
        tokenizer.json                      copy of the 8k tokenizer above (hash-checked at startup)
        ft/dev/tokens.u16                   -> tokens-8k-clean-2026-11-17/tokens.u16    (dev panel)
        ft/dev/response_mask.u8             -> tokens-8k-clean-2026-11-17/response_mask.u8

Kept on ZFS deliberately: it used to live in `/tmp`, which is tmpfs here, and a reboot destroyed it
once. A run needs both `--data-root` and the dev panel to exist before it starts.

## Checkpoints this trainer writes

    <out>/models/step-NNNNNN/
        config.json          the run's LongConfig, including width, vocab_size, context,
                             objective, steps, lr, and dense_mlp (the ternary core's hidden width)
        model.safetensors    ~177 MB at 44 M parameters

`dense_mlp > 0` means the layer's MLP is a dense ternary block (`mlp.t_up.weight`,
`mlp.t_down.weight`) instead of the sheet mixer. Those tensor names are the ones the export
validators now accept; see `50a91522d`.

A checkpoint can be resumed with `--init-from <model dir>` on the same binary; the artifact identity
refuses a checkpoint whose `native_vector_writer.rs` differs.

## The current measured configuration

    44,219,520 params (core 37,928,064 ternary, embedding 6,291,456)
    width 768 · dense-mlp 4096 · vocab 8192 · context 512 · batch 3
    rivals 256 · tail-weight 0.125 · head-margin 0.1 · lr 0.003 cosine · int8 readout

At 12,288 steps on the reasoning corpus, rivals 256: **bits 5.4984, top-1 349/2033**, against the
86k sheet core's 5.6238 / 330 on the same panel — the dense core is the better backend.

## Two defects worth knowing before either track builds on this

1. **Bits degrade after roughly 4,096 steps**, under both cores and at both rival counts:

       sheet   5.4745 -> 5.5002 -> 5.6238
       dense   5.5231 -> 5.4015 -> 5.4984
       50k run (rivals 64)  5.700 at 25k -> 5.943 at 50k

   Top-1 improves over the same span, so the head is sharpening while the tail spreads. Being
   measured now: whether the tail weight is the lever.

2. **`fbs-export` will not build with `--features serving-wasm`**: `crates/uor-r4-integer/src/stack/session.rs`
   calls `super::relation_read`, which main deleted in `e2bbb4640` while leaving the callers. The
   pre-existing binary works, so nothing is blocked today, but that build is broken for anyone who
   needs to rebuild it.

## What this backend does *not* touch

The export, client and continued-training plumbing (`uor-r4-discrete`, #243/#244). This document
exists so those can consume a checkpoint trained on the 941 M corpus without re-deriving the paths,
the hashes, or the tokenizer pin.
