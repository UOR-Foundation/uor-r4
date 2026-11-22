# Independent raw readback

The fresh carry selected home on 224/256 rows, abstained with zero votes on 32/256, and selected stop on 0/256. All 96 carry errors were stop requests that emitted home opener 617 where the reference ended at EOS 1. The 32 correct stop replies came from the equal-row neutral fallback. Positive vote ties did not occur in the fresh panel. The independent readback verified the full trace path through the source-period successor and found the enabled carry's 32 desired pair flips in one of four wording families.

| Arm | Correct immediate branch | Exact through EOS | EOS terminal | Any / desired pair flip |
|---|---:|---:|---:|---:|
| Frozen native | 128/256 | 16/256 | 128/256 | 0/128 / 0/128 |
| Same-row disabled | 128/256 | 128/256 | 256/256 | 0/128 / 0/128 |
| Enabled carry | 160/256 | 160/256 | 256/256 | 32/128 / 32/128 |
| Inverted carry | 128/256 | 128/256 | 256/256 | 0/128 / 0/128 |
| Matched supplied | 256/256 | 256/256 | 256/256 | 128/128 / 128/128 |
| Crossed supplied | 0/256 | 0/256 | 256/256 | 128/128 / 0/128 |

The matched and crossed arms are the per-row joins of the same-reader fixed stop and fixed home arms. Each individual fixed arm returned its branch on all 256 rows and was exact on the 128 rows for that intent. The crossed first error was at offset 0 relative to the target for all 256 rows. Disabled and inverted first failed at target on all 128 continue rows. Inversion replaced each of the 224 definite home states with stop and preserved all 32 abstentions. Both states selected the first qualified stop row and emitted EOS. The enabled, fixed and disabled paths used the same physical two-row inventory. First and retained totals were equal across every arm. Each row reached the physical period and matched the predecessor prefix through it, and zero retries executed.

The candidate reproduced all three legacy arms byte for byte. Frozen native used EOS at the target on eight pairs and home opener 617 on 120 pairs, with identical pair output at the target in all 128 pairs. It failed at target on 120 stop and eight continue rows. After a correct immediate home opener, 112 continue rows diverged later. Sixteen diverged at target +4, eight with expected 280 and eight with expected 1957, each emitting 16. The other 96 extended past the reference EOS with job opener 2997 at target +7, +8 or +9 in 24, 40 and 32 rows respectively. The 128 native cap exits remain in the denominator.

For all 1,280 first passes across the five new-reader arms, both overlay rows were physically present and qualified on the same prompt, keyed history, tail and read phase, with equal standing of two right and zero wrong. The reader visited both rows. The raw winner matched the installed overlay entry, consumed state, emitted token and winner source. Each winner was a token row with a null source pointer. The preceding period retained its authenticated physical source address. The home row authorized the inherited fourth-home gate in all 224 carry rows emitting 617 and all 256 forced-home rows. The other treatments' winning stop rows never authorized that gate. The carry was consumed exactly once at the source-period successor and the live state was clear afterward.

| Family | Stop votes (stop, home) | Continue votes (stop, home) | Any / desired flips | Exact replies |
|---|---:|---:|---:|---:|
| w0 | (1, 3) | (1, 3) | 0/32 / 0/32 | 32/64 |
| w1 | (0, 1) | (0, 1) | 0/32 / 0/32 | 32/64 |
| w2 | (0, 7) | (0, 7) | 0/32 / 0/32 | 32/64 |
| w3 | (0, 0) | (0, 2) | 32/32 / 32/32 | 64/64 |

The matched w3 pair result split 16/16 on each question ending. I recomputed every vote from the actual strict-prompt token positions and exact packed Ladder addresses. Of 928 physical vote occurrences, 224 lay inside the paired changed span and 704 entirely outside. Zero crossed a span boundary. The 192 rows in w0–w2 with outside votes included both sides of each pair. w1 drew all votes from outside the changed span, as did the continue half of w2. The w3 continuations had two inside home votes each, and the w3 stops had no votes. This is a limited transfer result for lexical current-turn reads. The downstream comparisons verify a state-dependent physical read. The fresh lexical failures identify where the intake loses the requested distinction.

The Wick run is under /mnt/plexpool/uor-r4-corpus/runs/20261122-codex-instruction-carry. The independent calculation reverified the sealed 11-file raw manifest, SHA-256 33b70fc19651faf6abb1d431ee8b85cb3d8e05478b9647f3f716c3c059424d52. The independent output manifest is audit/fresh-audit.sha256, SHA-256 f50f083cd80411e94041b2d04e95a6083cdc20e0f7d47dc7a638aeb2fd201a9b. The per-row receipts and subgroup summaries are under audit/fresh. The prelaunch FIT seal and independent capture identity also reverified before readback.
