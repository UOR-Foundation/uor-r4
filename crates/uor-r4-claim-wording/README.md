# uor-r4-claim-wording

The claim-wording gate: it rejects documentation and reports that assert a verified result, or equivalence between two
forms, without linking the record that shows it.

This is the Rust replacement for the retired `scripts/check_claim_wording.py` (owner rule D27). It
enforces the part of [formal_vocabulary.md](../../docs/formal_vocabulary.md) section 2 that can be
checked mechanically, so a page cannot assert verification or equivalence and leave the evidence unlinked.

## Run it

```sh
cargo run -q --locked -p uor-r4-claim-wording -- .
```

It is part of the contributor checks in [CONTRIBUTING.md](../../CONTRIBUTING.md) and of the docs
pull-request path. A pass means the wording rule holds; it does not mean the claims are true — that is
what the linked record is for.

## Where it sits

- The vocabulary it enforces: [formal_vocabulary.md](../../docs/formal_vocabulary.md).
- The writing rules for pages: [docs/STYLE.md](../../docs/STYLE.md).
- The charter's evidence clause: [CHARTER.md](../../CHARTER.md) §4.
