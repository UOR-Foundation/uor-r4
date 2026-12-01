# [codex] Ordinary native source-conditioned writer

The narrow protocol-2 client accepts `--p4-source-writer FILE` with `--messages` and the bound tokenizer and P4 state. Both masked and exposed attachments run the same reader once. When the reader elects an original source, the client verifies the absolute current-user position, original ID, and occurrence ordinal, then computes the snapped carry through that token. Masking preserves the verified route and its trace. It passes the current lexical carry to the writer unchanged. Exposure transports the current carry by the verified source carry. NoSource and inconclusive elections both use the current carry. The writer elects from all original IDs 1 through 4,095 at every step, and the client feeds back the emitted ID. EOS is part of that same election.

The ordinary reply record retains the original prompt IDs, generated IDs and stop. With `--p1-trace`, each step includes the unadjusted P4 winner, actual input history length and last ID, and the reader decision, address, source carry, current and effective writer carries, sparse slots, Q48 score, and committed token. Neither the CLI nor the attachment takes source truth or a reply prefix.

The 66,160-byte bundle carries both native learned states and the mask as one bound payload. Offsets are zero-based and half-open.

| Bytes | Meaning |
|---:|---|
| 0–8 | `UORPW001` |
| 8–40 | Raw P4-state SHA-256 |
| 40–72 | Raw tokenizer SHA-256 |
| 72–73 | Masked `0`, exposed `1` |
| 73–80 | Reserved, all zero |
| 80–65,616 | 32,768 bank-major reader words as little-endian signed i16 |
| 65,616–66,128 | 256 lexical writer words as little-endian signed i16 |
| 66,128–66,160 | SHA-256 of the preceding bytes |

Run [restore.sh](restore.sh) to rebuild the pinned 4416 narrow closure, apply the five-file [client patch](p4-source-writer.patch), and overlay the two tracked shared [operator files](shared-operator.sha256) from the pinned revision. The script verifies all 441 [source files](source-closure.sha256).

Build from the verified directory on Wick using its pinned Cargo cache.

```sh
RUSTFLAGS="--remap-path-prefix=$PWD=/uor-r4-4418-src" cargo build --target-dir release-target --locked --offline --no-default-features -p uor-r4-integer --features p4-source-writer-client --release --bin uor-chat
```

The host checks exercise synthetic bundle round trips and corruption, exact original source verification, the neutral routes, preservation of the selected address under masking, and a writer-selected token distinct from both the source token and prior winner. No model, data or device was run to produce this receipt. [Source and binary identities](SOURCE-AND-BINARY.sha256)

Run [pack-zero.sh](pack-zero.sh) on Wick to reproduce the four zero-writer controls. Each reader comes from one exact aligned 4416 attachment. Within each seed, masked and exposed payloads have identical state and weight bytes and differ at the mode byte and checksum. Loading the packed payload reproduces every reader word and all 256 zero writer words. The prototype does not load model weights or prompt data. [Zero-writer identities](zero-bundles.json)

The [host packet adapter](writer_packet.rs) checks the exact three registered 4417 packet members and re-encodes every blind literal message with the ordinary protocol-2 tokenizer. The fit loader checks all 36 reply suffixes, with 18 licensed and 18 qualified references, 670 supervised original IDs and 36 terminal EOS IDs. It builds each eight-epoch order over the flattened causal reply targets, for 5,360 scheduled events per seed. The internal loader only accepts the eight blind inputs. Run [check-packet.sh](check-packet.sh) on Wick to rebuild the adapter, verify the pinned packet, and exercise its corruption controls. A fresh rebuild reproduced the check binary and aggregate byte for byte. [Host packet check](packet-check.json) · [Receipt](receipt.json)
