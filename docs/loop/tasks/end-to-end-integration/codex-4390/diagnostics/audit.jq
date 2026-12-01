def require($ok; $why): if $ok then . else error($why) end;
def sign: if . > 0 then "win" elif . < 0 then "loss" else "tie" end;
def score_rows:
  to_entries | map(select(.value != null)) | sort_by([-.value, .key]);

def head($scores; $own; $partner):
  ($scores | score_rows) as $rows
  | ($rows | map(select(.key != $own.index)) | first) as $all
  | ($rows | map(select(.key != $own.index and .key != $partner)) | first) as $third
  | ($rows | map(.key) | index($own.index)) as $position
  | ($scores[$own.index]) as $score
  | require(($score != null and $all != null and $third != null and $position != null)
      and ($score == $own.score and $all.key == $own.strongest_other and $all.value == $own.strongest_other_score)
      and ($position + 1 == $own.native_rank)
      and (($rows | map(select(.value > $score)) | length) == $own.strictly_above)
      and (($rows | map(select(.value == $score)) | length) == ($own.other_ties + 1));
      "full-field rank does not match preserved scores")
  | {
      own_index: $own.index,
      own_score: $score,
      native_rank: $own.native_rank,
      strictly_above: $own.strictly_above,
      other_ties: $own.other_ties,
      all_rival_index: $all.key,
      all_rival_is_partner: ($all.key == $partner),
      all_rival_margin: ($score - $all.value),
      third_site_index: $third.key,
      third_site_margin: ($score - $third.value),
      third_site_native_loss: ($third.value > $score or ($third.value == $score and $third.key < $own.index))
    };

def side:
  . as $row
  | .opening as $o
  | $o.own as $a
  | $o.partner as $b
  | ($a.coarse.index == $b.coarse.index) as $same
  | (if $same then "fine" else "coarse" end) as $at
  | ($a[$at].score - $b[$at].score) as $delta
  | require($a.id != $b.id
      and $a.id > 0 and $b.id > 0
      and ($a[$at].index != $b[$at].index)
      and ($o.coarse_scores | length) == 64
      and ($o.fine_scores_by_cell[$a.coarse.index | tostring] | length) == 64
      and ($o.own_minus_partner_coarse == ($a.coarse.score - $b.coarse.score))
      and ($o.own_minus_partner_fine_same_cell == (if $same then $delta else null end));
      "paired answer readout inconsistent with its selected comparison head")
  | head($o.coarse_scores; $a.coarse; (if $same then null else $b.coarse.index end)) as $coarse
  | head($o.fine_scores_by_cell[$a.coarse.index | tostring]; $a.fine; (if $same then $b.fine.index else null end)) as $fine
  | require(($o.native_winner == $a.id) == ($coarse.native_rank == 1 and $fine.native_rank == 1);
      "full native winner disagrees with hierarchical target rank")
  | {
      row_id: $row.id,
      own_id: $a.id,
      partner_id: $b.id,
      pair_head: $at,
      pair_margin: $delta,
      pair_strict_outcome: ($delta | sign),
      pair_native_own: ($delta > 0 or ($delta == 0 and $a[$at].index < $b[$at].index)),
      coarse: $coarse,
      fine: $fine,
      full_native_own: ($o.native_winner == $a.id),
      first_native_failure: (
        if $coarse.native_rank != 1 then "coarse"
        elif $fine.native_rank != 1 then "fine"
        else "none" end
      )
    };

def checksum: type == "string" and test("^[a-f0-9]{64}$");

def pair($capture):
  . as $p
  | ($p.a | side) as $a
  | ($p.b | side) as $b
  | $capture[$a.row_id | tostring] as $x
  | $capture[$b.row_id | tostring] as $y
  | require($a.own_id == $b.partner_id and $b.own_id == $a.partner_id
      and $a.pair_head == $b.pair_head and $a.row_id != $b.row_id
      and ($p.prior_verbatim | type) == "boolean"
      and all([$x, $y][]; (.carry_i32le_sha256 | checksum)
           and (.shift_hist_i32le_sha256 | checksum) and (.tokens_seen | type) == "number");
      "pair cross-reference, capture, or prior flag mismatch")
  | ([$p.a.opening.own.coarse.index, $p.b.opening.own.coarse.index] | unique | map(tostring)) as $target_cells
  | {
      prior_verbatim: $p.prior_verbatim,
      comparison_head: $a.pair_head,
      same_coarse_score_vector: ($p.a.opening.coarse_scores == $p.b.opening.coarse_scores),
      same_target_cells_fine_score_vectors: all($target_cells[] as $cell | $cell;
        $p.a.opening.fine_scores_by_cell[.] == $p.b.opening.fine_scores_by_cell[.]),
      after_prompt_state_equal: {
        carry: ($x.carry_i32le_sha256 == $y.carry_i32le_sha256),
        shift_history: ($x.shift_hist_i32le_sha256 == $y.shift_hist_i32le_sha256),
        carry_and_shift: ($x.carry_i32le_sha256 == $y.carry_i32le_sha256 and
                         $x.shift_hist_i32le_sha256 == $y.shift_hist_i32le_sha256),
        same_tokens_seen: ($x.tokens_seen == $y.tokens_seen)
      },
      cross_assignment_signed_margin: ($a.pair_margin + $b.pair_margin),
      a: $a,
      b: $b
    };

def count(predicate): map(select(predicate)) | length;
def histogram: group_by(.) | map({score: .[0], n: length});
def stats:
  sort as $v | length as $n
  | if $n == 0 then {n: 0} else {
      n: $n,
      minimum: $v[0],
      median: (($v[($n - 1) / 2 | floor] + $v[$n / 2 | floor]) / 2),
      maximum: $v[-1],
      positive: ($v | count(. > 0)),
      tied: ($v | count(. == 0)),
      negative: ($v | count(. < 0)),
      histogram: ($v | histogram)
    } end;

def head_census($head):
  map(.[$head])
  | {
      strict_own_first: count(.all_rival_margin > 0),
      native_own_first: count(.native_rank == 1),
      native_failed: count(.native_rank > 1),
      highest_score_ties: count(.all_rival_margin == 0),
      all_rival_margin: (map(.all_rival_margin) | stats),
      third_site_margin: (map(.third_site_margin) | stats),
      third_site_native_failure: count(.third_site_native_loss),
      strongest_rival_is_partner: count(.all_rival_is_partner)
    };

def tally:
  . as $pairs
  | ([.[] | .a, .b]) as $sides
  | {
      pairs: ($pairs | length),
      rows: ($sides | length),
      restricted_pair: {
        strict_both_own: ($pairs | count(.a.pair_margin > 0 and .b.pair_margin > 0)),
        native_both_own: ($pairs | count(.a.pair_native_own and .b.pair_native_own)),
        strict_both_partner: ($pairs | count(.a.pair_margin < 0 and .b.pair_margin < 0)),
        native_both_partner: ($pairs | count((.a.pair_native_own or .b.pair_native_own) | not)),
        one_or_more_ties: ($pairs | count(.a.pair_margin == 0 or .b.pair_margin == 0)),
        tied_sides: ($sides | count(.pair_margin == 0)),
        tied_sides_native_own: ($sides | count(.pair_margin == 0 and .pair_native_own)),
        native_own_lost_full_to_third_sides: ($sides | count(.pair_native_own and
          ((.first_native_failure == "coarse" and .coarse.third_site_native_loss) or
           (.first_native_failure == "fine" and .fine.third_site_native_loss)))),
        assignment_margin: ($pairs | map(.cross_assignment_signed_margin) | stats)
      },
      full_field: {
        coarse: ($sides | head_census("coarse")),
        fine_conditional_on_own_cell: ($sides | head_census("fine")),
        native_own_first: ($sides | count(.full_native_own)),
        native_both_own_first: ($pairs | count(.a.full_native_own and .b.full_native_own)),
        strict_both_own_first: ($pairs | count(.a.coarse.all_rival_margin > 0 and .a.fine.all_rival_margin > 0
            and .b.coarse.all_rival_margin > 0 and .b.fine.all_rival_margin > 0)),
        first_failure_coarse: ($sides | count(.first_native_failure == "coarse")),
        first_failure_fine: ($sides | count(.first_native_failure == "fine"))
      },
      opening_identities: {
        coarse_score_vector_equal: ($pairs | count(.same_coarse_score_vector)),
        target_cells_fine_score_vectors_equal: ($pairs | count(.same_target_cells_fine_score_vectors)),
        both_score_fields_equal: ($pairs | count(.same_coarse_score_vector and .same_target_cells_fine_score_vectors)),
        carry_hash_equal: ($pairs | count(.after_prompt_state_equal.carry)),
        shift_history_hash_equal: ($pairs | count(.after_prompt_state_equal.shift_history)),
        both_boundary_hashes_equal: ($pairs | count(.after_prompt_state_equal.carry_and_shift)),
        tokens_seen_equal: ($pairs | count(.after_prompt_state_equal.same_tokens_seen))
      }
    };

def summarize($pairs):
  {
    all: ($pairs | tally),
    without_prior_verbatim: ($pairs | map(select(.prior_verbatim | not)) | tally),
    coarse_pair_comparisons: ($pairs | map(select(.comparison_head == "coarse")) | tally),
    fine_pair_comparisons: ($pairs | map(select(.comparison_head == "fine")) | tally),
    clean_coarse_pair_comparisons: ($pairs | map(select((.prior_verbatim | not) and .comparison_head == "coarse")) | tally),
    clean_fine_pair_comparisons: ($pairs | map(select((.prior_verbatim | not) and .comparison_head == "fine")) | tally)
  };

def delta($other):
  . as $g | ($g | keys)[] as $id
  | ($g[$id]) as $x | ($other[$id]) as $y
  | require($x.a.row_id == $y.a.row_id and $x.b.row_id == $y.b.row_id
      and $x.a.own_id == $y.a.own_id and $x.b.own_id == $y.b.own_id
      and $x.prior_verbatim == $y.prior_verbatim and $x.comparison_head == $y.comparison_head; "arm join mismatch")
  | {
    pair: $id,
    prior_verbatim: $x.prior_verbatim,
    assignment_margin_delta: ($x.cross_assignment_signed_margin - $y.cross_assignment_signed_margin),
    strict_pair_change: ((if $x.a.pair_margin > 0 and $x.b.pair_margin > 0 then 1 else 0 end)
      - (if $y.a.pair_margin > 0 and $y.b.pair_margin > 0 then 1 else 0 end)),
    heads: (["a", "b"] | map(. as $side | {
        coarse_all: ($x[$side].coarse.all_rival_margin - $y[$side].coarse.all_rival_margin),
        fine_all: ($x[$side].fine.all_rival_margin - $y[$side].fine.all_rival_margin),
        coarse_third: ($x[$side].coarse.third_site_margin - $y[$side].coarse.third_site_margin),
        fine_third: ($x[$side].fine.third_site_margin - $y[$side].fine.third_site_margin)
      }))
    };

def summarize_delta:
  . as $d | [ $d[].heads[] ] as $h
  | {
      pairs: length,
      strict_pair_gained: count(.strict_pair_change == 1),
      strict_pair_lost: count(.strict_pair_change == -1),
      assignment_margin_delta: (map(.assignment_margin_delta) | stats),
      coarse_all_margin_delta: ($h | map(.coarse_all) | stats),
      fine_all_margin_delta: ($h | map(.fine_all) | stats),
      coarse_third_margin_delta: ($h | map(.coarse_third) | stats),
      fine_third_margin_delta: ($h | map(.fine_third) | stats)
    };

def audit_arm($name; $grade; $capture; $summary):
  require($capture.schema == "uor-r4.4390-reply-captures/1" and $capture.backend == "ordinary-uor-chat"
    and $capture.checkpoint_sha256 == $summary.by_arm[$name].checkpoint_sha256
    and $capture.release_sha256 == $summary.release_sha256
    and $capture.projection_sha256 == $summary.projection_sha256
    and $summary.parity[$name].rows == 178
    and ($capture.rows | length) == 178
    and (($capture.rows | map(.state_boundaries | length) | add) == $summary.parity[$name].boundaries)
    and (($capture.rows | map(.id)) == [range(1;179)]);
    "capture is not linked to the parity grade")
  | ($capture.rows | INDEX(.id | tostring) | map_values(.state_boundaries[0])) as $by_row
  | ($grade | map_values(pair($by_row))) as $pairs
  | require(($pairs | length) == 89 and ($pairs | to_entries | count(.value.prior_verbatim)) == 1
    and (([$pairs[] | .a.row_id, .b.row_id] | sort) == [range(1;179)]);
    "wrong pair or stratum census")
  | {summary: summarize($pairs), pairs: $pairs};

def audit($summary; $grades; $captures):
  require($summary.schema == "uor-r4.4390-grade/1" and ($summary.release_sha256 | checksum)
    and ($summary.projection_sha256 | checksum); "wrong released grade schema")
  | (["frozen", "true", "exchanged"] | map(. as $arm
      | {key: $arm, value: audit_arm($arm; $grades[$arm]; $captures[$arm]; $summary)}) | from_entries) as $arms
  | require(($arms.frozen.pairs | keys) == ($arms.true.pairs | keys)
    and ($arms.exchanged.pairs | keys) == ($arms.true.pairs | keys); "arm pair-roster mismatch")
  | {
      schema: "uor-r4.4390-post-grade-audit/1",
      release_sha256: $summary.release_sha256,
      projection_sha256: $summary.projection_sha256,
      hidden_coarse_fine_d512_hashes: "NOT_CAPTURED",
      boundary_comparison: "First authenticated prefix boundary: raw recurrent carry/shift hashes. Score comparisons use coarse scores and fine scores in both target cells.",
      by_arm: $arms,
      true_minus_controls: (["frozen", "exchanged"] | map(. as $arm
        | ([ $arms.true.pairs | delta($arms[$arm].pairs) ]) as $changes
        | {key: $arm, value: {
            all: ($changes | summarize_delta),
            without_prior_verbatim: ($changes | map(select(.prior_verbatim | not)) | summarize_delta),
            pairs: $changes
          }}) | from_entries)
    };
