# Original 16 Wick baseline replay

The signed instruction-admission baseline reproduced all 16 retained scripts through EOS. Each first turn reached EOS and all 16 second turns were issued with client-generated history under protocol 2. The first-attempt and returned second replies matched the signed expected IDs through EOS on every script. All 16 second turns used fallback. Thirteen recorded explicit policy deferral and three recorded no match. The scorer recorded zero learned-writer copy reads and zero cursor releases. The sentinel references specify exact tokens rather than original writer source addresses. [Per-case IDs, stop status and retry](baseline-regress.jsonl)

Replay ran on Wick ZFS from `2026-11-25T20:26:44Z` to `2026-11-25T20:26:53Z` UTC using the existing qualified integer client, with no GPU work. The historical raw rows, scored rows and each of the 32 plain and traced invocations matched byte for byte in stdout, stderr, and exit status. The capture also repeated four of the traced invocations. The preserved root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins/eval/baseline-regress-v1`.

| Bound input or output | SHA-256 |
| --- | --- |
| Qualified Wick client | `a2ee99a856e727b606e34ac8effa7123668653a4e7c14a454a9ac8fcbc15ea75` |
| Signed baseline D11 | `b3c1f532feb39f7eacd6dd34c970ec81a4d5cc86be39e92b30dc6608a42f753b` |
| Signed tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Original frozen-panel manifest | `05fab32b8cbab3c11f8d0ca873754df5421217e08acad3a225ec26ba140cc290` |
| Raw replay manifest | `e54c5f4e0e6e1de45ed0ad85a531e4c5769cf515e09e8efc257f650eee1c34b1` |
| Grade manifest | `d8876b9d50b3662b43855012cd0139ee2fa809d3aa01d42ef354b04a4073b077` |
| Per-case snapshot | `2710cd022888ca79d67de8ac9619d6c3b43de74b662c447d0c0a81db62ba9a87` |

## Previous independent reader

The earlier ordered/all-starts reader reproduced its 3/16 retained replies. Fourteen first turns reached EOS. On eleven of those, the first wrong token of the second reply appears where EOS was expected. Two first turns exhausted the generation cap and the genuine second turns were unissued. [Per-ID first errors and routing](historical-regress.jsonl)

For example, `current-07ff6e77…` continued with “ You” (617) at one-based token 12, where the retained target ended with EOS (1). On `prior-afe5709a…` and `prior-fb6fc949…` the first turn began “ Your” (2997) where the signed first reply began “ You” (617). Both hit the 48-token cap, and their second turn had no emitted token to score.
