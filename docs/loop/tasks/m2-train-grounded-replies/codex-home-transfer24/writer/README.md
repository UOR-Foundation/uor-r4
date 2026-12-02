# Complete the fourth home sentence with the original address

[writer.patch](writer.patch) applies to the sealed #4247 third-job-action writer. It retains that writer's original three copies, the authenticated third-job release, the pending action read, selective exhaustion retry and 48-token cap. Every mode below takes the same six files. The STOP variants use the existing typed third-period EOS selection and leave the fourth-home receipt empty.

```sh
statement-release D11 fourth-home-native BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 fourth-home-entry BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 fourth-home-eos BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 fourth-home-both BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 fourth-home-decoy BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
```

Append `-stop` to any mode to select STOP at the verified third-job release. Run each action with the same packets and use the reference action only in the offline grader. The finite fixture supports `finite-` mode names and an additional cap of 1–47.

| Arm | Fourth value source | Controlled terminal read |
|---|---|---|
| Native | Ordinary lookup | Off |
| Entry | Original user home | Off |
| EOS | Ordinary lookup | On at the verified home period |
| Both | Original user home | On at the verified home period |
| Decoy | Original user job with the same first token | Eligible only at a verified home period |

The verified third-job read provides the initial boundary. Each of the actual emitted tokens of ` You live in` must match in sequence before the next step becomes eligible. A supplied address must pass the same original-user span validation used for the repeated job. The physical reader calls `job_relation::read_from` and resolves `Entry::Next` at the first address. Each continuation consumes the actual preceding emitted cursor and stays inside the selected interval. The selected source period arms release. The decoy keeps reading its original job span to its own period to test the wrong-source and wrong-period guards.

The EOS comparison reads the original **prompt** token at each original home address. Either the emitted address agrees, or the emission carries a null address. A null address therefore permits textual alignment, with physical exactness reported independently. Any contradictory address, token divergence, or period at the wrong offset makes the controlled EOS ineligible. When eligible, exactly one `Entry::Token` read resolves the artifact's EOS immediately after the actual period. Ordinary held/Ladder lookup still supplies the proposal and retry instrumentation even where a controlled read determines emission. No target reply or expected span length is loaded by the decoder. The provided original address bounds define the source interval.

## Receipts

`passes[].fourth_home_transfer_receipt` locates `opening_index`, `opener_matched`, and `entry_index`. `original_span` and `selected_span` are inclusive integer addresses. `span_steps` compares the observed token and address with the original prompt token and address at each output offset. `first_wrong_token` and `first_wrong_source` detect disagreements independently. `token_aligned_through_period` and `physical_through_period` describe the emitted original-home text and its backing. A known contradiction can reject an otherwise token-aligned span.

`period_index` marks the emitted period encountered while checking original home. `selected_period_index` marks the actual end of a selected physical read, including the job control. `terminal_step` reports the following decision, proposed native token/address, emitted token/address, and the encoded controlled EOS entry when applied. `verified_period`, `rejected_period`, and `wrong_period` distinguish a full eligible match, a period at the expected offset after divergence, and an early or missing period. The inherited raw steps, pass terminal and retry receipts account for early EOS, missing EOS at a cap, extra tokens and the returned pass. Raw step kind 14 records a controlled physical read and kind 15 records its eligible EOS read.

## Archived Wick checks

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261124-codex-hometransfer/writer"
prior="$runs/20261124-codex-thirdjobaction"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mkdir "$writer/independent"
bash "$writer/recipe/reconstruct-check-wick.sh" "$writer" "$writer/independent" "$prior"
```

The finite check compares all five STOP streams with the sealed predecessor, checks HOME native byte for byte after removing the observer, and checks the controlled and falsifying arms on all 32 archived home requests. The black partial collapse is a wrong-period control. The same-color job arm checks that equal first tokens are insufficient and that a physically read job period cannot authorize home EOS. Cap checks bracket the home opener, the source period and EOS. A corrupted authenticated third successor exercises retry and must leave the fourth gate unattempted. [Finite summary](finite-summary.json) · [Candidate identity](CANDIDATE.sha256)

The independent build matched the production source manifest and passed all 141 reader-runtime tests. Its executable has a distinct digest. All 53 finite JSON outputs, check results and stderr files matched byte for byte. [Independent reconstruction](RECONSTRUCTION.sha256)
