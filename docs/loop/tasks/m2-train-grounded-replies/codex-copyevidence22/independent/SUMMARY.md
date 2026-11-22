# Independent Wick copy-evidence readback

Wrong entry, stale advance, and the single-component arms all retained the frozen predecessor’s 160/384 exact replies through EOS. Both verified components together retained 288/384 exact replies. The combined arm retried 256/384 rows. Every other arm and the frozen predecessor retried 384/384. The combined arm and every control had the same natural first-pass score of 288/384.

| Ending | Matched rows | All arms exact first | Prior and controls exact returned | Both exact returned | Both retried |
| --- | ---: | ---: | ---: | ---: | ---: |
| Job | 128 | 128 | 0 | 128 | 0 |
| Now | 128 | 80 | 80 | 80 | 128 |
| Present | 128 | 80 | 80 | 80 | 128 |

The combined arm returned both exact replies on 144/192 pairs. The other arms returned both on 80/192. Stop and continue each contributed 64 exact returned job replies under both, plus 40 now and 40 present. Every intent crossed against the opposite fixed completion state scored 0/384, before and after retry, in all arms.

In each fixed state, all 128 job-ending first replies reached EOS and 64/128 matched the independent reference. Both kept all 64 exact and returned EOS on all 128. The other arms retried all 128, returned 0 exact and reached EOS on 80 before the remaining 48 stopped at the cap. Each state had 40/128 first and returned exact on each of now and present in every arm. On intent-matched job returns outside both, all 128 first errors were at zero-based token 2 (`before_slot`, expected 435 and got 262). At each of the two other endings, 16 matched rows first diverged at each of offsets 19, 22, and 25 in a `released` read, with identical first and returned errors.

In each fixed state, the combined arm cleared 128 entry and 376 advance miss events for the 128 job rows. The wrong-entry arm rejected all 128 same-token presentations at the earlier generated assistant address and kept all 376 valid advances. The stale-advance arm rejected all 376 stale cursor presentations while accepting all 128 valid entries. Both controls retried every job row. Entry evidence also resolved the measured entry event on all 256 now/present first attempts per state. The advance span did not authenticate there and unrelated unresolved events preserved retry.

The baseline is byte-identical to the authenticated #4165 predecessor after removing the sole new observation field. All arms have bit-identical physical first-pass traces and matching physical traces for every actual retry when compared with the same prior retry. The comparison retains native routes, all raw steps and proposals, source and cursor transitions, emission, boundaries, and the original miss records. Changes to resolution and retry variables are independently reconstructed and checked separately. The readback joins independent references only after validating physical traces against the sealed packet. This is a scoped integer serving measurement under supplied completion states.

- FIT manifest SHA-256 `509abb6ced33f404b3fe78b7175249bd908f2666a5891e0e71dcf81dafaee12c`.
- Fresh verifier seal SHA-256 `be99b81ad2a18e06a8a51d76f5de5d63970c6b8de5a30cb19d32ecbd919eaf08`.
- Fresh JSON summary SHA-256 `df9f1b7ad8d030b08ebc63aaf11af57789c476dfa86b4a972f05a34e4a6b1685`.

The full raw traces and independent row receipts are on Wick in `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-copy-evidence`, under `results` and `independent/fresh` respectively.
