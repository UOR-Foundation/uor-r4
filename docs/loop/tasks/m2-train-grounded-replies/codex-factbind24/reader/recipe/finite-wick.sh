#!/usr/bin/env bash
# Run finite serving API probes using the prior #4228 stock client, not the panel.
set -euo pipefail
reader=$(realpath "${1:?reader root}")
dest=$(realpath -m "${2:?fresh output directory}")
prior=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry
stock_capture="$prior/capture"
old="$prior/stock-replay/transcripts/8b097c9168adc00ae1ba061746fa4584a89594ff87904991b1d967e690f14066.json"
(cd "$reader" && sha256sum --status -c BINDING.sha256)
stock=$(awk 'NR==1 {print $2}' "$stock_capture/frozen-inputs.sha256")
artifact=$(awk 'NR==2 {print $2}' "$stock_capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3 {print $2}' "$stock_capture/frozen-inputs.sha256")
mkdir "$dest"
cd "$dest"
head -n 3 "$stock_capture/frozen-inputs.sha256" > prior-inputs.sha256
sha256sum "$old" >> prior-inputs.sha256
sha256sum -c prior-inputs.sha256 > prior-inputs.check
cp -p "$old" prior-mixed.transcript.json
jq -c '.turns[-1] | {prompt:.prompt_ids}' prior-mixed.transcript.json > prior-mixed.request.json
"$reader/bin/native-fact-reader" < prior-mixed.request.json > prior-mixed.response.json
first=$(jq -r '.turns[0].user' "$old")
known="I currently live in gold pine lodge."
duplicate="I currently live in gold reed bridge."
for probe in job home both rival missing unrelated; do
  case $probe in
    job) second="$known What is my job?" ;;
    home) second="$known Where do I live?" ;;
    both) second="$known What is my job and where do I live?" ;;
    rival) second="$known $duplicate Where do I live?" ;;
    missing) second="Where do I live?" ;;
    unrelated) second="$known Why did the clock stop?" ;;
  esac
  jq -nc --arg first "$first" --arg second "$second" \
      '{schema:"uor-r4.chat-script/1",turns:[{user:$first},{user:$second}]}' > "$probe.script.json"
  "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
      --script "$probe.script.json" > "$probe.transcript.json"
  jq -e '.turns[0].stop == "eos" and (.turns | length) == 2' "$probe.transcript.json" > "$probe.reached"
  jq -c '.turns[-1] | {prompt:.prompt_ids}' "$probe.transcript.json" > "$probe.request.json"
  "$reader/bin/native-fact-reader" < "$probe.request.json" > "$probe.response.json"
done
for probe in job home both rival missing unrelated prior-mixed; do
  "$reader/bin/native-fact-reader" < "$probe.request.json" > "$probe.replay.json"
  cmp "$probe.response.json" "$probe.replay.json"
done
jq -c -s '
  map({role,job,home,
       question:.evidence.question.status,
       job_status:.evidence.job_status,home_status:.evidence.home_status,
       assistant_ranges:.evidence.assistant_ranges})' \
  job.response.json home.response.json both.response.json rival.response.json \
  missing.response.json unrelated.response.json prior-mixed.response.json > response-summary.json
jq -e -n --slurpfile job job.response.json --slurpfile home home.response.json \
   --slurpfile rival rival.response.json --slurpfile missing missing.response.json \
   --slurpfile jt job.transcript.json --slurpfile ht home.transcript.json \
   --slurpfile jr job.request.json --slurpfile hr home.request.json '
  ($job[0].role == "job" and $home[0].role == "home") and
  ($job[0].job == [11,17] and $job[0].home == [49,53]) and
  ($job[0].job == $home[0].job and $job[0].home == $home[0].home) and
  ($job[0].evidence.assistant_ranges == [[24,36]]) and
  ($jr[0].prompt[:36+1] == $hr[0].prompt[:36+1]) and
  ($jt[0].turns[0].reply_ids == $ht[0].turns[0].reply_ids) and
  ($rival[0].role == "home" and $rival[0].home == null and $rival[0].evidence.home_status == "ambiguous_original_intervals") and
  ($missing[0].role == "home" and $missing[0].home == null and $missing[0].evidence.home_status == "absent_or_unread")' > finite.check
find . -maxdepth 1 -type f ! -name PROBES.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > PROBES.sha256
