#!/usr/bin/env bash
set -euo pipefail
capture=$(realpath "${1:?sealed capture dir}"); expected=${2:?members digest}
packet=$(realpath "${3:?sealed ordinary sample}"); sample_hash=${4:?sample digest}
[[ $expected =~ ^[0-9a-f]{64}$ && $sample_hash =~ ^[0-9a-f]{64}$ ]]
for pin in "$capture:$expected" "$packet:$sample_hash"; do
  (cd "${pin%:*}" && printf '%s  members.sha256\n' "${pin##*:}" | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
done
rows=$(mktemp); trap 'rm -f "$rows"' EXIT
for side in fit internal; do
  while IFS= read -r row; do
    id=$(jq -er '.id|select(test("^[0-9a-f]{64}$"))' <<< "$row")
    jq -en --arg side "$side" --argjson truth "$row" \
      --slurpfile o "$capture/$id.stdout.json" --slurpfile m "$capture/$id.input.json" \
      --slurpfile inputs "$packet/$side.input.jsonl" '
      $o[0] as $out | $out.generated_ids as $g | $truth.target_ids as $t |
      if ([$inputs[]|select(.id==$truth.id)|.messages] != $m) or ([$out.p4_steps[].token] != $g)
        or $out.artifact_sha256!="e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776"
        or $out.tokenizer_sha256!="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
        or (if $out.stop=="eos" then ($g[-1]!=1 or ($g|index(1))!=($g|length)-1)
            elif $out.stop=="max_tokens" then (($g|length)!=32 or ($g|index(1))!=null) else true end)
      then error("unmatched source, trace or stop") else . end |
      ([range(0; ([($g|length),($t|length)]|max))|select($g[.]!=$t[.])]|first) as $i |
      {id:$truth.id,split:$side,pair:$truth.pair,supported:$truth.supported,variant:$truth.variant,
       exact:($out.stop=="eos" and $g==$t),stop:$out.stop,emitted:($g|length),
       first_error:(if $i==null then null else {offset:$i,expected:$t[$i],emitted:$g[$i]} end)}' >> "$rows"
  done < "$packet/$side.truth.jsonl"
done
jq -se 'if length!=16 or (map(.id)|unique|length)!=16 then error("incomplete capture") else
 {rows:.,by_split:(group_by(.split)|map({split:.[0].split,rows:length,exact:(map(select(.exact))|length),
 natural_eos:(map(select(.stop=="eos"))|length),errors:(group_by(.first_error.offset)|map({offset:.[0].first_error.offset,rows:length})),
 articles_exact:(group_by(.pair)|map(select(length==4 and all(.[];.exact)))|length)}))} end' "$rows"
