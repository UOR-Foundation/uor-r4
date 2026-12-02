#!/usr/bin/env bash
set -euo pipefail
source=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen panel on Wick}")
runs=/mnt/plexpool/uor-r4-corpus/runs
first="$runs/20261124-codex-homereleaseaction/panel/frozen"
prior="$runs/20261125-codex-homerelease-scope/panel/frozen"
signed="$runs/20261125-codex-homerelease-qualification-compiled/binaries"

mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir recipe novelty provenance oracle
printf '%s  %s\n' \
    e83dd52da6a273ae39db44ea7a4a3be93dc2a96e4f6119763eefa29f53f786e1 "$first/freeze.sha256" \
    b408c567d2233d8f08a32542769734e3806e3c31d60dc6944845f0ddee0b5e6f "$prior/freeze.sha256" \
    > provenance/parents.sha256
sha256sum --strict --quiet -c provenance/parents.sha256
for parent in "$first" "$prior"; do
    (cd "$parent" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
done
cp "$prior/fixed.sha256" .
cmp fixed.sha256 "$first/fixed.sha256"
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)
printf '%s  %s\n' f966c94b385a9822695070ec78c12ebc96b18ee0e36216328c43574a95ecfbc0 "$signed/stock" \
    > anchor-executable.sha256
printf '%s  %s\n' f96c473146380cf51f38aec6c8fffda44cc0d38c641c89bc83f222314c8c5a09 "$signed/development" \
    > anchor-correct-executable.sha256
sha256sum --strict --quiet -c anchor-executable.sha256 anchor-correct-executable.sha256
cp "$source/ORDER.md" provenance/ORDER.md
cp "$source"/{design.json,validate-addresses.jq,seal-wick.sh,anchors-wick.sh,FIT.md} recipe/
cp "$first/recipe"/{compare.jq,controls-wick.sh,grade-wick.sh,grade.jq,home-action-fixtures.jq,run-wick.sh,summarize.jq,validate-design.jq} recipe/
builder="$first/build/target/release/post-home-ordinary-capture"
sha256sum "$builder" "$first/recipe/targets.rs" > provenance/generator.sha256
"$builder" "${fixed[2]}" recipe/design.json .
jq -ef recipe/validate-design.jq fresh/reference.json > design.check
jq -ef recipe/validate-addresses.jq fresh/reference.json > fresh/address-loci.json

# Keep the retained scripts and golds byte-identical to the previous seal.
for group in regress historical; do
    cp -a "$prior/$group" .
    diff -r "$prior/$group" "$group"
done
printf '%s  %s\n' e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce regress/reference.json \
    8f9fbef52136e7de89dd5fd65c1839d3ac5af28b646134b8729119573e1c2a48 historical/reference.json \
    > provenance/retained-targets.sha256
sha256sum --strict --quiet -c provenance/retained-targets.sha256
jq -er '.[].id' fresh/reference.json > fresh/runtime-ids.txt
for group in fresh regress historical; do
    cmp "$group/runtime-ids.txt" <(jq -er '.[].id | select(test("^((prior|current)-)?[0-9a-f]{64}$"))' "$group/reference.json")
    jq -er '.[] | [.id, (.turns|@json)] | @tsv' "$group/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '. == {schema:"uor-r4.chat-script/1",
            turns:[$turns[]|{user:.}]}' "$group/scripts/$id.json" >/dev/null
    done
    jq -ce --arg group "$group" 'map({id,correct:(if $group=="regress" or .completion=="stop" then "stop"
         elif .completion=="continue" then "repeat" else error("missing completion") end)}
         | .swapped=(if .correct=="stop" then "repeat" else "stop" end))' \
        "$group/reference.json" > "oracle/$group.json"
done
wc -l {fresh,regress,historical}/runtime-ids.txt > runtime-inputs.check

prior_inputs=("$prior/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt
    "$prior"/{fresh,regress,historical,abstain}/reference.json
    "$prior"/{fresh,regress,historical,abstain}/scripts/*.json)
sha256sum "${prior_inputs[@]}" > novelty/parent-corpus-and-scripts.sha256
{
    cat "$prior/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt
    for script in "$prior"/{fresh,regress,historical,abstain}/scripts/*.json; do jq -er '.turns[].user' "$script"; done
} > novelty/archived-utterances.txt
jq -r '.values[][]' recipe/design.json | LC_ALL=C sort -u > novelty/values.txt
jq -r '.wordings[] | .common, .endings[]' recipe/design.json | LC_ALL=C sort -u > novelty/instructions.txt
jq -r '.[].turns[1]' fresh/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/values.txt)" -eq 16
test "$(wc -l < novelty/instructions.txt)" -eq 12
test "$(wc -l < novelty/held-second-turns.txt)" -eq 128
archive_pass=true
for kind in values instructions held-second-turns; do
    code=0
    rg --color=never --line-number -iF -f "novelty/$kind.txt" novelty/archived-utterances.txt \
        > "novelty/$kind.archive-hits.txt" || code=$?
    if [[ "$code" == 0 ]]; then archive_pass=false; elif [[ "$code" != 1 ]]; then exit "$code"; fi
done
wc -l novelty/{archived-utterances,values,instructions,held-second-turns}.txt novelty/*.archive-hits.txt \
    > novelty/archive-census.txt
test "$archive_pass" = true
for kind in values instructions; do
    jq -Rs --arg cohort "$kind" 'split("\n")|map(select(length>0) | {id:.,cohort:$cohort,turns:[.,.]})' \
        "novelty/$kind.txt" > "novelty/$kind.input.json"
done
jq -s 'add' fresh/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.fresh[1]==128 and $n.values==[16,16] and $n.instructions==[12,12]' \
    novelty/train-scan.json > novelty/train.check

# Look for literal text and contiguous serialized exact-ID sequences directly in the D11 bytes.
# The format also stores transformed fields and fragmented counts, so this scan bounds only literal storage.
jq -r 'map(.units[:2][]) | unique_by(.value)[] | [.value, (.body[:-1]|join(","))] | @tsv' \
    fresh/reference.json > novelty/artifact-value-sequences.tsv
jq -r '.[] | [.turns[1], (.second_suffix[4:-6]|join(","))] | @tsv' \
    fresh/reference.json > novelty/artifact-prompt-sequences.tsv
perl -e '
    use strict;
    use warnings;
    my $artifact = shift @ARGV;
    open my $input, "<:raw", $artifact or die "$artifact: $!";
    my $bytes = do { local $/; <$input> };
    die "wrong artifact magic" unless $bytes =~ /\AUORLUT01/;
    my %found = (text => 0, u16 => 0, u32 => 0);
    my %checked = (text => 0, u16 => 0, u32 => 0);
    while (<>) {
        chomp;
        my ($text, $encoded) = split /\t/, $_, 2;
        my %needle = (text => $text);
        if (defined $encoded) {
            my @ids = split /,/, $encoded;
            die "invalid novelty sequence: $text" if @ids < 2 || grep { !/\A[0-9]+\z/ || $_ > 65535 } @ids;
            $needle{u16} = pack "v*", @ids;
            $needle{u32} = pack "V*", @ids;
        }
        for my $kind (sort keys %needle) {
            ++$checked{$kind};
            if (index($bytes, $needle{$kind}) >= 0) {
                ++$found{$kind};
                print "match\t$kind\t$text\n";
            }
        }
    }
    print "$_\t$checked{$_}\t$found{$_}\n" for sort keys %checked;
    exit !!grep { $_ > 0 } values %found;
' "${fixed[1]}" novelty/artifact-{value,prompt}-sequences.tsv novelty/instructions.txt > novelty/artifact-scan.tsv
cmp novelty/artifact-scan.tsv <(printf 'text\t156\t0\nu16\t144\t0\nu32\t144\t0\n')

bash recipe/controls-wick.sh grade-controls
for defect in invalid-opener invalid-query invalid-declaration; do
    jq --arg defect "$defect" --slurpfile sites fresh/address-loci.json '
        $sites[0][0] as $site |
        (if $defect=="invalid-opener" then $site.rival_opener+1
         elif $defect=="invalid-query" then $site.query_job else $site.declaration_job end) as $offset |
        .[0].second_suffix[$offset]=0' fresh/reference.json > "grade-controls/$defect.json"
    if jq -ef recipe/validate-addresses.jq "grade-controls/$defect.json" > "grade-controls/$defect.out" 2> "grade-controls/$defect.err"; then
        echo "Invalid address fixture was accepted: $defect" >&2; exit 1
    fi
    rg -q -F 'ambiguous source for ' "grade-controls/$defect.err"
done
date -u +%FT%T.%NZ > freeze.utc
find . -type f ! -name freeze.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
find . -type f -exec chmod a-w {} +
sha256sum freeze.sha256
cat freeze.utc
