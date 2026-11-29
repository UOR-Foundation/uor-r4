# Conditional ordinary transfer on Wick

The registered [sheet](../SHEET.md) requires the final aligned joint artifact to solve at least two more complete TRAIN groups than each of frozen and exchanged joint. A completed TRAIN release must have a verified run seal, exit code zero, the original GO and FIT, and the five saved checkpoint identities joined to the grade and physical parity receipts. The pinned panel grader independently reproduces the complete TRAIN grade from the sealed ordinary captures. Its grade must match byte for byte before a transfer GO exists.

Stage these scripts in a private Wick directory and invoke the preparer with the authenticated TRAIN seal hash after TRAIN completes. The release and run paths are fresh direct children of the registered 4411 Wick directory. The preparer reads opaque held manifest and verification metadata. It derives the original payload hash from the pinned manifest and never opens the payload.

```sh
stage=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb
./prepare.sh TRAIN_SEAL_SHA "$stage/transfer-release-v1" "$stage/transfer-run-v1"
```

A separate non-author FIT reviews the exact resulting GO, TRAIN grade and origin, source code, held manifest, same-artifact controls, Wick device and once-only open. That reviewer supplies a signed receipt with these exact lines and its own SHA-256.

```text
GO SHA-256 <transfer GO>
SHEET SHA-256 <registered sheet>
TRAIN GRADE SHA-256 <completed TRAIN grade>
HELD MEMBERS SHA-256 <original held manifest>
Disposition: PASS for the 4411 ordinary transfer scoring.
```

```sh
"$stage/transfer-release-v1/dispatch.sh" "$stage/transfer-release-v1/GO.json" TRANSFER_GO_SHA TRANSFER_FIT TRANSFER_FIT_SHA
```

Dispatch validates the receipt, TRAIN status and immutable bindings, takes the shared Wick GPU lock, checks device identity and available storage, and records the once-only unseal claim before invoking the panel. The panel recomputes the conditional gate before it reads and authenticates the held payload. It builds a 50-article packet, verifies TRAIN overlap exclusions, and joins the packet to the saved checkpoint identities. A failed attempted opening stays recorded at `transfer-unseal.claim`; investigate from the retained evidence under the registered stop rule.

Each saved artifact sees the same 200 ordinary prompts once. The same pinned client generates freely with cap 32 and no truth input. The existing stock GPU instruments check the prefill routes, carry, shift and original IDs, and verify the ordinary self-fed token/stop traces. Every arm must pass both parity checks before the registered grader reports the two article-level paired decisions. Prompts, labels, raw traces and grades stay in the private Wick run, which seals all members including status files. Open-ended chat, reasoning, browser and count scoring have separate protocols.
