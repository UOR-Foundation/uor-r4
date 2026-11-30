# [codex] Continue the native trunk from a pinned saved model

## What did not work

[codex] The batch-16,404 Relation parent still fails the recall, correction,
and composition serving examples from PR #243. This unit made no learning
updates. The initial preview also refused the archived config's independent
codebook pin. For a continuation the parent is the source of the complete
model state.

[codex] The archived parent and the rebuilt Wick trainer matched geometry,
ordinary PTX and ordinary cubin. Their full compiled source bindings differ.
The ordinary device restore requires the full binding, so this pairing cannot
be used for a fit. The comparison used build metadata without a CUDA context.

## What changed

[codex] `corpus-train --from-checkpoint PATH SHA256` starts a new corpus
schedule from a pinned parent and binds it into the new driver lineage. The
same parent pin is required when resuming that lineage. It retains token
identity, codebook coordinates, route indices, gate trits, positioning,
and the compiled-state identity. The new epoch and counters start at zero.
Existing CUDA device admission still checks source, AOT kernel, geometry,
and allocation before accepting a restored snapshot. A host-only
`corpus-preview-continuation` writes the proposed batch-zero checkpoint for
inspection without opening CUDA or authorizing training.

[codex] The driver checks the parent's typed snapshot hash at zero accepted
updates. JSON defaults can be written explicitly or omitted. A changed route
word is refused even with a recomputed storage digest. Older checkpoint JSON
still decodes and exports. Resume remains tied to its original driver source.

## Measurements

[codex] A host preview used the archived trained endpoint after 4,081 accepted
updates and an existing, tokenizer-matched corpus with 229,507 TRAIN targets
and 14,287 DEV targets. The new TRAIN digest differs from the original. The
input checkpoint was pinned by SHA-256
`caa5b8215fcbbc8ca6850dbbc6ca89028913653240b31c904cb1e31af9d7f1c4`.
The complete serialized model value matched after excluding only the epoch.
Parent and batch-zero D11 artifacts gave identical IDs, reply bytes, and
stops on all three serving histories. This checks the handoff at batch zero.

## Checks run at the head

[codex] The 12 focused host corpus tests passed, including a changed
checkpoint digest, a mismatched tokenizer with a valid file pin, and refusal
to restore the continuation under its original lineage. The native-space
contract check and eight harness rules passed. No model training or held
data was used.

## Skills used

[codex] Native-space-cycle guided the complete state handoff and exact
integer-artifact replay.

## Still open

[codex] Select a parent with the trainer's full compiled binding, recover the
archived build, or qualify a separate provenance migration before fitting the
archived parent. The corpus used for the metadata preview demonstrates format
admissibility. A fit also needs current physical replay, a registered corpus
mix, retained behavior controls, and an independently checked run sheet.

## Plain summary

[codex] The existing trainer can take a pinned starting model into a
different corpus without reseeding its learned geometry. Ordinary serving
reproduces the parent at the first checkpoint.
