# Assistant successor and job-opener evidence writer

The writer accepts the predecessor's ordinary-reply and blind-prompt input. All arms inherit the original job opener, home locator, retry selector and fixed reader. Run `direct-retry-writer ARTIFACT MODE both BLIND.json`.

| Mode | First-pass operation |
| --- | --- |
| `pending-job-open-seed` | Frozen common baseline |
| `pending-assistant-next` | A, use the authenticated assistant successor at the first duplicate opener |
| `pending-job-evidence` | B, offer the original job read as evidence after its physical copy |
| `pending-assistant-next-job-evidence` | A and B together |
| `pending-assistant-next-rival` | A verifier receives the current user's “ live” address |
| `pending-job-evidence-rival` | B verifier receives the current user's “The ink is dry.” predicate address |
| `pending-job-evidence-stale` | Finite B verifier receives the correct original read with its output offset shifted back one |

A requires the predecessor's verified job read on the same attempt, the release of a copied period, and a duplicate of the just-emitted assistant opener at its original source. The incoming cursor, lookup cursor, endpoint of the prior emission and original assistant start must agree. A reads with the existing integer `Entry::Next`, stays inside the prior assistant turn and passes the resulting physical source forward. Its verifier accepts the token read there. The rival offers the first current-user “ live in” predicate through the same address check. The attempt-level `assistant_successor` object records the offer, original and native sources, tokens, role bounds and decision.

B receives a typed physical read from the predecessor's opener. It independently verifies the original value span and the actual emitted copy, including every address, token, incoming cursor and active-copy transition through the period. For each of forms 1223, 33 and 9 it checks one unresolved first-slot pointer miss at offset 2, replays the unreadable pointer against its original prefix and checks the competing winning row against the recorded native proposal. Each accepted event gains the resolution `job_opener_alternative`. The inherited retry rule uses the remaining unresolved ordinals. The `job_evidence` object records the offered and authentic sources and offsets, copy check, event ordinals and outstanding ordinals. Both B controls retain the true physical job opening.

On Wick, place `build-wick.sh`, `finite-wick.sh`, `seal-wick.sh`, `check-writer.jq` and `writer.patch` under the new writer root's `recipe/`, then run

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261123-codex-openis/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

Eight sealed predecessor cases provided two examples per stop/continue × retry/no-retry cell. The candidate reproduced the predecessor baseline byte for byte, and all seven arms replayed byte for byte. Four reached both interventions. A emitted the assistant “ live” from its contiguous physical source on all four and remained inexact on the first pass. B resolved exactly the three recorded offset-2 events on all four and returned the inexact first pass. On those rows baseline and A each returned four exact replies after retry, while B and A+B each returned zero. All seven arms preserved the other four exact replies. The equal-token wrong-address and stale-offer traces matched baseline after removing only their respective audit objects. The separate zero-attempt fixture was identical across arms.

The release build passed 135 runtime tests and the native-space contract check. The retained four-file patch reconstructed the edited bytes against the full 23,971-file source inventory. The candidate manifest SHA-256 is `6a7fd9e8dc99878335fc88cfefce1ff5edef9e86a9a576aeca3ec32a61ab61a3`. The executable SHA-256 is `da6b97541b6c14edc0f49e420e4552bd1b77e198bd3b2f2ddf8644d273a8a727`.
