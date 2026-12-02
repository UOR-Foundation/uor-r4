# Frozen ordinary capture and independent gold

Wick sealed the capture in `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-form-order/capture`. Ordinary execution ran from 05:01:37 to 05:06:49 UTC on 22 November 2026. All 384 rows reached the second prompt with their genuine first assistant reply through EOS. The stock client generated one distinct first assistant reply across the panel. There were 296 second replies ending at EOS and 88 ending at the 48-token cap.

The design has 64 matched groups of six rows. Within a group, the first user turn, assigned values, preceding instruction frame, and genuine assistant history match across the three question endings and both intents. Within an ending, only the stop or continue instruction varies. The ending comparison varies the final question clause, which shares the preceding instruction prefix with its matched peers. The slot-order intervention uses the same prompt in both arms. The full crossing has four frames, eight fresh value pairs, both assignment directions, both intents, and actual terminal word IDs 1541 for job, 2911 for present, and 960 for now. Each ending has 128 rows.

The independent reference executable assembled the EOS-terminated gold before capture. Stop references are 25–30 tokens, and continue references are 33–39 tokens. The prior comparison has 5,024 indexed rows with zero shared IDs, role values or complete turns. The frozen training stream has zero bare or leading-space token matches for the full turns and isolated values. A pinned `origin/main` text scan found zero matches.

All 384 job and home facts were verified through the physical period address against the captured roles and gold. The two ivory assignments yielded standalone separators on 48 observations per role. The capture preserves both the separator address and the first value address. There was at least one same-token rival outside the source span for every job and home entry, with a historical job rival for every home entry. The independent files retain terminal and source address fields, references and grading labels. The writer packet contains opaque IDs, live prompt and ordinary reply tokens, the two forms and the validated source starts.

The readback below uses the Wick directories. `PRESEAL.sha256` binds frozen inputs, planned scripts and independent references. `CAPTURE.sha256` binds transcripts, derived addressing evidence and the writer packet. The neighboring `audit/FIT.sha256` binds both manifests, the precise dispatch identities, the independent review and historical calibration.

| Wick file | SHA-256 |
|---|---|
| `capture/PRESEAL.sha256` | `1d83fccc0596044c4facac8fc4364e18892e5286e20a6f086535dd7046d05626` |
| `capture/CAPTURE.sha256` | `7899f4496aff0361522d98608bb1552ba65d97b0ae8583494be7a9f067b9b155` |
| `capture/home-writer-input.json` | `3470ccd78cef54698d41d799b5b0651f42221d9b0f72041c545ccc476d9910c0` |
| `capture/reference-final.json` | `cceac1b6a6364bfa6bd89f61f22534c6709bf45883e0a293d1ae64037214b2a7` |
| `audit/FIT.sha256` | `67e7d771ceb913de4fd6931dc5beee3c4cb28e8c17ad2463b31519ab5be0fe37` |
