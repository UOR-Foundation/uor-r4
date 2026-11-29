def require($ok; $message): if $ok then . else error($message) end;
def count(p): map(select(p)) | length;
def content: type == "number" and floor == . and . > 1 and . < 4096;
def reference_length:
  require(type == "array" and length > 0 and .[-1] == 1 and all(.[:-1][]; content);
    "reference must be original content IDs followed by one EOS") | length;
def fits($cap): reference_length <= $cap;

def observed($cap):
  require((.emitted | type) == "array" and
    (if .stop == "eos" then (.emitted | reference_length) <= $cap
     elif .stop == "cap" then (.emitted | length) == $cap and all(.emitted[]; content)
     else false end); "capture disagrees with proposal cap or EOS")
  | .stop == "eos";

def side($cap; $ref; $capture):
  . as $grade
  | ($ref.expected | fits($cap)) as $fits
  | ($capture | observed($cap)) as $eos
  | (($capture.emitted == $ref.expected) and $eos) as $exact
  | require($ref.id == $grade.id and $capture.id == $grade.id
    and $grade.own.exact_ids_through_eos == $exact
    and ($grade.own.exact_bytes_through_eos | type) == "boolean"
    and (($grade.own.exact_bytes_through_eos | not) or $eos);
    "sealed grade does not match reference identity or observed exactness")
  | {expected_proposals: ($ref.expected | reference_length), id_length_eligible: $fits,
     natural_eos: $eos, exact_ids: $exact, exact_bytes: $grade.own.exact_bytes_through_eos};

def census_side:
  {replies: length, own_exact_ids: count(.exact_ids), own_exact_bytes: count(.exact_bytes),
   natural_eos: count(.natural_eos)};
def census_pair:
  {pairs: length, both_own_exact_ids: count(.a.exact_ids and .b.exact_ids),
   both_own_exact_bytes: count(.a.exact_bytes and .b.exact_bytes),
   both_natural_eos: count(.a.natural_eos and .b.natural_eos)};
def tally:
  . as $pairs | [.[] | .a,.b] as $rows
  | {
    all_replies: ($rows | census_side),
    expected_proposals_histogram: ($rows | map(.expected_proposals) | group_by(.) |
      map({proposals: .[0], replies: length})),
    id_length_eligible_replies: ($rows | map(select(.id_length_eligible)) | census_side),
    other_replies: ($rows | map(select(.id_length_eligible | not)) | census_side),
    all_pairs: ($pairs | census_pair),
    both_id_length_eligible_pairs: ($pairs |
      map(select(.a.id_length_eligible and .b.id_length_eligible)) | census_pair),
    one_id_length_eligible_pairs: ($pairs |
      map(select(.a.id_length_eligible != .b.id_length_eligible)) | census_pair),
    neither_id_length_eligible_pairs: ($pairs |
      map(select((.a.id_length_eligible or .b.id_length_eligible) | not)) | census_pair)
  };

def arm($cap; $pairs; $capture; $tape):
  require(($capture.rows | map(.id)) == [range(1;179)]
    and ([$pairs[] | .a.id,.b.id] | sort) == [range(1;179)]
    and ($pairs | length) == 89
    and ($pairs | to_entries | count(.value.prior_verbatim == true)) == 1;
    "capture, pair roster, or clean-stratum identity mismatch")
  | ($capture.rows | INDEX(.id | tostring)) as $observed
  | ($tape | INDEX(.id | tostring)) as $reference
  | ($pairs | to_entries | map(. as {$key,$value}
    | ($reference[$value.a.id | tostring]) as $a_ref
    | ($reference[$value.b.id | tostring]) as $b_ref
    | require(($a_ref.pair | tostring) == $key and ($b_ref.pair | tostring) == $key
        and $a_ref.side == "A" and $b_ref.side == "B" and ($value.prior_verbatim | type) == "boolean";
        "original pair annotations do not match sealed grade")
    | {prior_verbatim: $value.prior_verbatim,
        a: ($value.a | side($cap; $a_ref; $observed[$value.a.id | tostring])),
        b: ($value.b | side($cap; $b_ref; $observed[$value.b.id | tostring]))}
    )) as $rows
  | {all: ($rows | tally),
     without_prior_verbatim: ($rows | map(select(.prior_verbatim | not)) | tally)};

def report($cap; $summary; $tape; $grades; $captures; $tape_sha):
  require(($tape | map(.id)) == [range(1;179)]
    and ($summary.schema == "uor-r4.4390-grade/1");
    "wrong original tape or released grade")
  | require(($grades.frozen | keys) == ($grades.true | keys)
    and ($grades.frozen | keys) == ($grades.exchanged | keys)
    and ($grades.frozen | map_values(.prior_verbatim)) == ($grades.true | map_values(.prior_verbatim))
    and ($grades.frozen | map_values(.prior_verbatim)) == ($grades.exchanged | map_values(.prior_verbatim));
    "cross-arm pair and clean-stratum definitions differ")
  | {
    schema: "uor-r4.4390-cap-eligibility/1",
    cap_proposals: $cap,
    maximum_content_ids_for_natural_eos: ($cap - 1),
    reference_tape_sha256: $tape_sha,
    release_sha256: $summary.release_sha256,
    exact_bytes_note: "The bound applies to exact original IDs through EOS. Exact-byte results below are observed, and alternative tokenizations may have different lengths.",
    by_arm: (["frozen", "true", "exchanged"] | map(. as $name
      | ($captures[$name]) as $capture
      | require($capture.release_sha256 == $summary.release_sha256
        and $capture.projection_sha256 == $summary.projection_sha256
        and $capture.checkpoint_sha256 == $summary.by_arm[$name].checkpoint_sha256;
        "capture is not linked to sealed graded release")
      | {key: $name, value: arm($cap; $grades[$name]; $capture; $tape)}
    ) | from_entries)
  };
