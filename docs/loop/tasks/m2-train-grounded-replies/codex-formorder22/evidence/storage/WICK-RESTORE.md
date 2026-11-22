# October 20 laptop backup on Wick

Wick preserves the original bytes of these three laptop backup tars from dataset revision `7e60f9da0bf63317956418e53492433fe598f556`.

| Tar | Exact bytes | SHA-256 |
| --- | ---: | --- |
| `harness-state.tar` | 2,854,848,512 | `21b10f21e0e830c12def9e2bfd3f0e9bcc7370f78c6b75e61951863e29a9a1b0` |
| `spiralcore-fbs-review.tar` | 1,859,174,400 | `ae6fdcd42fccee333af306762a728f8d9504f4677b4c860c750557c0abaa1bf0` |
| `uor-r4-local.tar` | 6,431,587,840 | `46b571813e629aea7835758d0da76d95023206aa3284dd5f16a4f5117931f97d` |

Maintainers with Wick access can verify and extract an original member as follows.

```sh
ssh wick
cd /mnt/plexpool/uor-r4-corpus/archives/hf-sweep2-20261122.9SoPHGx0
sha256sum --check SHA256SUMS
tar --warning=no-unknown-keyword -xf "payload/local-archive/2026-10-20/<name>.tar" -C "<existing destination>" '<member name>'
```

Look up the member name in `inventories/local-archive/2026-10-20/<name>.files.txt` on Wick or in the corresponding file list beside this index. The tars retain their original member names and macOS metadata. GNU tar on Wick extracts member contents while skipping unknown macOS extended attributes. Use a compatible tar implementation if restoring those attributes.

The Hub retains `repo-local-scratch.tar`, `home-loose.tar`, and the backup member lists.
