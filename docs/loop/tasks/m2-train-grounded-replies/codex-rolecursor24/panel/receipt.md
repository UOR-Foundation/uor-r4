# Panel and baseline receipts

The pre-output seal on Wick is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor/panel/frozen`. The seal time is `2026-11-25T03:16:50.258809086Z`. The training scan is finite and uses the artifact-bound tokenizer in bare and leading-space form against all 1,637,594 IDs in the registered UORT corpus. The archive scan uses the inherited 342 verified manifests and adds 544 script files from the #4252 original and readback directories. The combined inventory contains 188,222 utterance lines, counting repeated archived copies. All scans found zero hits for the 192 complete second turns, 24 values, eight role questions, and 12 long instruction fragments. The long terminal question and common greeting are intentional inherited controls excluded from the fragment novelty test.

The novelty scan rejected a draft containing `Where is my current home?`, which occurred 1,626 times in bare training IDs. The replacement question was confirmed fresh and frozen before any serving output. Wick preserves the rejected draft at `panel/novelty-rejected-v1`.

| Sealed or measured file relative to the Wick panel | SHA-256 |
|---|---|
| `frozen/freeze.sha256` | `3c1c08729f99752060240a845ce373d92e84cc355d3deb2aa6aae11f296bbf27` |
| `frozen/roles/reference.json` | `3b1216bf001449b960039f183bf9246ed426539d654a2da3a6b895aa8210609a` |
| `frozen/long/reference.json` | `4f6ae28323a2977680645082048ec6514c9529cfb83ddc1601c1099920a34068` |
| `frozen/regress/reference.json` | `e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce` |
| `frozen/novelty/train-scan.json` | `c123d257807c8c7d1c1bfda13006779761080efa5b626aca4156775f75bd2656` |
| `frozen/novelty/archive-census.txt` | `69bad57339e0c6bb61d0310cddc8556b75fc1dcf9d387a71d82b98034664f21f` |
| `frozen/grader-controls.json` | `9125810bf654502b00d5aef849df9d5308e6ca74f28380cb48a4dc07444e5247` |
| `grade-finite-controls/checks.sha256` | `afc8ce4020f865e149640885eb2f5b56282fd4a9fffd08ef2f91a7043870937b` |
| `anchor-roles/raw.sha256` | `479eec509ca9b0609d99c4447ae1587e63fbcfa7e953747be0897c80a42ac77f` |
| `anchor-long/raw.sha256` | `1c1b55a45433014389827b00e3b0815db8ba7a9a07aedbe2891a62082a33abc0` |
| `anchor-regress/raw.sha256` | `ae7bee797936761af676395dcb3c15f7c23a7f959dfa399556e9f0d008452976` |

The historical #4252 baseline reaches all 208 scripted second turns. It opens correctly for 64/64 job and 0/64 home inquiries on the new single-role panel. Its original-source entry is exact for 32/32 job inquiries in the acquisition-friendly block and 0/32 job inquiries in the paraphrase block. Exact replies remain 0/128 and complete distinct pairs remain 0/64.

On the 64 fresh long cases the historical client has the correct first job opening, connector address and original entry in every case. It stalls at the entry in 48, advances once and reverses in eight, and copies through the first job period in eight. The same-token block gives 24 stalls and eight correct first copies. The separate-word block gives 24 stalls and eight reversals. Complete long replies are 0/64 and complete distinct pairs 0/32. The anchor never falsely identifies a same-token source at the registered entry. The finite grader fixture covers that event independently by keeping all reply IDs exact and substituting only the address.

All 16 archived regression scripts replay exactly, with byte-identical inputs compared to the sealed predecessor scripts. All anchor rows pass plain versus traced comparison and fresh traced process replay. The grader controls exercise early, missing and extra EOS, a wrong stop reason, an unreached second turn, correct original copying through the period and a matching reply ID at the wrong physical address.
