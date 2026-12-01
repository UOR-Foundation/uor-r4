# V3 source-action client finite checks

The ordinary V3 entry point accepts an opt-in `--source-action PATH TRUSTED_SHA256`. The request carries independent authority and cursor claim objects with `prefix_sha256`, `first_user_sha256` and a zero-based half-open `raw_bytes` interval in the original first-user message. The trusted digest covers ASCII `uor-r4.v3-source-authority/1\n<PREFIX_SHA>\n<FIRST_USER_SHA>\n<START>\n<END>\n`, using lowercase hexadecimal digests and decimal offsets. An absent authority, a failed authority pin or a nonmatching claim leaves native generation in control. The action verifies protocol-2 role framing and absolute prompt-token bounds. It tries canonical direct copy first, then the existing whole-token source emission compiler on aligned raw bytes, and abstains on unsupported cuts. Reference labels enter the separate scorer.

The action feeds every committed content token through `ButterflyV3Model::step` exactly once if another decision follows. At the output cap, the final displayed ID has no feedback transition. The cap at or before the end of copy produces no native release observation. The first unrestricted decision uses native election and the existing EOS, invalid-BOS and cap rules. `state_before_sha256` is at the completed causal prompt, `state_before_release_feedback_sha256` immediately precedes consumption of the final source ID when a release decision follows, and `state_after_sha256` is the final state of the copy intervention. Each hashes the ordered signed i32 little-endian carry words, then shift history words, then the u64 little-endian `tokens_seen`. The response writer still emits decoded content bytes on stdout and the original prefix, emitted IDs and stop fields in `--trace`. A source-action trace adds the action object.

## Finite execution

`cargo test --locked --offline -p uor-r4-integer --features butterfly-v3-client --bin uor-chat` passed 5/5 on the laptop and Wick. The synthetic CLI test checks the uninstrumented EOS trace, direct copy, exact output IDs, independent recurrent-state replay at all three boundaries, the cap at and before release, and baseline-equivalent fallbacks for absent authority, failed authority pin and mismatched claim. The original tests cover pinned input rejection, malformed checkpoint, role framing and normal generation cap and EOS handling. The independent TRAIN packet readback covers the whole-token recoding and abstaining source boundaries. These are instrument checks.

## Wick build identity

The locked optimized build used rustc 1.97.1 `8bab26f4f68e0e26f0bb7960be334d5b520ea452` on x86_64 Linux and this command:

```sh
cargo build --locked --offline --release -p uor-r4-integer --features butterfly-v3-client --bin uor-chat
```

The local archive originated at `67b224ffe5abe7b7b4430ecf16a4bceb8b974cc9`. The initial archive omitted a workspace path dependency. After adding the pinned instrument directory, tar compared the build-support paths to a fresh archive at that commit and found only expected extraction UID/GID differences, excluding the three intentionally overlaid tracked files. The four overlay digests matched the laptop copies.

| File | SHA-256 |
|---|---|
| Wick `target/release/uor-chat` | `74d501e168143a0b4ea87ba6aaf24c11e4542dd813b7502ee4f8a3490ebf365e` |
| `uor-chat-butterfly-v3.rs` | `c44e728fda28f39c31ae5e17064dbffb9f01779447144281994392e128c9ee9f` |
| `uor-chat-butterfly-v3-source.rs` | `b27cc8b6159cdb4422115c556a52fdcbf7d4c2815b6f0d822e6a417a75230680` |
| `geometric_source_emission_view.rs` | `bd29d478d036d5e65942456d718348866e6fc1b4f21defa139fb422ae1698393` |
| `native_geometry.rs` | `0b34456d69254676bc6794108e0d5bf40c051f756acffd3be835851d33db2096` |

Wick build directory is `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4372-client.HxSuUI0t`.

## FIT follow-up

The first build omitted the native proposal IDs at source commits. The rebuilt opt-in trace includes `native_proposal_ids` in the same order and length as `committed_ids`, including a final displayed ID at the cap. Abstention has no proposal entries. The synthetic fixture independently replays the prompt and preceding commits, verifies the first proposal agrees with the native EOS election, and checks the complete proposal vector. The Wick finite suite passed 5/5 after this change.

The first executable and its original two edited client sources were archived under `previous-client-v1/` in the Wick build directory with a verified `SHA256SUMS`. The active release executable and edited client sources now have these digests, also recorded in `client-v2.sha256` on Wick. The compiler and facade overlay digests above still apply.

| File | SHA-256 |
|---|---|
| Wick `target/release/uor-chat` | `ae4d775a2f8ca25a1b71ae86cbd9fd1f778dcb206622e34f826289f078c05835` |
| `uor-chat-butterfly-v3.rs` | `ef437383327c7a7f14a4a59aec9cd59aaca6488d6f312f5ec6c44f6ef7c190e2` |
| `uor-chat-butterfly-v3-source.rs` | `4d5fc95d844a7c5dd57b8ab840e1df0b8273d18160034a37feeadf2da9c885b7` |
