def checked($condition; $message):
  if $condition then . else error($message) end;
def result($rank; $address):
  if ($rank.pair == $address.pair and $rank.side == $address.side and
      $rank.family == $address.bucket and $rank.fold == 8 and
      $rank.gold == $address.gold and $rank.tuples == ($address.tuples | length) and
      $rank.first_minimum < $rank.tuples) then
    { rank: $rank.rank, signed_margin: $rank.gap,
      gold_cost: $rank.gold_cost, rival_cost: $rank.rival_cost,
      status: (if $rank.gap > 0 then "strict" elif $rank.gap == 0 then "tie" else "loss" end),
      top_count: $rank.top_count,
      first_minimum: ($address.tuples[$rank.first_minimum] | map($address.points[.])),
      gold_point_aliases: $address.gold_point_aliases, exchange_alias: $address.exchange_alias }
  else
    error("GPU census did not reproduce exact reserved proposal ordinals")
  end;
def counts:
  reduce .[] as $row ({rows:0, strict:0, tie:0, loss:0, with_gold_point_alias:0, exchange_alias:0};
    .rows += 1 | .[$row.status] += 1 |
    .with_gold_point_alias += (if $row.gold_point_aliases > 0 then 1 else 0 end) |
    .exchange_alias += (if $row.exchange_alias then 1 else 0 end));
def pair_counts:
  reduce .[] as $pair ({pairs:0, legacy:0, alternate:0, gains:0, losses:0};
    .pairs += 1 |
    .legacy += (if $pair.legacy then 1 else 0 end) |
    .alternate += (if $pair.alternate then 1 else 0 end) |
    .gains += (if $pair.alternate and ($pair.legacy | not) then 1 else 0 end) |
    .losses += (if $pair.legacy and ($pair.alternate | not) then 1 else 0 end)) |
  .net = (.gains - .losses);
def pair:
  checked(length == 2 and (map(.admission) | sort) == ["defer","take"] and
          (map(.family)|unique|length) == 1 and (map(.stratum)|unique|length) == 1;
          "opposed address pair is malformed") |
  { pair: .[0].pair, admission_pair: .[0].admission_pair,
    family: .[0].family, stratum: .[0].stratum,
    legacy: all(.[]; .legacy.status == "strict"),
    alternate: all(.[]; .alternate.status == "strict") };
def arm_counts:
  { legacy: (map(.legacy)|counts), alternate: (map(.alternate)|counts) };

[range(256) as $index |
  $legacy_address[$index] as $a | $alternate_address[$index] as $b |
  checked(($a == ($b | .gold_point_aliases=$a.gold_point_aliases | .exchange_alias=$a.exchange_alias));
          "reserve replay address identity changed") |
  ($a | { id, pair, family, stratum, admission, admission_pair, governor_gaps, gold_addresses }) +
  { legacy: result($legacy[$index]; $a), alternate: result($alternate[$index]; $b) }
] as $rows |
($rows | group_by(.pair) | map(pair)) as $pairs |
checked(([$legacy_address,$alternate_address,$legacy,$alternate] | all(.[];length==256)) and
        (($pairs|length) == 128); "reserve census count changed") |
{
  endpoint_total: ($rows | arm_counts),
  endpoint_by_family: ($rows | group_by(.family) | map({family:.[0].family, results:arm_counts})),
  endpoint_by_polarity: ($rows | group_by(.admission) | map({admission:.[0].admission, results:arm_counts})),
  endpoint_by_distance: ($rows | group_by(.stratum) | map({stratum:.[0].stratum, results:arm_counts})),
  pair_total: ($pairs | pair_counts),
  pair_by_family: ($pairs | group_by(.family) | map({family:.[0].family, results:pair_counts})),
  pair_by_distance: ($pairs | group_by(.stratum) | map({stratum:.[0].stratum, results:pair_counts})),
  endpoints: $rows, pairs: $pairs
} |
.source_reserve_bar = (.pair_total.net >= 8 and (.pair_by_family | all(.[]; .results.net >= 0)))
