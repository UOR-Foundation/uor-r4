# Native deployment and exposure receipt

On Wick, run `verify-native.sh complete` before publishing a real TRAIN comparison. Archive the companion receipt with the aggregate, using the same native grade SHA-256 in both commands. The standalone comparator remains available for synthetic work and reports the nominal native byte envelope.

```sh
./verify-native.sh complete NATIVE_TRAIN_RUN TRAIN_GO TRAIN_FIT NATIVE_GRADE_SHA NATIVE_TRAIN_SEAL_SHA NEW_RECEIPT
```

Here `NATIVE_TRAIN_SEAL_SHA` authenticates the run's `SEALED` file. The complete check requires all five deployed artifacts and their original save and capture receipts. For each arm it measures file sizes, verifies the checkpoint and shared tokenizer hashes, and joins the ordinary manifest and captured reply hashes to the sealed grade and physical parity receipt. The four fitted step ledgers must match all 768 registered article updates and their supervised event counts in the fixed order. Every fitted arm must measure 20,928 supervised original IDs. The 3,072 EOS events per fitted arm are derived from the verified masks and schedule. The native base stage-3 SFT loss uses EOS multiplier 4. The 4411 native increment uses EOS multiplier 1, and the count increment uses one vote per supervised original ID.

`./verify-native.sh partial NATIVE_TRAIN_RUN TRAIN_GO TRAIN_FIT` reports available measurements while TRAIN is running. It identifies unfinished arms and carries no complete-grade authentication.
