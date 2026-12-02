#!/usr/bin/env bash
set -euo pipefail

w=$(realpath "${1:?new writer root}")
prior=$(realpath "${2:?sealed #4239 release writer}")
old=$(dirname "$prior")
runs=$(dirname "$old")
recipe=$(realpath "$(dirname "$0")")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
exe="$w/target/release/statement-release"
old_exe="$prior/target/release/statement-release"
capture="$old/capture/release"
archive="$old/results/release"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 changed-source.sha256 executables.sha256)
(cd "$prior/finite" && sha256sum -c --quiet finite.sha256)
(cd "$capture" && sha256sum -c --quiet packets.sha256)
(cd "$archive" && sha256sum -c --quiet raw.sha256)
mkdir "$w/finite"
cd "$w/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$exe" "$old_exe" "$prior/finite/finite.sha256" \
    "$capture/packets.sha256" "$archive/raw.sha256" > inputs.sha256

run() {
    local name=$1 binary=$2
    shift 2
    "$binary" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}

bl="$capture/blind.json"
sp="$capture/spans.json"
for pending in home job stop; do
    jq -c --arg pending "$pending" '.rows |= map({id, $pending})' "$bl" > "all-grant-$pending.json"
done
run all-prior "$old_exe" selected "$bl" "$sp" all-grant-home.json
jq -cn --slurpfile correct "$archive/correct.json" --slurpfile swapped "$archive/swapped.json" \
    --slurpfile grant "$capture/pending.json" '
    ($swapped[0].rows | INDEX(.id)) as $swap |
    ($grant[0].rows | INDEX(.id)) as $pending |
    {rows:[$correct[0].rows[] | if $pending[.id].pending=="home" then . else $swap[.id] end]}' \
    > all-archive.json
jq -Sc . all-prior.json | cmp - <(jq -Sc . all-archive.json)
run all-native "$exe" native "$bl" "$sp" all-grant-home.json
run all-job "$exe" controlled "$bl" "$sp" all-grant-home.json all-grant-job.json
run all-stop "$exe" controlled "$bl" "$sp" all-grant-home.json all-grant-stop.json
jq -c 'del(.rows[].passes[].post_home_receipt)' all-native.json | cmp - all-prior.json
jq -c 'del(.rows[].passes[].post_home_receipt)' all-job.json | cmp - all-prior.json
run native-replay "$exe" native "$bl" "$sp" all-grant-home.json
run job-replay "$exe" controlled "$bl" "$sp" all-grant-home.json all-grant-job.json
run stop-replay "$exe" controlled "$bl" "$sp" all-grant-home.json all-grant-stop.json
for arm in native job stop; do cmp "all-$arm.json" "$arm-replay.json"; done

jq -c '.rows |= map(select(.id=="job"))' "$prior/finite/old-blind.json" > blind.json
jq -c '.rows |= map(select(.id=="job"))' "$prior/finite/old-spans.json" > spans.json
for pending in home job stop; do
    jq -c --arg pending "$pending" '.rows |= map({id, $pending})' blind.json > "$pending.json"
done
run prior "$old_exe" selected blind.json spans.json home.json
jq -c '.rows |= map(select(.id=="job"))' "$prior/finite/old-selected-continue.json" | cmp - prior.json
run native "$exe" native blind.json spans.json home.json
run job-out "$exe" controlled blind.json spans.json home.json job.json
run stop-out "$exe" controlled blind.json spans.json home.json stop.json
run cap-18 "$exe" finite-cap blind.json spans.json home.json stop.json 18
run cap-19 "$exe" finite-cap blind.json spans.json home.json stop.json 19
jq -c 'del(.rows[].passes[].post_home_receipt)' native.json | cmp - prior.json
jq -c 'del(.rows[].passes[].post_home_receipt)' job-out.json | cmp - prior.json
jq -e '[.rows[].passes[].exhaustion_retry | select(. != null) | .limit] == [19]' cap-19.json > cap-budget.check
jq -c '(.rows[].passes[].exhaustion_retry | select(. != null) | .limit) = 48' cap-19.json |
    cmp - stop-out.json
jq -e '.rows[0] | .terminal=="cap" and (.passes|length)==2 and
    all(.passes[]; .post_home_receipt==null) and
    (.passes[-1].steps[-1] | [.index,.source,.emitted,.release_armed]==[17,13,16,true])' \
    cap-18.json > cap.check

# The retained ordinary reverse home-to-job path failed its first live continuation.
# Preserve its old raw output as a compatibility control, then exercise uniform HOME on it.
jq -c '.rows |= map(select(.id=="home"))' "$prior/finite/old-blind.json" > reverse-blind.json
jq -c '.rows |= map(select(.id=="home"))' "$prior/finite/old-spans.json" > reverse-spans.json
jq -c '.rows |= map(select(.id=="home"))' "$prior/finite/old-continue.json" > reverse-job.json
jq -c '.rows |= map({id,pending:"home"})' reverse-blind.json > reverse-home.json
jq -c '.rows |= map({id,pending:"stop"})' reverse-blind.json > reverse-stop.json
run reverse-prior "$old_exe" selected reverse-blind.json reverse-spans.json reverse-job.json
run reverse-current "$exe" selected reverse-blind.json reverse-spans.json reverse-job.json
cmp reverse-prior.json reverse-current.json
jq -c '.rows |= map(select(.id=="home"))' "$prior/finite/old-selected-continue.json" | cmp - reverse-current.json
run reverse-uniform-prior "$old_exe" selected reverse-blind.json reverse-spans.json reverse-home.json
run reverse-uniform-stop "$exe" controlled reverse-blind.json reverse-spans.json reverse-home.json reverse-stop.json
jq -c 'del(.rows[].passes[].post_home_receipt)' reverse-uniform-stop.json | cmp - reverse-uniform-prior.json
jq -e '.rows[0].role=="home" and all(.rows[0].passes[]; .post_home_receipt==null)' reverse-uniform-stop.json \
    > reverse.check

# The contract rejects a duplicated grant and a pending action outside its two-value enum.
jq -c '.rows += .rows' stop.json > duplicate.json
jq -c '.rows[0].pending="home"' stop.json > invalid-action.json
for grant in duplicate invalid-action; do
    if "$exe" "$d11" controlled blind.json spans.json home.json "$grant.json" > "$grant.out" 2> "$grant.err"; then
        exit 1
    fi
    test ! -s "$grant.out"
done
grep -F 'empty or duplicate case id' duplicate.err
grep -F 'expected `stop` or `job`' invalid-action.err

jq -e -s -f "$recipe/check-finite.jq" all-native.json all-job.json all-stop.json > matrix.check
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
