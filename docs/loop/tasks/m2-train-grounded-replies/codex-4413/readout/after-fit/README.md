# [codex] #73 after-fit readout handoff

This stage is host-only and gives no authorization. The fixed v2.1 fitter, the linear ordinary readout v2, and the single-source Rust grader remain unchanged.

## Compose the ordinary readout proposal

After the actual v2.1 fit completes and an independent reviewer authenticates its outputs, supply its trusted receipt manifest SHA, original TRAIN GO and detached FIT SHA, and a fresh direct child of Wick runs for the eventual readout.

    ./compose-readout-go.sh FIT_RUN FIT_RECEIPT_MANIFEST MANIFEST_SHA \
      FIT_GO GO_SHA FIT_FIT FIT_SHA ISSUER AUTHOR NEW_READOUT_DIR > FRESH_DRAFT_JSON

The fit receipt is a SHA-256 file manifest rooted at FIT_RUN. Paths may include a leading `./`. The receipt can be outside FIT_RUN and must include exact exit-code, archived authorization.go.json and authorization.fit.json, cross-arm.json, and the checkpoint.bin, steps.jsonl and summary.json for each of stock-unmasked, zero-redirection, omit-asked and omit-rival. No receipt from a partial fit is usable. When complete, the release custodian can write the canonical required subset to a new outside file using:

    source /mnt/plexpool/uor-r4-corpus/runs/private-73-after-fit-readout.heptP1dW/common.sh
    (cd "$FIT_RUN" && fit_names | while IFS= read -r member; do sha256sum -- "./$member" || exit; done) > "$FRESH_FIT_RECEIPT"
    sha256sum -- "$FRESH_FIT_RECEIPT"

Retain and independently verify the tracked fit output and the receipt digest. A caller-supplied checksum does not make the reviewer its issuer. Use no draft or placeholder for the actual input pins.

The composer checks the exact replay launcher and the existing physical K/V qualifier through the fitter's host-only release gate. It recomputes the stock/zero and treatment classifications from the authentic ledger and requires the byte-identical cross-arm output. It uses the existing readout eligibility gate, which admits scientifically valid inert or aliased branches descriptively and requires exact stock/zero equality. It copies the frozen parent pin, constructs four fit checkpoint and summary pins from the authenticated outputs and copies the exact #226 finite metadata, readout-stage digest, device binary and native tool pin. The generated JSON is always `decision:"PROPOSED-NOT-AUTHORIZED"`. The scientific scope appears on stderr; the draft remains plain JSON.

A future separate release reviewer must approve the real readout GO and sign a detached FIT after that exact GO exists. The fixed existing launch path is:

    /mnt/plexpool/uor-r4-corpus/runs/private-kv-linear-five-arm-v2.oXAmoa8Z/run-after-release.sh \
      READOUT_GO GO_SHA READOUT_FIT FIT_SHA 1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef

## Grade the fit's actual completed replay

    ./grade-after-replay.sh REPLAY_RUN SEALED_MEMBERS_SHA READOUT_GO GO_SHA READOUT_FIT FIT_SHA > FRESH_GRADE_JSON

Supply the actual completed replay's externally pinned member SHA and the final reviewed readout GO and FIT pins. The wrapper verifies membership identity, archived authorization, exact pinned tokenizer and grader build, and delegates all row, replay and outcome checks to the existing host-only single-source grader. It performs no recapture. Write to a fresh path outside the sealed replay.

The host controls verify authentic upstream binary/stage custody, paired fit classifications with planted records, and refusal of bad hashes, incomplete or unsafe file manifests, and unsealed runs. Syscall readback shows neither a CUDA library nor GPU lock was opened.
