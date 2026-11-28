# Restore the ordinary source and release study

The private packet occupies 7,900,057 bytes with SHA-256 `b963b6f632ab5b5f5b36dd2b04c6f4ce12e14432f01be86c96fc2bdfa7991541`. Wick keeps the sealed original at `/mnt/plexpool/uor-r4-corpus/runs/20261127-codex-ordinary-source/archive-v1/ordinary-source.tar.zst`. Its manifest binds the exact sealed prompts and independent truth, all raw ordinary and release traces, supplied-address controls, graders and outputs, command sources, compiled Linux tools, and the tokenizer. [Revision-pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/66da603a5010860abf9bb29acc637755872ea737/results/codex/ordinary-source-20261127/ordinary-source.tar.zst)

The large D11 dependencies remain in their frozen Wick locations. To reconstruct them, use the #4319 base writer, #4322 balanced reference, #4326 zero-residual reference, and #4327 row-wise and paired artifact recipes. The original and conditional [input pins](FIT.md) bind the complete artifacts, tokenizer and executables. [Base writer](../codex-4319/RESTORE.md) · [Balanced reference](../codex-4322/RESTORE.md) · [Zero residual](../codex-4326/RESTORE.md) · [Row-wise and paired residuals](../codex-4327/RESTORE.md) · [Conditional pins](release/FIT.md)

On Wick, set `UNIT` to this study's absolute source directory. Choose fresh absolute paths for `DOWNLOAD` and `REPLAY`, with `REPLAY` inside `$RUNS/20261127-codex-ordinary-source`.

```sh
RUNS=/mnt/plexpool/uor-r4-corpus/runs
revision=66da603a5010860abf9bb29acc637755872ea737
packet_path=results/codex/ordinary-source-20261127/ordinary-source.tar.zst
packet_sha=b963b6f632ab5b5f5b36dd2b04c6f4ce12e14432f01be86c96fc2bdfa7991541
hf download caseyallard/uor-r4-store "$packet_path" --repo-type dataset \
  --revision "$revision" --force-download --local-dir "$DOWNLOAD"
bash "$UNIT/controls/readback.sh" "$RUNS" "$REPLAY" "$DOWNLOAD/$packet_path" "$packet_sha"
(cd "$REPLAY" && sha256sum --strict -c readback.sha256)
```

The readback checks every extracted file, regenerates both panel tapes, regrades all 432 ordinary trace and uninstrumented pairs, and reopens the native artifact for all 48 supplied-address and occurrence controls. It regrades the complete 144-row conditional release comparison, including the post-hoc instruction-scope accounting. It also reruns a stratified subset through the actual text client and compares all recorded model fields after excluding the artifact pathname. The [ordinary](runtime/README.md) and [conditional](release/README.md) runners support new full-size captures.
