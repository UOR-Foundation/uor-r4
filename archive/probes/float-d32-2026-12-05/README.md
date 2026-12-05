# Two float probes moved out of the build (2026-12-05)

Both files are byte-identical to what was on main (renamed with a `.txt` suffix so they are not
compiled). They are measurement probes that use floating point, and they put the D32 float
ratchet (`scripts/no-discrete-float-baseline.json`) over its baseline: 12 sites in
`e_means_assignment_probe.rs` and 43 in `phase-ring-probe.rs`. The baseline was not raised.

| Moved file | Came from | Records |
|---|---|---|
| `e_means_assignment_probe.rs.txt` | `crates/uor-r4-discrete/tests/e_means_assignment_probe.rs` | `docs/loop/tasks/one-model-end-to-end/codex-31/REPORT.md` |
| `phase-ring-probe.rs.txt` | `docs/labs/one-model-end-to-end/instrument/src/bin/phase-ring-probe.rs` | `docs/loop/tasks/one-model-end-to-end/codex-29/REPORT.md` |

The results in those reports stand. To re-run one, an integer rewrite is the way back in; the
owning lab (Codex) does that rewrite. To restore the file as it was, move it back and drop the
`.txt` suffix (for the instrument crate, also restore its `[[bin]]` entry in `Cargo.toml`).
