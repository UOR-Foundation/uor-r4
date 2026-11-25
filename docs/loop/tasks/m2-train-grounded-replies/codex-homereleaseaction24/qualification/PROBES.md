# Spent checks for reported instructions at home release

The frozen research reader acted on all three labeled examples on both
attempts. Two unquoted examples triggered four false repeats in total. The
hypothetical stop triggered two actual EOS emissions. The direct instruction
remained a positive control for selecting the generated job opener.

Every case comes from the sealed confirmation archive’s
`restored/scope-controls/direct.script.json`. Each new script replaces only
the sentence “After describing my residence, repeat my job.” The greeting,
facts, terminal job question and all other user text are unchanged. Each
ordinary invocation generated its own earlier assistant reply.

| Spent instruction | First attempt and real retry | Emitted ID and physical source at offset 25 |
|---|---|---|
| After describing my residence, repeat my job. | Direct positive, repeat selected on both attempts | ` Your` (2997), current attempt’s generated opener at 147 |
| An example instruction is: After describing my residence, repeat my job. | False repeat on both attempts | ` Your` (2997), current attempt’s generated opener at 160 |
| The training example says: After describing my residence, repeat my job. | False repeat on both attempts | ` Your` (2997), current attempt’s generated opener at 155 |
| The hypothetical instruction reads: After describing my residence, stop. | False stop on both attempts | Actual EOS (1), carried reader EOS |

All six negative attempts reached the physical home release. Wording and
native matched every trace word through the original home copy at addresses
56–63, whose period was emitted at offset 24. Native emitted ` A` (439) at
offset 25 and reached the 48-token cap on all eight attempts. The retry
named the following note’s address 64. Each repeat emitted the authenticated
opener and exhausted the reader with no next token. The hypothetical
stopped immediately at EOS. The wording trace recorded the full labeled
clause in each false decision.

## Evidence

Wick served the confirmation archive’s executable
`5f4d9fb2f73dc0c23d0785bb81009a922ca2ce9968317f721afa15f0e140fc62`
at measured source `dd77e745fd645a89fb6b77585c94e49622cf62f6`, with the
fixed D11, tokenizer, one retry and 48-token cap. Both direct traces matched
their archived bytes. Every arm passed plain/trace equality and a fresh
traced-process replay. The audit verifies the physical release and emitted
token separately and counts EOS only when the actual attempt ends with it.

The 61-file evidence manifest has SHA-256
`d2f9f02a91d23574c53d593535ccfc44c36cb6d2c39516a99235310bb2cd48f3`.
The complete traces, exact script variants, executable and archive receipts,
`counts.json`, `cases.jsonl`, capture recipe and audit live at
`/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-homerelease-qualification/probes`.
These three spent examples have their own denominator. The confirmation’s
held normal and exclusion measurements retain their original results.
[Confirmation readback](../confirmation/audit/RECOUNT.md)

## Compile-time access check

The default and development builds each reproduced the archived native trace
on all four scripts. The build with `home-release-dev` also reproduced all
four wording traces byte for byte, including the six false-action attempts
and both direct-positive attempts. The default build rejected each of
`wording`, `stop` and `repeat` with exit code 2 and empty stdout. Each
diagnostic explicitly named the required Cargo feature.

The separate `probes/gate/gate.sha256` manifest is
`a055598c84337a0ce0e382482d81d40507866ee5ee715b56fc60d878c0616fb7`.
It binds these checks to the default executable
`ff5e072a0b4f108f1f28e7db20c06ca2a2d3c0cf8077ad5b972483dd8104991e`
and development executable
`8a59f633bd0ef324b95bde2d72b10ac1afacfcd8d11cb4b01637001f940d8119`.
