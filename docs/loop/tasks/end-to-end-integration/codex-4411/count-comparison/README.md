# Compare the graded native and count replies

This tool joins the existing 4411 ordinary grades to the same sealed prompt projection and truth. It pairs frozen with frozen count, write/query/joint with aligned count, and exchanged with exchanged count. It checks arm, article, version, slot, original target IDs, decoded exactness and stop semantics. The output has aggregate reply and article discordances, first-error position histograms and movement from count to native. No prompt text or emitted token sequence is exported.

```sh
cargo build --locked --offline --release --manifest-path count-comparison/Cargo.toml
v4-4411-count-comparison train TOKENIZER PACKET MEMBERS_SHA NATIVE_GRADE NATIVE_SHA COUNT_GRADE COUNT_SHA NEW_REPORT
v4-4411-count-comparison transfer TOKENIZER PACKET MEMBERS_SHA NATIVE_GRADE NATIVE_SHA COUNT_GRADE COUNT_SHA NEW_REPORT NATIVE_TRAIN_GRADE TRAIN_SHA NATIVE_TRANSFER_SEAL_SHA
```

Supply the expected grade and packet digests from authenticated run receipts. Transfer additionally checks the prior native TRAIN decision, its identity in the held truth, the completed native transfer seal and the native held score. The held comparison can describe either a positive or a negative native held outcome. Training and held access continue to follow the existing release procedures.

[codex] Count byte sizes come from the authenticated count grade. The comparator uses the native byte and exposure targets from the count sheet. For any measured comparison, publish the companion receipt that verifies deployed native bytes and the actual fit ledger against the same grade. The historical native stage-3 loss gave EOS fourfold weight. The 4411 increment charges EOS once in both systems. [Count sheet](../count/SHEET.md) · [Native receipt](NATIVE-RECEIPT.md)

[codex] The retained-order readback uses the already captured ordinary count winner and its effective suffix depth at the opening and the changed year's first different digit. It checks whether both informed lookups fell back to an identical retained key, two distinct keys elected the same ID, or generation had already left the common reference prefix. The 19 identical-terminal-64 edits and five edits visible at the opening are reported separately. A previously visible edit can leave the window during generation. No teacher-forced lookup is added. The control covers all eight election outcomes and refuses different winners for the same retained key. On the actual 24-article roster with a planted constant predictor it recovered 19 identical 64-token suffixes, five shared retained keys, and all 24 prior-prefix failures. [Readback](retained-orders.jq)
