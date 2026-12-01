# [codex] Question-relative span keys and ordinary serving

The [client patch](client.patch) extends Wick's November 29 [span handoff](../../codex-span-handoff/README.md). The baseline attachment still elects an original start before resolving an end. The fitted option ranks all existing word-aligned spans against NoRead and uses the same exact original-ID cursor, endpoint release, and ordinary writer fallback. The selected source and copy events are visible in `p4_extract_interval` and `p4_steps`. With the fixed 32-ID capture cap and maximum eight-ID span, a source copy must emit exactly the selected prompt IDs and then ID 1 at the verified endpoint. Trace event `supplied_stop` is the incumbent cursor's internal name for its explicit verified-end stop.

The shared Rust operator tokenizes one ordinary protocol-2 user opening, aligns whole words within the visible passage and question, and enumerates the incumbent span addresses in ascending original start and end order. Word equality uses normalized whole spelling solely to establish shared anchors. Candidate slots describe span length, distinct shared-question coverage in its enclosing source segment, signed word offsets relative to a shared anchor, and distance to segment boundaries. The later banks use per-block Hamming distance between corresponding neighbor root coordinates from the fixed four-block original codebook. Words have no per-spelling trained coordinates. NoRead uses its reserved slot range and scores against every candidate.

The `UORP4QS1` bundle has 8 magic bytes, 32 bytes of compact baseline SHA-256, 8,192 bytes of signed little-endian native weights, and a 32-byte SHA-256 of the preceding bytes. The bound compact baseline covers all 4,096 original root tuples, alongside its own legacy end-reader state. [Native packer](../device/package.sh)

Wick stage `/mnt/plexpool/uor-r4-corpus/runs/private-question-span-client.FaOeNP8p` contains the pinned executable, source and 288/12/2 blinded keys. [Source manifest](SOURCE.sha256) · [Keys and binary](KEYS-AND-BINARY.sha256)

Run [restore.sh](restore.sh) on Wick to verify the 447-member prepatch closure, apply the four-file patch, verify the 449-member new closure, and reproduce the release binary. A fresh rebuild at `/mnt/plexpool/uor-r4-corpus/runs/private-question-span-client-restored.CYIozAZH` reproduced SHA-256 `0b9a76d9b1fd0fd1856f10f72bd38d1b2bce807c580f60af55dbfa1e368336b5`. The initial build exposed a Rust closure borrowing error and was repaired before feature export. The subsequent six [focused Rust tests](tests.log) passed, including distinct original spans containing the same visible answer, strict zero-score NoRead, exact signed values, and corrupted identity/checksum rejection.

Export the shared training keys from blindness-preserving JSONL with exactly `{case_id,text}` per row. Supplying weights adds scores and the native selection to the same wire. The feature path loads the authentic tokenizer and compact roots directly.

```sh
uor-chat --p4-question-span-features ROWS --tokenizer TOKENIZER \
  --p4-extract-interval GEOMETRY_END [--p4-question-span BUNDLE]
```

Run [capture-one.sh](capture-one.sh) on Wick with the messages file, learned attachment path and its released digest. Its raw output can be checked with `jq -e -f check-cursor.jq` before sealing the envelope. Validate the fixed artifact, tokenizer, and writer paths and digests once in the outer run scope.

The restored executable regenerated the device packet's train and finite-fixture keys byte for byte from the sealed blind text. It reopened a zero native attachment and returned zero for every fixture candidate and NoRead. All 14 frozen incumbent raw captures passed the cursor check. The zero readback manifest is `bc65711384e3fe408be6d0a121a5e6c7313405b24ca21f1dfcd8e35141c1634f` in Wick stage `private-question-span-client-finite.vjvZFlcM`.

After FIT and device execution, [replay.sh](replay.sh) reconstructs the original text rows in device order, losslessly packages the aligned, permuted and zero words, reopens them with the fresh binary, and checks every Rust score against the sealed device score tape for the train and finite-fixture splits.

The reopened aligned, permuted and zero tables matched CUDA on all 145,776 signed scores and all original keys, NoRead scores, and selected spans in the train and fixture batches. The full host suite passed 88 library and five CLI tests. The cursor independently refused five planted faults in emitted ID, source position, source ID, release cursor, and stop reason. These are checks of the mechanism and measurement instrument. Ordinary replay on the prospective questions is recorded separately. [Parity receipt](parity.json)
