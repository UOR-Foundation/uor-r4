#!/usr/bin/env bash
# [claude] claude-483 on Wick: claude-480's probe480 (the built binary, unchanged) on claude-483's five snapshots over
# claude-479's four spent sealed panels (1,024 rows), CPU, read-only. No training, no new panel.
# Instrument check first: the same binary re-run on claude-477 s5000 must give claude-480's s477.json and rows byte
# for byte. Each row's query wording comes from claude-479's row table (f0-vectors.json: panel, k, wording; the
# wordings are already committed by their panels' units). Every file's rows (claude-468 and claude-477 from
# claude-480's run, claude-483's from this one) are counted per wording and on the synonym job rows:
#   headline: wording contains "occupation" or "trade" and not "work"; lineofwork: contains "line of work".
# This is claude-482's probe/run.sh with five snapshots in place of three. Only wordings, counts and shas leave Wick.
# usage: run.sh RUN_DIR S25 S50 S100 S150 S200   (refuses an existing RUN_DIR)
set -Eeuo pipefail
RUN=$1; shift
[[ $# == 5 ]] || { echo "usage: run.sh RUN_DIR S25 S50 S100 S150 S200" >&2; exit 2; }
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
W=$HOME/work/claude
B=$W/c480/target/release/butterfly-v4
T=$W/c453/chat/tokenizer.json
S477=$W/c477/run1/kv-ptr-adv.uorbfy04
R480=$W/c480/run1
WROWS=$W/c479/run1/f0-vectors.json
G=5340   # claude-480's scale-matched gain for claude-477; the scaled arm is run but not read
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
for pair in "$B 7b6f15f919097e44" "$T a9fb13f70c69ffe5" "$S477 ef63baca40419e30" "$WROWS 85a190f5bb623b1e" \
            "$W/c479/run1/panels.json 0cd7ba72f8836d89" "$R480/s477.json 16021ba5871abc52" "$R480/s477-rows.json 5a0f18f85dfddabf" \
            "$R480/s468.json 34a086c3636bb5b9" "$R480/s468-rows.json a1257625e7d5d990"; do
  f=${pair% *}; want=${pair##* }
  [[ -n "$want" && "$(sha256sum "$f" | cut -c1-16)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
for f in "$@"; do [[ -f "$f" ]] || { echo "NO SNAPSHOT FILE: $f" >&2; exit 10; }; done

mkdir -p "$RUN"; cd "$RUN"
cp "$W/c479/run1/panels.json" panels.json
sha256sum "$B" "$HERE/run.sh" "$T" "$S477" "$WROWS" "$@" panels.json > inputs.sha256
echo "=== start $(date -u +%FT%TZ)"
# Two at a time (Wick is shared): the claude-477 re-run with s25, then s50 with s100, then s150 with s200.
probe() { "$B" probe480 --ckpt "$1" --tokenizer "$T" --panels panels.json --scaled-gain $G --out "$2.json" --rows "$2-rows.json" > "$2.log" 2>&1; }
probe "$S477" s477 & P1=$!; probe "$1" s483-s25 & P2=$!
wait $P1 || { echo "[s477] FAILED"; tail s477.log; exit 7; }
wait $P2 || { echo "[s25] FAILED"; tail s483-s25.log; exit 7; }
cmp -s s477.json "$R480/s477.json" || { echo "INSTRUMENT: THE claude-477 RE-RUN DIFFERS FROM claude-480's s477.json" >&2; exit 6; }
cmp -s s477-rows.json "$R480/s477-rows.json" || { echo "INSTRUMENT: THE claude-477 RE-RUN ROWS DIFFER FROM claude-480's" >&2; exit 6; }
echo "instrument: the claude-477 re-run equals claude-480's s477.json and rows byte for byte"
probe "$2" s483-s50 & P3=$!; probe "$3" s483-s100 & P4=$!
wait $P3 || { echo "[s50] FAILED"; tail s483-s50.log; exit 7; }
wait $P4 || { echo "[s100] FAILED"; tail s483-s100.log; exit 7; }
probe "$4" s483-s150 & P5=$!; probe "$5" s483-s200 & P6=$!
wait $P5 || { echo "[s150] FAILED"; tail s483-s150.log; exit 7; }
wait $P6 || { echo "[s200] FAILED"; tail s483-s200.log; exit 7; }
echo "=== done $(date -u +%FT%TZ)"

count() { # rows.json label
  jq --arg label "$2" --slurpfile w "$WROWS" '
    ($w[0] | map({key: "\(.panel)/\(.k)", value: .wording}) | from_entries) as $q
    | [.[] | select(.arm == "raw" and .part1 != null) | . + {wording: $q["\(.panel)/\(.k)"]}] as $r
    | if ([$r[] | select(.wording == null)] | length) > 0 then error("row without a wording") else . end
    | def right($s): (if $s == "job" then 1 else -1 end);
      def tally(rows): {rows: (rows | length),
        raw: ([rows[] | select(.part1.first.raw == right(.slot))] | length),
        rms: ([rows[] | select(.part1.first.rms == right(.slot))] | length),
        cos: ([rows[] | select(.part1.first.cos == right(.slot))] | length)};
    {file: $label,
     job_all: tally([$r[] | select(.slot == "job")]),
     home_all: tally([$r[] | select(.slot == "home")]),
     synonym_headline: tally([$r[] | select(.slot == "job" and (.wording | test("occupation|trade"; "i"))
                                            and (.wording | test("work"; "i") | not))]),
     synonym_lineofwork: tally([$r[] | select(.slot == "job" and (.wording | test("line of work"; "i")))]),
     job_wordings: ([$r[] | select(.slot == "job")] | group_by(.wording) | map({wording: .[0].wording} + tally(.))),
     rows_without_both_facts: ([.[] | select(.arm == "raw" and .part1 == null)] | length)}' "$1"
}
SN="s25 s50 s100 s150 s200"
cp "$R480/s468.json" s468.json   # for the cross-check below
count "$R480/s468-rows.json" claude-468-s5000 > count-s468.json
count s477-rows.json claude-477-s5000 > count-s477.json
for s in $SN; do count "s483-$s-rows.json" "claude-483-$s" > "count-s483-$s.json"; done
# Cross-check: the join counts every raw job and home row as probe480 itself did.
for A in s468 s477 $(for s in $SN; do echo "s483-$s"; done); do
  jq -e --slurpfile c "count-$A.json" '(.part1.job_asked.first_raw.right + .part1.job_failing.first_raw.right) == $c[0].job_all.raw
      and .part1.home_all.first_raw.right == $c[0].home_all.raw' "$A.json" > /dev/null \
    || { echo "[$A] THE JOIN COUNTS DIFFER FROM probe480'S" >&2; exit 9; }
done
jq -s '.' count-s468.json count-s477.json $(for s in $SN; do echo "count-s483-$s.json"; done) > alignment.json
jq -c '.[] | {file, job_all: .job_all.raw, home_all: .home_all.raw,
  headline: "\(.synonym_headline.raw)/\(.synonym_headline.rows)", headline_rms: .synonym_headline.rms,
  lineofwork: "\(.synonym_lineofwork.raw)/\(.synonym_lineofwork.rows)"}' alignment.json
for s in $SN; do jq -c --arg s $s '{s: $s, part2_raw: .part2.raw.total, part2_rms: .part2.rms.total}' "s483-$s.json"; done
sha256sum ./*.json > reports.sha256
echo "PROBE483_DONE $(date -u +%FT%TZ)"
