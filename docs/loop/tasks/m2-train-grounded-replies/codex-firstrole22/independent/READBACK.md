# Independent readback

The inferred arm changed the actual opening token in the requested direction for 112 of 144 matched pairs. It did so for 96 of 128 held-wording pairs and all 16 prior-wording pairs. The inverted arm reversed the opening for those same 112 pairs. Neither arm produced both physical two-sentence prefixes in any pair. The inferred arm completed 144 of 288 whole replies through EOS, all job-first, the same cases as frozen source-finish. The ordinary client completed 0 of 288, though its 288 final turns each emitted EOS.

All 112 inferred home-first winners emitted `[617,2097,315]`. Their first value token was a source-less literal at zero-based offset 3, with action `opener_mismatch`; the matching period also lacked a source. In 72 cases EOS replaced the required next job opener at offset 7 or 8. In 40 cases token 955 replaced it at offset 8, 9 or 10. None of these 112 cases advanced to a second opening or the inherited third-period witness. An exact token-prefix score alone would miss the address failure at offset 3.

The inferred arm recognized 224 of 288 requested orders. It abstained on all 64 `put_after` rows and recognized all 64 `reserve_second` rows, although both reverse the requested order relative to role mention. The untouched stored-row arm carried the same inference and reordered the same live query. The job row's 1,682 right counts beat the home row's 1,675, with zero wrong counts on each, for all 288 actual openings. This includes all 112 inferred home queries that scanned the home row first.

The two frozen binaries returned byte-identical results. The equalized neutral arm matched the frozen reply IDs and later physical action receipts on all 288 cases. The [casewise cross-check](parity.jq) also matched the primary grader on all 2,016 case-arm phases. It checked actual output IDs, terminal status, first divergent token and step, both physical-sentence decisions, and the associated entry and period addresses in each authenticated sentence. The two graders agreed on 752 authenticated requested first sentences and 752 second sentences across the seven arms.

Wick audit manifest digests, relative to `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-first-role/audit`.

| Manifest | SHA-256 |
|---|---|
| `FIT.sha256` | `1cee6699b97a41cdb799c09bcd62b367afd5a713ceab9c2ecdc98244bcded03a` |
| `READBACK.sha256` | `96031b5c7a9b9b6886dce5733a479f5a18d6291327a4ae8ee67a7dd89bacda02` |
| `PARITY.sha256` | `a09d7b07e809c094cee7ee1340aba25ea7d7ece794b4ce17ed8a1837de17cf0b` |
