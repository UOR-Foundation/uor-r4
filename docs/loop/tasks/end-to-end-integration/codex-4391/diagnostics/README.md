# Frozen TRAIN opening gradient preflight

The Wick preflight evaluates both opening hinge policies on retained 4390 ordinary-client first-boundary scores. This is integer arithmetic on the 89 released QuAC TRAIN pairs. It runs no inference, backward pass, optimizer or fit. Frozen-score gain equality can change once the weights diverge, because each new hinge shuts off independently.

## Reproduce on Wick

Use Bash, jq and coreutils. Set `source_dir` to the Wick path containing this README and the adjacent filter under `codex-4391/diagnostics`. The grade and TRAIN inputs stay in Wick custody.

```bash
set -euo pipefail
umask 077
source_dir=$(realpath /path/to/codex-4391/diagnostics)
run=/mnt/plexpool/uor-r4-corpus/runs/codex-4390-paired-rank.a00BWXhJ
out=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4391-preflight.XXXXXXXX)
cd "$run"
sha256sum --strict -c "$source_dir/../evidence/preflight/inputs.sha256"
packet=private-custody/pack.9WKrASEC/packet
printf '%s  %s\n' 77c7d92417ce1da57de2ec2f48228732042a73dcd0f2d1c523a0f16b1b53af61 \
  "$packet/members.sha256" | sha256sum --strict -c -
(
    cd "$packet"
    awk '$2 == "./raw-ledgers/grade.sha256" || $2 == "./metadata/eval-go.json"' members.sha256 |
      sha256sum --strict -c -
)
(
    cd ordinary-parallel-grade/grade
    awk '$2 == "./frozen.pairs.json" || $2 == "./summary.json"' \
      "../../$packet/raw-ledgers/grade.sha256" | sha256sum --strict -c -
)
cmp eval-go.json "$packet/metadata/eval-go.json"
jq -e --slurpfile release eval-go.json --slurpfile projection project/projection.json '
  .schema == "uor-r4.4390-grade/1"
  and .parity.frozen.rows == 178
  and .by_arm.frozen.checkpoint_sha256 == $release[0].checkpoints.frozen
  and .projection_sha256 == $release[0].projection_sha256
  and $projection[0].tape_sha256 == "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072"
' ordinary-parallel-grade/grade/summary.json
jq -s 'map({id,pair,expected:[.expected[0]]})' inputs/train.jsonl > "$out/roster.json"
# The UORBFY04 header is 60 bytes. Read only its 4096 little-endian u16 permutation entries.
od -An -v -tu1 -j60 -N8192 inputs/checkpoint.uorbfy04 |
  jq -Rs '[scan("[0-9]+")|tonumber] as $b | [range(0;8192;2) | $b[.] + 256*$b[.+1]]' > "$out/slots.json"
jq -eS -f "$source_dir/preflight.jq" \
    --slurpfile roster "$out/roster.json" --slurpfile slots "$out/slots.json" \
    ordinary-parallel-grade/grade/frozen.pairs.json > "$out/summary.json"
cmp "$out/summary.json" "$source_dir/../evidence/preflight/summary.json"
```

## Observations

| Frozen-score assignment | Original | Exchanged |
| --- | ---: | ---: |
| Pairs with a changed gradient | 89/89 | 89/89 |
| Changed pairs without a verbatim prior answer | 88/88 | 88/88 |
| Changed weaker heads | 89 | 89 |
| Changed stronger heads | 0 | 0 |
| Changed gradient words | 178 | 178 |
| Weaker heads with both half-gain hinges active | 89 | 89 |
| Weaker heads where the 4390 rival was the partner | 8 | 7 |
| Weaker heads where the 4390 rival was the third competitor | 81 | 82 |
| Fine-head changes on the single same-cell pair | 1 | 1 |
| Coarse misses with a third site ahead of the target in native rank order | 172/172 | 171/171 |
| Coarse misses where the partner was the highest-ranked rival | 7 | 6 |
| Total positive gain across both heads, either policy | 9,895,936 | 9,895,936 |

Each frozen update kept its 4390 gain on each head. Only two rivalry words change on the weaker head, because the target keeps both active half-gains. Across these rows, the equal-weakness rule and the original-ID-zero fine mask were exercised by hand examples. The frozen permutation places original ID zero at slot 4095, and all archived target cells were below cell 63.
