# claude-508 closing evidence (coordinator relay 09:13Z, 6 Dec 2026)

Everything here is small text or JSON. Models, snapshots, reports, logs and tapes are kept on Wick under
`/mnt/plexpool/uor-r4-archive/c508/` (`runs/` 1.1 G for the four runs, `tapes/` 5 x 86,459,336 B).

- `run-fields.jsonl`, `train-tokens-per-sec.txt`: per-run stage plan, tokens, free-run and M2 counts, init hashes, train tok/s
  (four claude-508 runs and claude-505 sk16 of seeds 20261205 and 20261206).
- `nonzero-table-rows.txt`: non-zero context-row table rows and entries per block (saturated; not a usage measure).
- `../scoring-closing/`: pod-CPU scale / v4 / tally JSONs, logs and status files for all claude-508 models (the 20261206 and
  S results are new here); `tape-sha256-all.txt`: sha256 of the five tapes on Wick.
- `s-vs-x/`: S (s20261128-state) tally paired against the X tape of the same seed (S minus X).
- `u2/`: `claude506-u2 bins` with X seed 20261128 as model masses, slice S250, table S250-kn2.
- `replies/`: eight dev conversations (codex-4427 `conversations.jsonl`), greedy, cap 48, `uor-chat --butterfly-v4`.
- `bench/`: `bench-cpu` on Wick core 12 with the claude-508 head binary: X seed 20261128 1,078 and 1,069 tok/s, sk16 seed 20261206
  1,084 and 1,104 tok/s; the machine is loaded, claude-505 measured 2,185 on core 28 for the same sk16 file.
- `c505-controls/`: claude-505 sk16 and throwaway sk64 tally JSONs, bench JSONs, picked k, sha256 of tapes and models.
- `x128-wick-rescore-*`: Wick re-score of the seed-20261128 tape; tape sha256 equals the pod tape (7591f798...).
- `config-hash.txt`: the PROTOCOL section 3 config hash for the four runs and two `sk16` controls (all equal).
- `c505-controls/bet3-interim-note-20261206T1059Z.txt`: the interim `sk64` values, as received.
