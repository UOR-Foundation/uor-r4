# Source-only recovery bundle for the prospective #73 finite sequential qualifier

The originating finite stage manifest is `7896617fd3e3d3e5ad5b1898003e9b34053357bf19efa2f54e3b0bde57894ba8`. Its member list and both predecessor manifests are preserved under pins/. The files here contain the exact finite Rust launcher and fixture, Git-to-historical and historical-to-sequential Rust observer patches, stock CUDA source, historical CUDA observer source, exact generator and generated-source diff, and the historical integer-opcode scanner and allowlist. There are no cubins, executables, vendored dependencies, checkpoint weights or corpora in this bundle.

## Restore and host-only build

Use Git commit `814b5012eee76def3496ff8a497fef5aa4d53c0e`. From any checkout that has that object, send its exact native V4 source blob to a new temporary file on Wick. Replace GIT_CHECKOUT and BUNDLE with the local Git checkout and restored bundle paths.

    git -C GIT_CHECKOUT show 814b5012eee76def3496ff8a497fef5aa4d53c0e:crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs | ssh wick 'umask 077; f=$(mktemp /tmp/kv-sequential-git-base.XXXXXXXX); cat >"$f"; printf "%s\n" "$f"'

The base blob SHA-256 is `889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e`. The checked-in stock CUDA also reads exactly from that commit at `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/butterfly_kernels_v4.cu`, SHA-256 `d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181`. The historical observer base differs from the Git native blob and is reconstructed via the supplied historical patch before the sequential hooks are applied. Its intermediate SHA-256 is `ced61cb865babc75742d1833f3399e3135021f298825eaa78570d9fbca8a895c`.

On Wick, execute the source restoration and host-only build with a fresh output directory that does not yet exist.

    ./restore-build.sh /tmp/kv-sequential-git-base.REPLACEME \
      /mnt/plexpool/uor-r4-corpus/runs/private-kv-sequential-finite.gJxe4don \
      /mnt/plexpool/uor-r4-corpus/runs/NEW-PRIVATE-BUILD

The dependency input is the exact original finite stage containing crates/, third_party/, and vendor/. Its dependency manifest SHA-256 is `87e1e8c992db1d85529a9cfe9223d5b38dd80ae25622de9c57be889e09de7d51`. The script verifies these dependencies, applies the two patches at zero fuzz, verifies the resulting closure, regenerates the exact sequential CUDA source, compiles and checks the SM89 cubin, and builds both locked offline Rust binaries. It runs only generator tests, host-only Rust tests, and the model-free dry run. Toolchain verified on Wick is rustc 1.93.1 (01f6ddf75), cargo 1.93.1 (083ac5135), and nvcc 13.1.115. The unchanged stock cubin, needed only by actual device qualification and the optional planted preflight, is the existing `/mnt/plexpool/uor-r4-corpus/runs/private-kv-omission-aot.VGc3lgec/stock.sm89.cubin`, SHA-256 `35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47`.

All referenced inputs were available from the local Git object and Wick stages during packaging. A standalone restore elsewhere still needs that Git object or matching blob, exact offline dependency closure, and the listed host toolchain. The source pack intentionally excludes the extant stock cubin and is not a promise that an unverified CUDA/compiler combination can reproduce it. The restored device executable and launcher at a new absolute path require fresh pins and a separate #73 GO/FIT. Restoration is not dispatch.
