# jq -n --slurpfile pairs PAIRS --slurpfile provenance PROVENANCE
#       --slurpfile gold TRAIN_TAPE --slurpfile stock STOCK_OR_EMPTY -f grade.jq GPU_ROWS
def check($ok; $why): if $ok then . else error($why) end;
def int: type == "number" and floor == .;
def id: int and . >= 0 and . < 4096;
def signed: int and . >= -2147483648 and . <= 2147483647;
def index_rows($rows; $key):
  reduce $rows[] as $row ({}; ($row[$key] | tostring) as $k
    | check(($row[$key] | int) and (has($k) | not); "invalid/duplicate input key " + $k)
    | .[$k] = $row);
def state_ok($n; $dim; $layers):
  (.tokens_seen == $n)
  and (.carry | type == "array" and length == $layers
    and all(.[]; type == "array" and length == $dim and all(.[]; signed)))
  and (.shift_hist | type == "array" and length == $layers
    and all(.[]; type == "array" and length == (3 * $dim) and all(.[]; signed)));
def stop($id): if $id == 1 then "eos" elif $id == 0 then "invalid_bos" else "cap" end;
def election($inputs; $expected; $donor; $before; $shape):
  . as $arm | $arm.first.greedy_token as $id
  | check(($id | id) and .emitted == [$id]; "invalid native election/count")
  | check(has("eos_token") and .stop_reason == stop($id) and .hit_eos == ($id == 1)
      and .eos_token == (if $id == 1 then 1 else null end); "wrong native EOS ID/stop")
  | check(.own.token == $expected and .other.token == $donor; "diagnostic target identity mismatch")
  | check(.before == $before
      and (.before | state_ok(($inputs | length) - 1; $shape.dim; $shape.layers))
      and (.after | state_ok(($inputs | length); $shape.dim; $shape.layers)); "native state/count mismatch")
  | check((.first.greedy_coarse | int and . >= 0 and . < 64)
      and (.first.greedy_fine | int and . >= 0 and . < 64)
      and (.first.coarse_scores | type == "array" and length == 64 and all(.[]; signed))
      and (.first.hidden_q15 | type == "array" and length == $shape.dim and all(.[]; signed))
      and (.first.pkm_slots | type == "array" and length == $shape.layers
        and all(.[]; type == "array" and length == 4 and all(.[]; int and . >= 0)))
      and (.greedy_fine_score_q15 | signed); "invalid native trace shape")
  | {id:$id, stop:stop($id), before, after, first, greedy_fine_score_q15};
def mismatch($emitted; $target):
  ([range(0; ($emitted | length)) as $i | select($emitted[$i] != $target[$i]) | $i] | first // null);
def elect_counts($record):
  .total += 1 | .[$record.stop] += 1;
def counter: {total:0,eos:0,cap:0,invalid_bos:0};
def validate_target:
  type == "array" and length > 0 and .[-1] == 1
    and all(.[:-1][]; id and . > 1);

index_rows($pairs; "pair_id") as $frozen
| index_rows($provenance; "id") as $prov
| index_rows($gold; "id") as $original
| index_rows($stock; "id") as $baseline
| check(($frozen | length) > 0 and ($prov | keys) == ($original | keys)
    and (($baseline | length) == 0 or ($baseline | keys) == ($original | keys)); "input roster mismatch")
| check(([$provenance[] | select(.control != null) | .id | tostring] | sort) == ($frozen | keys);
    "pair roster differs from eligible provenance")
| reduce inputs as $row (
    {seen:{}, releases:counter, genuine_continuations:counter, diagnostic_shams:counter, continuation_histories:{},
     true_stop_exact:0, genuine_pairs:0, genuine_pair_stop_exact:0, genuine_pair_both:0,
     continuation_first_match:0, no_bos:true, shape:null, verdicts:[]};
    ($row.pair_id | tostring) as $k
    | check(($row.pair_id | int) and ($frozen | has($k)) and (.seen | has($k) | not); "unknown or duplicate GPU pair " + $k)
    | $frozen[$k] as $p | $prov[$k] as $v | $original[$k] as $g
    | check($row.a.row == $p.a and $row.b.row == $p.b; "GPU input differs from frozen pair " + $k)
    | check($v.pair == $g.pair and $v.side == $g.side and ($g.expected | validate_target)
        and ($g.prefix | type == "array" and length > 0 and all(.[]; id))
        and $v.causal_length == ($g.prefix | length)
        and ($v.emitted_ids | type == "array" and length > 0 and all(.[]; id and . > 1))
        and $p.a.prefix == ($g.prefix + $v.emitted_ids) and $g.expected == ($v.emitted_ids + [1])
        and $p.a.expected == [1] and ($p.b.expected | validate_target)
        and $p.a.prefix[-1] == $p.b.prefix[-1]
        and $p.b.expected[0] > 1 and $v.control.next_id == $p.b.expected[0]
        and $v.release_prefix_length == ($p.a.prefix | length)
        and $v.control.prefix_length == ($p.b.prefix | length); "invalid frozen release provenance " + $k)
    | $v.control.natural_continuation_eligible as $genuine
    | ($v.control.source_row_id | tostring) as $donor_key
    | $prov[$donor_key] as $donor_v | $original[$donor_key] as $donor_g
    | $v.control.committed_length as $n
    | check(
        if $genuine == true then
          ($n | int and . > 0 and . < ($donor_v.emitted_ids | length))
          and $p.b.prefix != $p.a.prefix
          and $p.b.prefix == ($donor_g.prefix + $donor_v.emitted_ids[:$n])
          and $p.b.expected == ($donor_v.emitted_ids[$n:] + [1])
          and $v.control.kind == (if $donor_key == $k then "same_row_interior" else "other_row_interior" end)
        elif $genuine == false then
          $v.control.kind == "diagnostic_sham" and $donor_key == $k
          and $p.a.prefix == $p.b.prefix and $n == ($v.emitted_ids | length)
          and ($p.b.expected | length) == 2
        else false end; "invalid continuation/sham provenance " + $k)
    | .shape //= {dim:($row.a.native.first.hidden_q15 | length), layers:($row.a.native.before.carry | length)}
    | check(.shape.dim > 0 and .shape.dim <= 512 and .shape.layers > 0; "invalid native artifact shape")
    | .shape as $shape
    | ($row.a.native | election($p.a.prefix; 1; $p.b.expected[0]; $row.a.before; $shape)) as $a
    | ($row.b.native | election($p.b.prefix; $p.b.expected[0]; 1; $row.b.before; $shape)) as $b
    | check($genuine or $a == $b; "sham native transition changed " + $k)
    | ($v.emitted_ids + [$a.id]) as $conditional
    | ($a.stop == "eos" and $conditional == $g.expected) as $exact
    | ($genuine and $b.id == $p.b.expected[0] and $b.stop == "cap") as $cont
    | ($conditional | mismatch(.; $g.expected)) as $first_wrong
    | .seen[$k] = true
    | .no_bos = (.no_bos and $a.id != 0 and $b.id != 0)
    | .releases |= elect_counts($a)
    | .true_stop_exact += ($exact | if . then 1 else 0 end)
    | if $genuine then
        .genuine_continuations |= elect_counts($b)
        | .genuine_pairs += 1
        | .genuine_pair_stop_exact += (if $exact then 1 else 0 end)
        | .genuine_pair_both += (if $exact and $cont then 1 else 0 end)
        | .continuation_first_match += (if $cont then 1 else 0 end)
        | ($p.b.prefix | tojson) as $history
        | {first_expected:$p.b.expected[0], first_match:$cont, election:$b} as $observation
        | check((.continuation_histories[$history] // $observation) == $observation;
            "conflicting labels or elections for repeated continuation history " + $k)
        | .continuation_histories[$history] = $observation
      else
        .diagnostic_shams |= elect_counts($b)
      end
    | $baseline[$k] as $s
    | check($s == null or (
        $s.pair == $g.pair and $s.side == $g.side
        and $s.prefix_u16le_sha256 == $v.causal_prefix_sha256 and $s.prefix_ids == ($g.prefix | length)
        and ($s.emitted | type == "array" and length > 0 and all(.[]; id))
        and $s.stop == stop($s.emitted[-1])
        and $s.grade.first_wrong_index == mismatch($s.emitted; $g.expected)
        and $s.grade.exact_through_eos == ($s.stop == "eos" and $s.emitted == $g.expected)
      ); "stock identity/grade mismatch " + $k)
    | .verdicts += [{
        pair_id:$row.pair_id, original_pair:$g.pair, side:$g.side, route:$v.route,
        true_stop_exact:$exact, release_elected_id:$a.id, release_stop:$a.stop,
        conditional_first_wrong_index:$first_wrong,
        conditional_first_wrong_kind:(if $first_wrong == null then null
          elif $conditional[$first_wrong] == 1 and $g.expected[$first_wrong] != null then "early_eos"
          elif $g.expected[$first_wrong] == 1 then "late_or_missing_eos"
          elif $g.expected[$first_wrong] == null then "extra_token" else "wrong_id" end),
        conditional_first_wrong_emitted_id:(if $first_wrong == null then null else $conditional[$first_wrong] end),
        conditional_first_wrong_expected_id:(if $first_wrong == null then null else $g.expected[$first_wrong] end),
        control_kind:$v.control.kind, continuation_elected_id:$b.id,
        continuation_first_match:(if $genuine then $cont else null end),
        continuation_first_kind:(if $genuine | not then null elif $cont then "first_match"
          elif $b.stop == "eos" then "early_eos" elif $b.stop == "invalid_bos" then "invalid_bos" else "wrong_id" end),
        stock_first_wrong_index:(if $s == null then null else $s.grade.first_wrong_index end),
        stock_first_wrong_kind:(if $s == null then null else $s.grade.first_wrong_kind end),
        stock_first_wrong_emitted_id:(if $s == null then null else $s.grade.emitted_id_at_first_wrong end),
        stock_first_wrong_expected_id:(if $s == null then null else $s.grade.expected_id_at_first_wrong end),
        stock_joined:($s != null)
      }]
  )
| check((.seen | keys) == ($frozen | keys); "missing GPU pair")
| check(.releases.total > 0 and .genuine_pairs > 0 and (.continuation_histories | length) > 0;
    "empty release or genuine continuation denominator")
| {
    schema:"uor-v3-release-oracle-grade/1",
    release_elections:.releases, genuine_continuation_elections:.genuine_continuations,
    sham_elections_excluded_from_continuation:.diagnostic_shams,
    true_stop_exact:{num:.true_stop_exact, den:.releases.total},
    true_stop_exact_with_genuine_mate:{num:.genuine_pair_stop_exact, den:.genuine_pairs},
    genuine_continuation_first_match:{num:.continuation_first_match, den:.genuine_pairs},
    genuine_pair_both:{num:.genuine_pair_both, den:.genuine_pairs},
    distinct_continuation_first_match:{
      num:([.continuation_histories[] | select(.first_match)] | length),
      den:(.continuation_histories | length)
    },
    extra_continuation_history_uses:(.genuine_pairs - (.continuation_histories | length)),
    no_bos, shape, verdicts:(.verdicts | sort_by(.pair_id))
  }
