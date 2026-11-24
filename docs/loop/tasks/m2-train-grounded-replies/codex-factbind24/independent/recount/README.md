# Independent raw-address recount

All 22 independent counts matched the registered grader for each of eight cohort/arm combinations. The recount starts from the sealed reference, blind stock prompt and original writer output. It independently checks that the returned tokens equal the last attempted pass, that each step's raw word 22 equals its emitted token and that exact answers end in a physically emitted EOS. To qualify a present answer it reads every value token and its period at the required original address from raw word 21. Each read token must equal the token on the observed prompt tape. [Recount](recount.jq) · [Comparison](compare-grade.jq) · [All eight comparison receipts](grade-agreement.check)

| Cohort | Role / span source | Present, exact through source and EOS | Correct requested role | Correct binding on present | Missing withheld / missing reached | Retries | Tokens across attempts |
|---|---|---:|---:|---:|---:|---:|---:|
| Primary | supplied/supplied or inferred/supplied | 13/64 | 88/88 | 64/64 | 24/24 | 47 | 1,047 |
| Primary | supplied/discovered or inferred/discovered | 2/64 | 88/88 | 24/64 | 10/24 | 42 | 943 |
| Bridge | supplied/supplied or inferred/supplied | 34/96 | 128/128 | 96/96 | 32/32 | 44 | 3,321 |
| Bridge | supplied/discovered or inferred/discovered | 16/96 | 128/128 | 44/96 | 16/32 | 44 | 3,268 |

On the primary, 26 answerable discovered-span rows had no interval and withheld the reply. On the bridge, that happened on 32. All emitted content on missing cases came from a chosen interval, despite correct role selection. A real primary example is row `19c3788f338c28e05cce5b769d17af09542e6d3a0c8aefb4fa476df6bc0820bc`. The user declared residence at brown oak village and denied working at brown harbor arcade. The inferred reader selected the requested job role and returned the residence interval [11, 14]. The writer emitted “Your job is brown oak village.” through EOS. The 40 primary first-turn caps remain in attempted counts and contribute neither abstentions nor reached answers.

Both cohort receipts bind the exact original raw-output checksums and independent verification recipe. [Primary](measured-primary/recount.sha256) · [Bridge](measured-bridge/recount.sha256)
