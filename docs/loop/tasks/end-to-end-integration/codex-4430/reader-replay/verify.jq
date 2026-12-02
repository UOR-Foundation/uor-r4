# jq -n --slurpfile primary observations.jsonl --slurpfile gate gate-observations.jsonl
#       --slurpfile actual reader.stdout.jsonl -f verify.jq
def grid: [range(8) as $p | range(2) as $a | range(2) as $r | range(2) as $s |
  "\($p)-0-\($a)-\($r)-\($s)"];
def check($ok; $msg): if $ok then . else error($msg) end;
def ordinary: .split=="dev" and (.id|split("-")[1])=="0";
def entry($n): type=="number" and .==floor and .>=0 and .<$n;
def projection: {source,source_ties,decoded,decode_ties,admitted,ordinary_first_id,prefix_sha256};
($primary|map(select(.event=="complete"))|map(.vocab)) as $eligible |
check(($eligible|length)==1 and ($eligible[0]|type)=="number" and $eligible[0]>0; "missing eligible vocabulary size") |
($primary|map(select(.event=="case" and ordinary))|sort_by(.id)) as $c |
($primary|map(select(.event=="read" and .encoder=="tapped" and ordinary))|sort_by(.id)) as $o |
($gate|map(select(.event=="read" and .scope=="familiar" and .encoder=="tapped"))|sort_by(.id)) as $g |
check(([$c,$o,$g]|all(.[];map(.id)==grid)) and ($actual|length)==64;
      "expected all 64 distinct familiar cases in each input") |
[range(64) as $i |
  $g[$i] as $r | $c[$i] as $p | $actual[$i] as $a |
  ($p.token_ids|length) as $n |
  check(($r.winner==null and $r.admitted==[] and $r.ties==0 and $r.decoded==null and $r.decode_ties==$eligible[0])
        or (($r.winner|entry($n)) and ($r.admitted|index($r.winner))!=null and $r.ties>0 and $r.decode_ties>0);
        "\($r.id): invalid gate receipt") |
  ({source:(if $r.ties!=1 then null else {step:$r.winner,token_id:$p.token_ids[$r.winner]} end),
    source_ties:$r.ties, decoded:$r.decoded, decode_ties:$r.decode_ties, admitted:($r.admitted|length),
    ordinary_first_id:$o[$i].read.ordinary_first_id,prefix_sha256:$p.prefix}) as $want |
  check(($a|projection)==$want;
        "\($r.id): mismatched fields \([$want|keys[] as $k|select($a[$k]!=$want[$k])|$k])") |
  {source_correct:($a.source_ties==1 and $a.source.step==$r.gold and $a.source.token_id==$r.value_id),
   decoder_correct:($a.decode_ties==1 and $a.decoded==$r.value_id),
   decoder_tied:($a.decode_ties>1)}] |
{split:"familiar DEV",encoder:"tapped",cases:length,exact_replays:length,
 compared:["prefix_sha256","source.step","source.token_id","source_ties","decoded","decode_ties","admitted","ordinary_first_id"],
 unique_correct_source:(map(select(.source_correct))|length),
 unique_correct_decoded_token:(map(select(.decoder_correct))|length),
 tied_decoder:(map(select(.decoder_tied))|length)}
