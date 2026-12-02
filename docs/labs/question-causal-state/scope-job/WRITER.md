# Scope and job-reference reader

This Wick candidate adds two independent ways to read evidence for the
pending job repeat in the #4187 diagnostic. The existing current-user and
assistant fences bound the tape. Each arm uses the same pending-sentence
locator immediately before the terminal instruction and question. The selected
clause is limited to 240 bytes and 32 words.

| CLI arm | Command scope | Job reference |
| --- | --- | --- |
| `pending-reader` | #4187 command | #4187 job/work object |
| `pending-scope` | Extended | #4187 job/work object |
| `pending-job-ref` | #4187 command | Extended |
| `pending-scope-job` | Extended | Extended |

The scope path recognizes an anchored after-pair, next-sentence or whole-reply
prefix, or an anchored after-pair suffix. It checks clause punctuation and
records the remaining command span. The scope path removes the restrictive
modifier `just` only where an explicit whole-reply qualifier and the existing
count parser agree on a representable total. A whole-reply qualifier with an
additional count, or a relative qualifier with a total count, abstains. The
job-reference path accepts bounded workplace, occupation, employment,
place-of-employment and locative or livelihood phrases as the command's object.
Under omission it also recognizes explicit noun phrases headed by a
restatement or a further sentence. An object binder returns source addresses and
the unconsumed tail to the same count parser.

The same verb, polarity and count transition consumes these inputs. One
additional job copy is true. Zero additional copies is false. Unresolved
evidence yields null and the existing native fallback. The bit is consumed
once, at the next slot after two period emissions authenticated to the job
and home source addresses. The slot-binding opener, writer, retry,
fallback and terminal path are shared across the reader and forced arms.

## Invocation and receipts

```bash
"$WRITER/target/release/direct-retry-writer" "$D11" pending-scope-job both "$INPUT"
```

The existing `baseline.passes[].role_handoff.pending_action.reader_inference`
object retains `bit`, `status`, `clause`, `verb`, `object`, `negator`,
`count`, `scope` and `consumption`. At the authenticated opportunity,
`consumption` has the exact generation `index` and `consumed_bit`. The
surrounding pending receipt still records the legacy inference and both
physically sourced periods.

| Added field | Contents |
| --- | --- |
| `scope_evidence` | Present when extended scope is enabled. `status` is `command_unavailable`, `legacy_command`, `qualified_command`, `scope_count_conflict` or `scope_evidence_unavailable`. Nullable `command`, `prefix`, `suffix` and `count_qualifier` record exact spans. The command span covers the body before any qualifier inside the count is removed. |
| `job_reference_evidence` | Present when extended object binding is enabled. `status` is `command_unavailable`, `job_role_unbound`, `job_role_evidence_unavailable`, `legacy_job_role` or `extended_job_role`. Nullable `role` records the lexical role anchor inside `object`. |

Spans retain absolute, half-open prompt token positions, current-user-relative
byte positions, byte positions within the boundary tokens, and exact token IDs.
A recorded operand is evidence for the reader disposition. The consumed bit
and surrounding physical-period receipt identify a transition.

## Source and qualification

The [patch](writer.patch) applies to the sealed #4187 writer. The two reader
sources are `crates/uor-r4-discrete/src/instruction_pending_reader.rs` and
`crates/uor-r4-discrete/src/instruction_pending_scope.rs`. The rest of the delta
selects modes at the diagnostic entry point and extends the verified-pair test.
The external artifact is the same pinned `order-free-seed1.d11` in the #4187
development packet.

Two setup failures were retained. A finite fixture expected null for a
legacy clause whose comma-delimited command already yielded true. The fixture
was corrected against the unchanged legacy reader. The first historical
checker compared the entire instruction-carry receipt inside a prefix check,
including events after the comparison boundary. The corrected check uses
the terminal feature and written state, as well as actual step records and
emitted IDs through the authenticated pair.

The locked offline Wick build passed 120 reader runtime tests. Finite controls
cross the two capabilities, check exact source addresses, and reject unrelated
roles, quotation, negated referents, compound commands, unsupported or
conflicting qualifiers, previous user turns, terminal commands, missing fences
and counterfeit period addresses.

The historical #4187 replay used all 512 sealed rows.

| Arm | Correct pending bits | Abstentions | Wrong non-null bits |
| --- | ---: | ---: | ---: |
| `pending-reader` | 256 | 256 | 0 |
| `pending-scope` | 256 | 256 | 0 |
| `pending-job-ref` | 288 | 224 | 0 |
| `pending-scope-job` | 512 | 0 | 0 |

The four reader arms and three controls had equal complete step records and
emitted IDs through the physical gate on all rows. Each reader's complete pass
agreed with the forced arm for its consumed bit or the inherited fallback,
after removing the policy-specific receipt. The old `slot-bind`,
`pending-force-true`, `pending-force-false` and `pending-reader` raw JSON files
were byte-identical to the sealed #4187 output. The combined arm selected
128 saved-job, 128 native-job, and 256 terminal branches. The scope-only result
reflects the historical panel's coupling of its scope extension with a novel
job reference. The finite crossing supplies scope-only positive controls.
These measurements concern development replay and finite qualification.
Fresh transfer was outside the writer unit.

The [Wick build](build-wick.sh), [calibration](calibrate-wick.sh),
[calibration checks](verify-calibration.jq), and [seal](seal-wick.sh) are
reproducible from the pinned predecessor. The candidate was sealed at
`2026-11-23T06:20:36Z` under
`/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-job/writer`.

| Wick file | SHA-256 |
| --- | --- |
| `CANDIDATE.sha256` | `cd1f78d90b8b38072b6a60103d159f84452510a3459f30e7bfce541a1e30b6b0` |
| `source-tree.sha256` | `5f1652ff317ed5c049943826a344c2b6976cf086a3a8135f388da9b03e537ae3` |
| `calibration/calibration.sha256` | `756f1169fbab39f7fd4a04752a72602990cd0965f715c7a077edc6c36ccd4430` |
| `target/release/direct-retry-writer` | `5f34f3508d208e72d304c85fc79df9b3c605b2d0673125fb93d974852bb22015` |
