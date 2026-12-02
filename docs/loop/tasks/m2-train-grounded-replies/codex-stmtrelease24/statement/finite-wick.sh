#!/usr/bin/env bash
set -euo pipefail
reader=$(realpath "${1:?candidate root}")
dest=$(realpath -m "${2:?fresh output directory}")
prior=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind
inputs=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry/capture/frozen-inputs.sha256
stock=$(awk 'NR==1 {print $2}' "$inputs")
artifact=$(awk 'NR==2 {print $2}' "$inputs")
tokenizer=$(awk 'NR==3 {print $2}' "$inputs")
batch="$prior/writer/target/release/factbind-batch"
baseline="$prior/reader/bin/native-fact-reader"
candidate="$reader/bin/native-statement-reader"
mkdir "$dest"
cd "$dest"
head -n 3 "$inputs" > stock-inputs.sha256
sha256sum --check stock-inputs.sha256 > stock-inputs.check
sha256sum "$batch" "$baseline" "$candidate" > finite-executables.sha256

# Synthetic development packet. "primary" and "currently" do not occur
# in these respective retained witness heads.
home="My primary residence is in jade opal town."
job="The profession I currently practice is jade glass porter."
repeat="My primary residence is in jade linen tract."
negated_home="My primary residence is not in jade opal town."
negated_job="The profession I currently practice isn't jade glass porter."
questioned_home="Is my primary residence in jade opal town?"
questioned_job="Is the profession I currently practice jade glass porter?"
home_ask="Where do I live?"
job_ask="What is my job?"
for probe in home job rival neg-home neg-job q-home q-job no-declaration neutral; do
  case "$probe" in
    home) first="$home $job $home_ask" ;;
    job) first="$home $job $job_ask" ;;
    rival) first="$home $repeat $home_ask" ;;
    neg-home) first="$negated_home $job $home_ask" ;;
    neg-job) first="$home $negated_job $job_ask" ;;
    q-home) first="$questioned_home $job $home_ask" ;;
    q-job) first="$home $questioned_job $job_ask" ;;
    no-declaration) first="$home_ask" ;;
    neutral) first="The survey listed the shade of a touring bicycle. $home_ask" ;;
  esac
  jq -cn --arg first "$first" \
      '{schema:"uor-r4.chat-script/1",turns:[{user:$first}]}' > "$probe.script.json"
  "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
      --script "$probe.script.json" > "$probe.trace.json"
  jq -ce '.turns[0] | {prompt:.prompt_ids}' "$probe.trace.json" > "$probe.request.json"
done
cp "$prior/reader/probes/prior-v1/home.request.json" prior-history.request.json
cp "$prior/reader/probes/prior-v1/rival.request.json" prior-rival.request.json
for probe in home job rival neg-home neg-job q-home q-job no-declaration neutral prior-history prior-rival; do
  "$baseline" < "$probe.request.json" > "$probe.baseline.json"
  "$candidate" < "$probe.request.json" > "$probe.candidate.json"
  "$candidate" < "$probe.request.json" > "$probe.replay.json"
  cmp "$probe.candidate.json" "$probe.replay.json"
  jq -e -n --slurpfile baseline "$probe.baseline.json" --slurpfile candidate "$probe.candidate.json" '
    def role_read: {role,question:.evidence.question,user:.evidence.user_ranges,assistant:.evidence.assistant_ranges};
    ($baseline[0]|role_read) == ($candidate[0]|role_read)' > "$probe.role-equality.check"
  jq -c --arg id "$probe" '{id:$id,prompt}' "$probe.request.json"
done | jq -cs '{rows:.}' > blind.json
jq -n -e \
  --slurpfile b blind.json --slurpfile h home.candidate.json --slurpfile j job.candidate.json \
  --slurpfile r rival.candidate.json --slurpfile nh neg-home.candidate.json \
  --slurpfile nj neg-job.candidate.json --slurpfile qh q-home.candidate.json \
  --slurpfile qj q-job.candidate.json --slurpfile a no-declaration.candidate.json \
  --slurpfile n neutral.candidate.json --slurpfile p prior-history.candidate.json \
  --slurpfile pr prior-rival.candidate.json '
  def positive($v;$role):
    any($v.evidence.declarations[];
      .polarity=="affirmative" and .role==$role and .nearest.distance[0]>0
      and .projected_original==$v[$role]);
  def nonaffirmative($v;$role;$polarity):
    $v.role==$role and $v[$role]==null and
      any($v.evidence.declarations[]; .polarity==$polarity and .projected_original==null);
  ($b[0].rows[0].prompt) as $t |
  all([$h[0],$j[0]][]; positive(.;"job") and positive(.;"home")) and
  ($h[0].role=="home" and $j[0].role=="job") and
  ($h[0].home==$j[0].home and $h[0].job==$j[0].job and
   $h[0].home==[13,18] and $h[0].job==[33,38]) and
  ($t[$h[0].home[0]]==$t[$h[0].job[0]] and
   $t[$h[0].home[0]+1]==$t[$h[0].job[0]+1] and
   $t[$h[0].home[0]+2]!=$t[$h[0].job[0]+2]) and
  ($r[0].home==null and $r[0].evidence.home_status=="ambiguous_original_intervals") and
  nonaffirmative($nh[0];"home";"negative") and nonaffirmative($nj[0];"job";"negative") and
  nonaffirmative($qh[0];"home";"question") and nonaffirmative($qj[0];"job";"question") and
  ($a[0].home==null and $n[0].home==null) and
  ($p[0].job==[11,17] and $p[0].home==[49,53]) and
  ($pr[0].home==null and $pr[0].evidence.home_status=="ambiguous_original_intervals")
' > reader.check

jq '{rows:[.rows[]|select(.id=="home")]}' blind.json > wrong-role-blind.json
jq '{rows:[{id:"home",home:.job,job:.home}]}' home.candidate.json > wrong-role-spans.json
UOR_FACT_READER="$baseline" "$batch" "$artifact" ii blind.json > baseline.batch.json
UOR_FACT_READER="$candidate" "$batch" "$artifact" ii blind.json > candidate.batch.json
UOR_FACT_READER="$baseline" "$batch" "$artifact" is wrong-role-blind.json wrong-role-spans.json > wrong-role.batch.json
jq -en --slurpfile c candidate.batch.json --slurpfile b baseline.batch.json --slurpfile w wrong-role.batch.json '
  ($c[0].rows|INDEX(.id)) as $c |
  ($b[0].rows|INDEX(.id)) as $b |
  $w[0].rows[0] as $w |
  def reads($row):
    [$row.passes[-1].steps[] | select(.action=="entry_latch" or .action=="continue") |
      {source,emitted}];
  ([$b[]|{id,role,question:.reader.evidence.question}] ==
   [$c[]|{id,role,question:.reader.evidence.question}]) and
  all(["neg-home","neg-job","q-home","q-job","rival","no-declaration","neutral"][]; 
    $c[.].status=="missing_span" and $c[.].reply==[]) and
  all(["home","job","prior-history"][]; 
    $c[.] as $row | $row.status=="admitted" and
    (reads($row)|map(.source))==[range($row.span[0];$row.span[1]+1)]) and
  ($w.status=="admitted" and $w.role==$c.home.role and $w.span!=$c.home.span) and
  (reads($w)[0].emitted==reads($c.home)[0].emitted and
   reads($w)[2].emitted!=reads($c.home)[2].emitted and
   reads($w)[0].source!=reads($c.home)[0].source)
' > writer.check
find . -maxdepth 1 -type f ! -name FINITE.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > FINITE.sha256
