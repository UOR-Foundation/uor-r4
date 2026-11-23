# Native scope gate writer

The candidate uses the sealed native locator writer on Wick as its source and the same integer D11 artifact. All three experimental policies share current-user sentence enumeration, source-span validation, job binding, polarity and uniqueness. Each takes `ARTIFACT POLICY both INPUT`. The experimental policies reject the optional addressed-clause sidecar.

| Policy | Action at the verified second period |
| --- | --- |
| `pending-scope-gate` | Use the native predicate to permit, withhold or abstain on a source-backed scope qualifier |
| `pending-scope-permit` | Permit a uniquely bound action with a source-backed qualifier, including a structurally isolated unknown condition |
| `pending-scope-withhold` | Withhold a uniquely bound action with a source-backed qualifier |

All three inherit the same action bit for unscoped commands. A valid omit consumes `false`. Withholding and abstention consume `null` and reach the inherited fallback. The reader never uses supplied applicability to select an action, resolve a conflict, bind a job reference, change polarity, or select a value address.

The receipt at `reader_inference.locator.candidates[].scope_gate` includes structure, exact scope and body spans, predicate, required completed count, native applicability and actual application. `reader_inference.bit` is the provisional action. At the physical opportunity, `reader_inference.consumption` includes its index, the eligible bit and the consumed bit. Fixed modes share the same extraction and native applicability evidence.

The native grammar recognizes completed-opening predicates for two or three sentences, whole-reply count qualifiers, and the inherited next-sentence qualifier. Structurally isolated modifiers can expose unknown predicates to the fixed controls. Multiple modifiers, quoted actions and condition text that can absorb an action verb or negator are rejected. Whole-reply once and twice and action negation stay in the command body. The verified pair is one job sentence and one home sentence, so a whole-reply total of one consumes `false` and a total of two consumes `true` when the ordinary action and count binding admits it.

Wick source, patch, executable and calibration are under `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-gate/writer`. This experiment runs integer CPU serving diagnostics. The finite Rust inputs and predecessor calibration are the writer's only test inputs.

| File | SHA-256 |
| --- | --- |
| `CANDIDATE.sha256` | `910daf0bed0fb6bb629b226c21cb30eaa8ea0f29bebc470dba4b4ca6c66e7817` |
| `source-tree.sha256` | `79d698e77742fbc9d16988f973346c17535803f9ee96f3e3427752eb956ecbfc` |
| `calibration/calibration.sha256` | `9aeea09a97f3d3b593b3cb20477e6fbf97345d7d75f397ee0c97ddd4a07a9ffa` |
| `target/release/direct-retry-writer` | `4b9aa0780c3b8b5f66308b5246c7f805a819df43c1876a3c299095d6ff94c4f1` |

The 126 runtime tests passed. The four predecessor prompts replayed byte for byte across 46 earlier modes, `pending-content`, and both addressed-span controls. The native and permit scope modes reproduce the historical full trace apart from the added receipts. The withhold mode reproduces the steps through the verified second period, consumes `null` for scoped candidates and inherits unscoped polarity. Changing row IDs preserved traces and receipts in all three modes. The first calibration launch looked for the addressed sidecars in the wrong sealed directory and exited before replay. That attempt is retained under `calibration-missing-sidecar` and `calibration-missing-sidecar.log`.
