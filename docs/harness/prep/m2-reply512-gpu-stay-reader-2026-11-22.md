# Prep sheet: `m2-reply512` answered by the unit's development reader `68cacae1…`, trained and read on wick's 4090 (m2-train-grounded-replies, claude-443, 22 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). Casey asked for this sheet in chat: "Write the sheet for the GPU read".

## The question

The decision card of 22 Nov names reader `68cacae1…`, with its one-step joined kin table, the reader this unit trains from and reads ([DECISION.md](../../loop/tasks/m2-train-grounded-replies/claude-443/DECISION.md), section "The unit's development reader"). Its counts so far are notebook rows, not reads under a sheet, and the card lists a sheeted GPU read of `m2-reply512` as the first thing the reader needs before it could be M2's saved model. Does the reader written by the order-free TRAIN with `stay` on the 4090, read by the routed read with every reply id written by the CUDA read kernel on the 4090, give complete correct replies on the M2 development panel?

What this sheet does not claim, whatever the result:

- **No milestone number moves and M2's saved model does not change.** `headline.current` is 512 on reader A and stays 512; `secondary[0].current` stays 96; `base_artifact` stays reader A's D11 artifact. A PASS meets item 1 of the card's list for this reader and nothing else; items 2 to 5 stay open.
- **This panel was already read by this reader, many times, under no sheet.** Rows 44 to 60 of the notebook read it as the panel `dev`; the last read (run `runs/conj/trunkkey29`, binary v64) gave 512 of 512, no reply left unread, control 0 of 512. So the count is known before the run. The run registers the path; it discovers nothing.
- **It is not a blind test.** `m2-reply512` is a development panel in wording TRAIN is drawn from, and the read was built on it.
- **It says nothing about fresh transfer.** `m2-fresh256` and `m2-fresh256b` are spent and are not read. The fresh number 96 is readers A and B's and does not carry to this reader.
- **It does not test what the reader was adopted for.** The reader's gain over `5aa32190…` is on four panels with reworded job questions. On `m2-reply512` both readers give 512 of 512, and in the last read no prompt of this panel was read again routed. This sheet does not read the reworded panels.
- **The routed read is not all in the kernel.** Every reply id counted is one the read kernel wrote, but the frame, the placement of the kept questions and the route are chosen on the host from the kernel's replies, and the host reader runs beside the kernel as the parity reference.
- **The kin table is a second file, counted from the D87 corpus on a CPU.** `2c1c0f5c…` was counted on wick's host CPU from a slice of 268,433,031 of the corpus's 1.0096B tokens (notebook rows 48 to 52). It is loaded, not made, in this run, and is in no artifact. The run also reads the panel without it and reports the difference.
- **One TRAIN draw.** There is no second seed of this TRAIN stream and no kin table for one, so no spread across draws is measured.
- **No no-memory control.** The reader is memory and nothing else. The controls are the shifted-reference control and the one that zeroes the times-wrong counts, which was weak on this panel in the last read (2 of 512 prompts differ).
- **The trunk takes no part,** there is no D11 artifact of this reader, and the host still finds the reply runs and pair positions for TRAIN.

## Base artifact

No model file is loaded as a starting point: the reader is counted from its TRAIN stream on the GPU in this run. The pins:

| | Value |
|---|---|
| TRAIN tokens sha256 (`data/m2fmt-work/tokens.u16`) | `bb3fd1895bb1509b606b82f1393928a2427bcc3248051120fa39ef05d76530be` |
| TRAIN mask sha256 (`data/m2fmt-work/response_mask.u8`) | `9f9c8ed422ef190275b3a5a0483909f9e2fdf5e91aa4eebcc150645825a62da9` |
| Host file the GPU bytes must equal | `68cacae174640dd0d04a7616afbe1c14361455cb4c1ed09768b29841196b5ccd` |
| Kin table (`runs/kin/t9/stay-all1.uorkin`) | `2c1c0f5cce0ec8cfe3bd43690d5b1cb7412f7a14548b726b473e3e95a686a0ea` |

The host file is written in the run by `reader-save` with the update `free2,stay`; its sha256 must be the one above, which is the value of the finite kernel test of row 44 (binary v53). Choices: vocabulary 4096, window 192, reply limit 48, BOS 0, EOS 1, 8 slots, no suffix orders, no token codes, pair stand, open forms, `precise,across,free2,stay`.

Code: `conjunction-probe` as built on wick with `--features cuda` from the discrete crate's source at commit `6f7131ffa23917d11b25804eeb8dc7270056c00b`, saved as `runs/conj/bin/conjunction-probe-v64` (sha256 `dc8624bf353eaec37af9e65ac579854ee4a1f3cf01b4291b7f75c45f7b95c62a`). No build is made for this run. This binary has read the panel (rows 59, 60) and has not run TRAIN; the TRAIN kernels' hash is whatever the run prints, and the reader's bytes are held to the pin above. Read kernel cubin in the last read: `dc78f6ccab51f5b2e067b4a9f328a012433ef62aa7941e259124de7065669482`. Kernels: `reader_train.cu`, `reader_read.cu`, `reader_common.cuh`, compiled by nvcc in `build.rs` and admitted only with no floating-point instruction. The native-space items are in [NATIVE-SPACE.md](../../loop/tasks/m2-train-grounded-replies/claude-443/NATIVE-SPACE.md).

## Data split

- TRAIN: the 20,000 synthetic cases, seed 1, of the wording stream `data/m2fmt-work` (the stream of row 43, which tells the job in two further wordings), unchanged.
- Panel: `m2-reply512` as `m2-format` writes it, `data/m2fmt/panel.json`, sha256 `40e12f873873313bf3fe3bfb2bd25dade49a9040ed8ae11e481b61e7ec297f2e`: 512 prompts, each with the reference reply as token ids.
- The panel is not held out and has been read by this reader before: see the limits above. No sealed or fresh panel is read. Nothing of the D87 corpus is read in the run; the kin table counted from it is loaded.

## Steps

One script on wick, `runs/conj/gpustay-score.sh v64 gpuscore3` (sha256 `87e4501ce9c3bf82c5370aed2347c13fef5f59f5e9ae899d99c3f6d0c08b7655`; laptop copy `local/c443/r28/gpustay-score.sh`), in a new folder `runs/conj/gpuscore3/`. The script refuses an existing folder and stops before any step if the GPU has under 8,000 MiB free:

1. Write the sha256 of the binary, the TRAIN stream and mask, the kin table and the panel to `inputs.sha256`, compare them with this sheet's pins and print `PINS OK inputs` or `PIN DIFFERS inputs`.
2. `conjunction-probe reader-save TOKENS MASK stay-host.uorrdr 4096 192 48 0 1 8 - 1 - pair open precise,across,free2,stay` (the host's TRAIN); print `PINS OK host reader` or `PIN DIFFERS host reader`. Then `conjunction-probe reader-gpu-train TOKENS MASK stay-host.uorrdr 4096 192 48 0 1 8 stay.uorrdr stay-train.json free2,stay`. It trains on the GPU and exits with an error unless every form, held row, slot and pair row equals the host's and the saved bytes equal `stay-host.uorrdr`. A second GPU run is reported as `gpu_reader_bytes_are_the_same_on_a_second_run`; the command does not exit on it, so the PASS line asks for it by name.
3. The counted read: `conjunction-probe reader-gpu-routed stay.uorrdr data/m2fmt/panel.json 48 stay-routed.json kin:runs/kin/t9/stay-all1.uorkin`. It exits with an error unless `equal` is true. `gpu_count.exact` is the number of replies the kernel wrote that equal the reference id for id, EOS included.
4. Reported beside it, with no bar of their own: the same routed read without the table (`stay-routed-notable.json`), the count of prompts whose kernel replies differ between the two, and the read that is not routed, `conjunction-probe reader-gpu stay.uorrdr data/m2fmt/panel.json 48 stay-read.json`, which is the read reader A's count was registered on.
5. Write the sha256 of every report and reader file to `outputs.sha256`. Record the counts in the M2 notebook and the decision card.

## Bar (pre-registered)

- PASS: every input sha256 is the one pinned in this sheet (`PINS OK inputs`), the host TRAIN exits 0 and its file's sha256 is the one pinned (`PINS OK host reader`), the GPU TRAIN of step 2 exits 0 with `gpu_reader_bytes_are_the_file` and `gpu_reader_bytes_are_the_same_on_a_second_run` true, `copy_stays` true and `update` equal to `{"free":{"passes":2}}`, step 3 exits 0 with `equal` true, `reader_sha256` the pinned reader, `kin_sha256` the pinned table, `gpu_prompts_read` 512, and `gpu_count.exact` at or above 256 of 512, M2's registered development target.
- An input sha256 that differs from this sheet voids the run. The script goes on after a failed step, so a read of a reader whose step 2 did not exit 0 is not counted, whatever it prints.
- Control: `control_gpu_count_against_the_next_prompts_reference.exact` of step 3 must be under 26 of 512; otherwise the count does not depend on which prompt was asked and the result is void. This control is not a no-reader control. `control_prompts_differ_with_wrong_counts_zeroed` is reported; it was 2 in the last read and has no bar.
- Because the count is known to be 512, any `gpu_count.exact` under 512, any reply left unread, any prompt with no form or stopped at the ladder, or any difference from the host in step 3 is a finding to be explained before this read is cited for the reader, even where the bar is met.
- Step 4 has no bar. A read of step 4 that exits with an error or gives a count other than 512, or any prompt whose replies differ with and without the table, is reported as a finding and does not change the result of step 3.
- A command of step 2 or step 3 that exits with a parity error (the GPU-trained reader is not the host's, or the routed GPU read is not the routed host read) is Not PASS; it is a result, not an instrument stop, and is not run again under this sheet. Only a crash, a panic, a refused folder, the memory stop or another tooling fault is an instrument stop, which gives no count.
- The script's last line, the count of prompts whose replies differ with and without the table, is read only where both routed reads exit 0; with a report missing it prints a number that means nothing.

## Minimum test power

512 prompts; the bar is half of them. The panel is in-distribution and already read by this reader, so the run has no power to show anything about replies outside this wording, nothing about the reworded questions the reader was adopted for, and nothing not already seen in the unsheeted reads. Its power is against a regression of the path: a wrong binary, a changed input, a TRAIN that binary v64 writes differently from v53, a nondeterministic kernel. One TRAIN draw, so no power on spread.

## Cost

Under two minutes of the 4090: a host TRAIN of about 10 s, three GPU TRAINs of about 1.2 s of kernel time each inside one command, and three reads of 5 to 25 ms of kernel time each, about half a second each with the table loads. No money, no rental. GPU memory was not measured for this stream; the stream of the earlier sheet needed about 4 GB by the sizes of its tables, and the GPU is shared, so the run starts only with at least 8 GB free by `nvidia-smi`.

## Stop rule

One pass of steps 1 to 5. A stop from a tooling fault may be repaired and the whole script run again in a new folder (`gpuscore4`, …); every run and its outcome is recorded, and no run writes into an earlier run's folder. A change to the reader, to TRAIN, to the kin table or to the grading needs a new sheet.

What each outcome unlocks. PASS: the decision card records item 1 of its list as met for `68cacae1…` by a sheeted read; no field of `milestones.json` changes; the next unit is the card's item 2, a fresh panel in wording that is not this lab's, read once, with a no-memory control that trains. Not PASS: the difference is found with the finite kernel tests; `68cacae1…` stays the unit's development reader only if the fault is the instrument's, and the card is reopened if the fault is the reader's; the headline stays 512 on reader A, which this run does not touch.

Fitness read. Read 1 (fresh-context reader, not the author, same lab), which read the sheet and the script whole and checked the Bar's field names, the exit conditions and the argument order against `conjunction-probe.rs`: FIT WITH NOTES, no blocker. It found every field of the Bar in the source, the three `if !equal` exits as the sheet states them, the second-run field reported and not an exit, the script's commands and five pins in the sheet's order, and PASS decidable from printed lines alone. Its notes are written in above: a parity-error exit could have been called an instrument stop and run again, so the Bar now says it is Not PASS; the host TRAIN's exit is now named in the Bar; the last comparison line is read only where both routed reads exit 0; the 8 GB condition, which the script did not enforce, is now a stop in the script (its sha256 above is the script's after that change, which the reader did not see). Not checked by the reader: that `copy_stays` and `update` are in the `reader-gpu-train` report and that `update` prints as `{"free":{"passes":2}}` (the finite kernel test of row 44 printed both, `runs/conj/trunkkey12/m2ws-free.train.json`, read by the author); the script's hash and the wick copy; the binary's commit and the cubin hash; the notebook rows cited.

TEST FITNESS: FIT - read 1, a fresh-context reader that is not the author (same lab, claude), with notes and no blocker. No other lab has read this sheet.
