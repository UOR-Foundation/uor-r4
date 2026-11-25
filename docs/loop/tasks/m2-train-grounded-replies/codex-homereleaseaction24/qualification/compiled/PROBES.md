# Probe readback after compile-time exclusion

The rebuilt default and development clients each matched all four archived
native traces byte for byte. The development client also matched all four
archived wording traces. These cover the direct positive on both attempts,
four false repeats, and two false EOS emissions. [Spent example probes](../PROBES.md)

The default client rejected `wording`, `stop` and `repeat` with exit code 2
and empty stdout. Each error named the `home-release-dev` Cargo feature as
the prerequisite.

| Artifact | SHA-256 |
|---|---|
| Stock executable | `f966c94b385a9822695070ec78c12ebc96b18ee0e36216328c43574a95ecfbc0` |
| Development executable | `f96c473146380cf51f38aec6c8fffda44cc0d38c641c89bc83f222314c8c5a09` |
| Mirrored source manifest | `c44cf0c2040332773b24402eb2ebaf4b22cd779d9267ebcf0842dc53e9b564b3` |
| Original probe manifest | `d2f9f02a91d23574c53d593535ccfc44c36cb6d2c39516a99235310bb2cd48f3` |
| New 37-file gate manifest | `c21edab699605d2954ff8adce5c75094200ddbf80ee7dee885be73b4b582a551` |

The readback used source `668c359e044af8c7dc4725e3b7a175773b758601` and completed
at 06:06:42 UTC on 25 November 2026. Wick retains it at
`/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-homerelease-qualification-compiled/probes/gate`.
The previous gate is preserved separately alongside the unchanged original
probe capture.
