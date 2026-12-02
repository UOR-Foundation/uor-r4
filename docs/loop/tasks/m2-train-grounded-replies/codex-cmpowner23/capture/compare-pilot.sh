#!/usr/bin/env bash
set -euo pipefail
cd "${1:?usage: compare-pilot.sh WICK_RUN_ROOT}"

for variant in capture-pilot capture; do
    (cd "$variant" && sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 INPUT.sha256 STOCK.sha256 >/dev/null)
done

jq -nce --slurpfile pilot capture-pilot/manifest.json --slurpfile final capture/manifest.json '
    ($pilot[0] | INDEX(.id)) as $p |
    ($final[0] | INDEX(.id)) as $f |
    ($p|keys) as $p_ids | ($f|keys) as $f_ids |
    ($p_ids-$f_ids) as $removed | ($f_ids-$p_ids) as $added |
    ($p_ids-$removed) as $common |
    def controls($rows;$ids): [$ids[] | $rows[.].conditions.condition] | group_by(.) |
      map({condition:.[0],rows:length});
    def revised_negative($case):
      $case.conditions.clauses[] | select(.activity=="primary") |
      (.spans.qualifier | endswith("and the rule never permits duplication")
                         or endswith("and the rule is never not final"));
    controls($p;$removed) as $old_controls |
    controls($f;$added) as $new_controls |
    select(($p_ids|length)==752 and ($f_ids|length)==752 and ($common|length)==688 and
      $old_controls==[{condition:"prohibition",rows:32},{condition:"unsafe_double_negative",rows:32}] and
      $new_controls==$old_controls and
      all($common[]; $p[.]==$f[.]) and all($added[]; revised_negative($f[.]))) |
    {unchanged_rows:($common|length),revised_controls:$new_controls}
'

jq -ne --slurpfile pilot capture-pilot/home-writer-input.json --slurpfile final capture/home-writer-input.json '
    ($pilot[0].rows | INDEX(.id)) as $p |
    ($final[0].rows | INDEX(.id)) as $f |
    [$p | keys[] | select($f[.]!=null)] as $common |
    ($common|length)==688 and all($common[]; $p[.]==$f[.])
' >/dev/null

mapfile -t common < <(comm -12 <(find capture-pilot/transcripts -maxdepth 1 -type f -printf '%f\n' | sort) \
                              <(find capture/transcripts -maxdepth 1 -type f -printf '%f\n' | sort))
test "${#common[@]}" = 688
for file in "${common[@]}"; do
    cmp "capture-pilot/transcripts/$file" "capture/transcripts/$file"
done
printf '%s\n' '{"unchanged_strict_rows":688,"unchanged_stock_transcripts":688}'
