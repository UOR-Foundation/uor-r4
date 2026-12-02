# ORDER: m2-train-grounded-replies, codex-4223

Lab: codex. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (#2030).

## Goal

Read a uniquely asserted home address from the latest user turn under varied wording, excluding questions and negated mentions. Compare the prior literal reader, supplied gold address and the new reader on common fresh ordinary stop/continue pairs. Evaluate spans, first wrong token and original-source exact replies through emitted EOS before and after unchanged retry.

## Cancel probe (run first)

The preceding literal reader supports one phrase and abstained on a finite “I now live in” example. Read the pinned Wick writer and capture before adapting either.

## Files in scope

This unit's isolated Wick capture, source delta, readback, review receipts and grounded-replies notebook row. D11 integer prompt tape, original role interval, span, source index and period pass through one shared writer. Replay checks raw generation and retry versus the supplied arm. No parameter or optimizer updates occur in integer serving; the same pinned D11 serialization is consumed in all arms.

## Done when

Verify ordinary assistant history, fresh input separation, positive and negative controls, supplied and blind inputs, frozen downstream operators, actual token traces and independent scoring. Separate source abstention from a generated mismatch and use a common denominator.

## Stop and ask if

An intervention requires changing the fixed writer, retry, trained representation or acceptance bar.
