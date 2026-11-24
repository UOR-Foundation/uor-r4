#!/usr/bin/env bash
set -euo pipefail
umask 077
p=$(realpath "${1:?supply the sealed Wick capture directory}")
q=$(realpath -m "${2:?supply a new output directory}")
mkdir "$q"
cp -r "$p/scripts" "$p/manifest.json" "$p/reference-final.json" "$q/"
cd "$q"
program="$p/owned-capture-target/release/release-successor-ordinary-capture"
"$program" "$q" capture > capture.stdout 2> exits.txt
"$program" "$q" verify > verify.stdout 2> verify.stderr
pieces=$(cut -c67- "$p/token-pieces.sha256")
(cd "$p" && sha256sum --strict --quiet -c token-pieces.sha256)
jq -ef "$p/original-openers.jq" --slurpfile pieces "$pieces" --slurpfile manifest manifest.json \
    --slurpfile references reference-with-history.json --slurpfile sources source-spans.json \
    --slurpfile conditions conditions.json blind-writer-input.json > original-openers.json
jq -ef "$p/post-home-boundary.jq" --slurpfile reference reference-with-history.json \
    --slurpfile openers original-openers.json blind-writer-input.json > post-home-boundary.json
jq -ef "$p/counterpart.jq" --slurpfile manifest manifest.json reference-with-history.json > counterpart-map.json
for mode in current opposite; do
    jq -ce -f "$p/witness-prompts.jq" --slurpfile pieces "$pieces" --arg mode "$mode" \
        blind-writer-input.json > "$mode-instruction-prompts.json"
done
rg '  (transcripts/|stderr/)' "$p/STOCK.sha256" > stock-replay.sha256
rg '  (conditions.json|source-spans.json|original-openers.json|post-home-boundary.json|counterpart-map.json|reference-with-history.json|matched-pairs.jsonl)$' \
    "$p/REFERENCES.sha256" > reference-replay.sha256
test "$(wc -l < stock-replay.sha256)" = 256
test "$(wc -l < reference-replay.sha256)" = 7
sha256sum --strict --quiet -c stock-replay.sha256 reference-replay.sha256 "$p/INPUT.sha256" "$p/WITNESSES.sha256"
echo "128 transcripts, 128 stderr streams, the blind packet, both witness prompt packets and all seven grading inputs matched the sealed capture digests." > stock-replay.check
