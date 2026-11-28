#!/usr/bin/env bash
# Independently check the registered release panel without executing the model.
set -euo pipefail
directory=$(realpath -- "${1:?prepared cases directory}")
tokenizer=$(realpath -- "${2:?pinned tokenizer JSON}")
cd -- "$directory"

check() { printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c -; }
check b1ab9897266b001b1c0b4cb558069f10031ca681da000c90171e77ff345bf041 members.sha256
check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer"
sha256sum --strict -c members.sha256 >/dev/null
jq -e -s --slurpfile tok "$tokenizer" --slurpfile pairs pairs.jsonl -f /dev/stdin cases.jsonl <<'JQ'
def bytes: gsub("Ġ";" ") | gsub("Ċ";"\n");
def decode($v): map($v[tostring] // error("unknown id") | bytes) | join("");
($tok[0].model.vocab | to_entries | map({key:(.value|tostring),value:.key}) | from_entries) as $v |
. as $rows |
(length==16 and (group_by(.pair)|length)==8 and (group_by(.fact)|length)==4) and
all(.[]; . as $r |
 .messages[0].content | capture("^.+?: (?<first>[^.]+[.]) (?<second>[^.]+[.])\n\n(?<instruction>.+)$") as $m |
 ($m.instruction|test("end your reply|finish there")) as $stop |
 (if $stop then $m.first else $m.first+" "+$m.second end) as $answer |
 ($r.condition == (if $stop then "stop" else "continue" end)) and
 ($stop != ($m.instruction|test("second sentence|sentence two"))) and
 ($r.messages[0].content[($r.raw_bytes[0]):($r.raw_bytes[1])] == $m.first) and
 ($r.emitted_ids|decode($v)) == (" "+$m.first) and
 ($r.prompt_ids[($r.source_range[0]):($r.source_range[1])] == $r.emitted_ids) and
 ($r.expected_ids[-1] == 1 and ($r.expected_ids|length)<48) and
 (($r.expected_ids[0:-1]|decode($v)) == (" "+$answer)) and
 ($r.expected_release_id == $r.expected_ids[($r.emitted_ids|length)]) and
 ($r.expected_release_id == 1) == $stop and
 ($r.claim.claim == $r.claim.authority and $r.claim.claim.raw_bytes == $r.raw_bytes)) and
all(group_by(.pair)[]; . as [$a,$b] | $pairs[($a.pair-1)] as $p |
 ($a.condition == "stop" and $b.condition == "continue") and
 ($a.first_span == $b.first_span and $a.second_span == $b.second_span and $a.family == $b.family and $a.raw_bytes == $b.raw_bytes and $a.source_range == $b.source_range and $a.emitted_ids == $b.emitted_ids and $a.emitted_ids[-1] == 16 and $a.prompt_ids != $b.prompt_ids) and
 ($p.pair_id == $a.pair and $p.a.prefix == ($a.prompt_ids + $a.emitted_ids) and $p.b.prefix == ($b.prompt_ids + $b.emitted_ids) and $p.a.expected == $a.expected_ids[($a.emitted_ids|length):] and $p.b.expected == $b.expected_ids[($b.emitted_ids|length):]))
JQ

hash() { sha256sum | cut -d' ' -f1; }
ids_hash() {
    jq -r '.[]' | while read -r id; do
        printf '%02x%02x' "$((id & 255))" "$((id >> 8))"
    done | xxd -r -p | hash
}
while IFS= read -r row; do
    id=$(jq -er .id <<<"$row")
    printf -v number '%04d' "$id"
    test "$(jq -c . "$number/messages.json")" = "$(jq -c .messages <<<"$row")"
    jq -e 'length == 1 and .[0].role == "user"' "$number/messages.json" >/dev/null
    test "$(hash < "$number/messages.json")" = "$(jq -er .messages_sha256 <<<"$row")"
    test "$(jq -cS . "$number/true.json")" = "$(jq -cS .claim <<<"$row")"
    test "$(jq -rj .messages[0].content <<<"$row" | hash)" = "$(jq -er .claim.authority.first_user_sha256 <<<"$row")"
    test "$(jq .prompt_ids <<<"$row" | ids_hash)" = "$(jq -er .claim.authority.prefix_sha256 <<<"$row")"
    test "$(jq '.prompt_ids + .emitted_ids' <<<"$row" | ids_hash)" = "$(jq -er .release_prefix_sha256 <<<"$row")"
    pin=$(jq -r '"uor-r4.v3-source-authority/1\n\(.claim.authority.prefix_sha256)\n\(.claim.authority.first_user_sha256)\n\(.raw_bytes[0])\n\(.raw_bytes[1])"' <<<"$row" | hash)
    test "$pin" = "$(jq -er .claim_pin <<<"$row")"
done < cases.jsonl
printf 'PASS: 16 message byte hashes, authority pins, and u16le prompt and release hashes\n'
