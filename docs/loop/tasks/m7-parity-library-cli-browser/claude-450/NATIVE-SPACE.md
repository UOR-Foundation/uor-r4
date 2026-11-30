# Native-space items: the question reader served in the browser, claude-450 (D85)

The five items `.agents/skills/native-space-cycle/SKILL.md` asks for, written for serving the carried question reader through the `wasm32` engine [claude]. Nothing is trained in this unit, so the items describe one served state and its replay across hosts. The reader's own state and TRAIN path are in [claude-443's page](../../m2-train-grounded-replies/claude-443/NATIVE-SPACE.md).

## What is not yet true

- **One browser, one machine.** The browser replay ran in headless Chrome 157 on Linux x86_64. No other browser, no other operating system and no visible window were run [claude].
- **No instruction-class measurement of the reply path.** `scripts/audit_zero_matmul_wasm.py` audits seven stack symbols. It does not name `replyDiscrete`, so the reader's reply path in the bundle has a source read and no instruction count [claude].
- **A reply carries no session state.** Each call rebuilds its state from the prompt ids. The `UR4SESS1` save and restore of the registered M7 protocol has no counterpart here [claude].
- **The chat history rule is a serving choice.** The worker writes every earlier turn with an empty reply, which is the shape of the TRAIN conversations. The reader did not learn to read its own earlier replies: fed them, it answers `36` of `512` rows [claude].
- **No CI job builds or runs any of this.** The bundle, the Node runs and the Chrome runs were made on Wick by hand [claude].

## 1. State schema

Schema `uor-r4.lut-discrete-question-reader/1`: an eight-byte magic, a little-endian `u64` header length, the header JSON, the `UORRDR04` reader file and the M1 D11 parent, each bound by SHA-256 in the header [claude]. No field was added and no byte was changed in this unit. Every field the reply path reads is an integer word (see section 1 of claude-443's page).

| Part | SHA-256 | Bytes |
|---|---|---|
| Carrier | `604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd` | 122,111,038 |
| Reader file (`UORRDR04`) | `44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c` | 35,574,650 |
| Parent (M1 seed-1 D11) | `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d` | 86,536,132 |

## 2. Shared operator paths

One source, `uor-r4-reader-runtime`, reached through `IntegerDiscreteModel::question_reply` [claude].

| Host | Caller | Build |
|---|---|---|
| Command line | `question-reader-d11` | x86_64 Linux, `reader-serving` |
| Engine under Node | `replyDiscrete` → `wasm_discrete_reply` | `wasm32-unknown-unknown`, `reader-serving` |
| Studio worker under Node | the worker's `reply` and `generate` actions → `replyDiscrete` | the same bundle |
| Headless Chrome | the same worker, from the parity page and from the built Studio | the same bundle |

No reply id is chosen in JavaScript. The worker builds the prompt text, encodes it with the tokenizer bound to the parent, and decodes the ids it gets back. The one decision it makes is to show nothing when the reader reports no question form [claude].

## 3. Replay oracle

The reply ids of the `512` rows of `m2-reply512` at a limit of `48`. For each row the stream holds the reply length as a little-endian `u64` and then each id as a little-endian `u32`; the stream is hashed with SHA-256 [claude]. The ORDER described the stream without the length word; the length word is what the script writes.

| Host | Rows equal to the reference | Reply ids | SHA-256 of the stream |
|---|---|---|---|
| Command line | 512 of 512 | 6,664 | `4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6` |
| Engine under Node | 512 of 512 | 6,664 | the same |
| Studio worker under Node, by ids and by chat messages | 512 of 512 | 6,664 | the same |
| Headless Chrome, parity page | 512 of 512 | 6,664 | the same |

The command line's served-words hash, `440d7cd0df34c1553fc72dab09030f88a1275f4a94d007f45200f121a46923de`, is the one claude-443 recorded for this reader [claude].

Controls, nine, under Node, each refusal checked by the reason it gives. Refused: one changed reader byte and one changed parent byte (`question reader or parent binding mismatch`), a reply asked of the parent alone (engine and worker), generation asked of the parent alone (worker), a prompt id past the vocabulary. Accepted, as the twins of two refusals: the carrier with one byte changed and changed back, and a prompt ending in the last id of the vocabulary. A limit of two returns a prefix of the limit-48 reply [claude].

## 4. Gradient and update

None. Nothing is trained, and no count or row is written while serving [claude].

## 5. Serialization

`question-reader-d11 pack` joins the reader file and the parent under the header that binds both by hash. There is no numeric conversion and no F32 master. The engine refuses a carrier whose parts do not hash to the header's values [claude].
