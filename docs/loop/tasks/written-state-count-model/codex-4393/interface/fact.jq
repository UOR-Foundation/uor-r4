# Read the blind D24 projection stream on stdin. Join the detached grade only here.
def require($ok; $msg): if $ok then . else error($msg) end;
# Canonical integer tapes avoid jq 1.8.1 treating unequal slices of one long array as equal.
def exact($a;$b): ($a|tojson) == ($b|tojson);
def tally: group_by(.) | map({key: .[0], value: length}) | from_entries;
def words: {positional, identity};
def window($f; $span):
  [range(0;24) as $slot |
    (if $slot < 12 then $span[0]-1-$slot else $span[1]+$slot-12 end) as $i |
    if $i >= $f.content[0] and $i < $f.content[1] then $f.prefix[$i] else null end];
def prior_matches($f; $fact_span; $name):
  [range($fact_span[0]; $fact_span[1]-($name|length)+1) as $start |
    ($start+($name|length)) as $end |
    select(exact($f.prefix[$start:$end];$name)) |
    {span:[$start,$end],
     preceding_id: (if $start > 0 then $f.prefix[$start-1] else null end),
     candidates:[$f.candidates[] | select(exact(.span;[$start,$end])) | words]}];
def disposition($fact_span; $matches):
  if $fact_span == null then "missing_fact"
  elif ($matches|length) == 0 then "present_no_exact_name_ids"
  elif ($matches|length) > 1 then "present_ambiguous_name_ids"
  elif ($matches[0].candidates|length) == 0 then "present_exact_ids_unadmitted"
  elif ($matches[0].candidates|length) > 1 then "present_ambiguous_candidates"
  else "present_unique_admitted"
  end;
def compact($f; $g; $delimiters):
  require(exact($f.prefix;$g.prefix); "original prefixes disagree at row \($f.index)")
  | if $g.category != "factorial" then {index:$f.index}
    else
      [$g.mentions[] | select(.entity == $g.focal_entity and .role == "requested")] as $queries
      | if ($queries|length) == 0 then {index:$f.index}
        else
          require(($queries|length) == 1; "ambiguous requested mention")
          | $queries[0].tokens as $query_span
          | [$f.candidates[] | select(exact(.span;$query_span)) | words] as $query_features
          | require(($query_features|length) == 1; "query candidate not unique")
          | [$g.facts[] | select(.entity == $g.focal_entity and .fact == $queries[0].fact)] as $facts
          | require(($facts|length) == 1; "factorial row has multiple focal fact records")
          | $facts[0] as $fact
          | $fact.occurrence.tokens as $span
          | require(($fact.assertion == "missing") == ($span == null); "wrong missing-fact shape")
          | require($span == null or ($span[0] >= $f.content[0] and $span[1] <= $query_span[0]
                    and $span[0] < $span[1]); "earlier fact outside content or query order")
          | $f.prefix[$query_span[0]:$query_span[1]] as $name
          | (if $span == null then [] else prior_matches($f; $span; $name) end) as $matches
          | disposition($span; $matches) as $disposition
          | {index:$f.index, group:$g.group, variant:$g.variant, focal:$g.focal_entity,
             status:$fact.assertion,
             eligible:any($g.eligible_sources[]; .entity==$g.focal_entity),
             query_features:$query_features[0], query_window:window($f;$query_span),
             name_ids:$name, fact_span:$span, disposition:$disposition,
             exact_ranges:($matches|map(.span)),
             exact_candidate_counts:($matches|map(.candidates|length)),
             preceding_ids:($matches|map(.preceding_id)),
             after_parent_delimiter:($matches|map(.preceding_id as $id | $delimiters|index($id)!=null)),
             fact_features:(if $disposition == "present_unique_admitted" then $matches[0].candidates[0]
                            else null end)}
        end
    end;
def same_request($a;$b):
  exact($a.name_ids;$b.name_ids) and exact($a.query_features;$b.query_features) and
  exact($a.query_window;$b.query_window);
def pair($a;$b):
  require(same_request($a;$b); "quartet query words or raw radius differ")
  | {comparison:"\($a.status)_vs_\($b.status)", left:$a.index, right:$b.index,
     left_disposition:$a.disposition, right_disposition:$b.disposition,
     both_admitted:($a.fact_features != null and $b.fact_features != null),
     both_admitted_after_delimiter:($a.fact_features != null and $b.fact_features != null and
         $a.after_parent_delimiter == [true] and $b.after_parent_delimiter == [true]),
     positional_differ:(exact($a.fact_features.positional;$b.fact_features.positional)|not),
     identity_differ:(exact($a.fact_features.identity;$b.fact_features.identity)|not)};
def count(predicate): map(select(predicate)) | length;
def row_summary:
  {rows:length, disposition:(map(.disposition)|tally),
   unique_exact_id_occurrence:count((.exact_ranges|length) == 1),
   unique_exact_after_parent_delimiter:count(.after_parent_delimiter == [true]),
   unique_admitted:count(.fact_features != null),
   unique_admitted_after_parent_delimiter:count(.fact_features != null and .after_parent_delimiter == [true]),
   observed_preceding_ids:([.[].preceding_ids[]|tostring]|tally)};
def differences:
  {pairs:length, positional_differ:count(.positional_differ), positional_equal:count(.positional_differ|not),
   identity_differ:count(.identity_differ), identity_equal:count(.identity_differ|not)};
def pair_summary:
  {matched_pairs:length,
   fact_disposition_pairs:(map("\(.left_disposition) / \(.right_disposition)")|tally),
   among_both_admitted:(map(select(.both_admitted))|differences),
   among_both_admitted_after_parent_delimiter:(map(select(.both_admitted_after_delimiter))|differences)};
def witness: {index,status,focal,name_ids,fact_span,disposition,exact_ranges,exact_candidate_counts,
              preceding_ids,after_parent_delimiter};
$parent[0] as $p
| require(($parent|length)==1 and $p.schema=="uor-r4.lut-discrete-paired-copy/1" and
          $p.delimiters==[16,28]; "wrong D24 paired parent delimiter metadata")
| require(($grade|length)==1 and ($grade[0]|length)==3648; "wrong grade size")
| [inputs | . as $f | compact($f;$grade[0][$f.index];$p.delimiters)] as $all
| require(($all|map(.index)|sort)==[range(3648)]; "incomplete stock candidate stream")
| [$all[] | select(has("status"))] as $rows
| require(exact(
    [$rows[] | select(.index < 4) |
        [.index, .status, .name_ids, .fact_span, .exact_ranges, .exact_candidate_counts, .preceding_ids]];
    [[0,"direct",[2849,552],[9,15],[[9,11]],[1],[16]],
     [1,"denied",[2849,552],[9,16],[[9,11]],[1],[16]],
     [2,"unendorsed_quote",[2849,552],[9,43],[],[],[]],
     [3,"missing",[2849,552],null,[],[],[]]]);
    "worked Alice quartet does not match its original IDs and candidate addresses")
| ($rows | group_by([.group,.variant,.focal])) as $quartets
| require(($quartets|length)==256; "expected 256 matched fact quartets")
| [$quartets[] |
    require((map(.status)|sort)==["denied","direct","missing","unendorsed_quote"];
            "incomplete fact quartet")
    | (.[]|select(.status=="direct")) as $direct
    | (.[]|select(.status=="denied")) as $denied
    | (.[]|select(.status=="unendorsed_quote")) as $quoted
    | (.[]|select(.status=="missing")) as $missing
    | require($direct.eligible and ($denied.eligible|not) and ($quoted.eligible|not) and
              ($missing.eligible|not); "wrong source eligibility in quartet")
    | pair($direct;$denied), pair($direct;$quoted), pair($direct;$missing), pair($denied;$quoted)
  ] as $pairs
| {schema:"uor-r4.4393-fact-side-admission/1", roster_rows:($all|length),
   audited_quartets:($quartets|length), rows_with_fixed_request:($rows|length),
   matched_opposite_eligibility_pairs:($pairs|map(select(.comparison|startswith("direct_vs_")))|length),
   d24_paired_parent_sha256:"b78c4ddc9dfca0b0c0f7f6fcab84ad6c09bdcb3c9c404a817dda7fa2548b3c33",
   d24_paired_parent_delimiters:$p.delimiters,
   by_provenance:($rows|group_by(.status)|map({key:.[0].status,value:row_summary})|from_entries),
   comparisons:($pairs|group_by(.comparison)|map({key:.[0].comparison,value:pair_summary})|from_entries),
   first_witness_by_provenance_and_disposition:
     ($rows|group_by([.status,.disposition])|map(min_by(.index)|witness)),
   first_witness_by_comparison_with_both_admitted:
     ($pairs|map(select(.both_admitted))|group_by(.comparison)|map(min_by(.left)))}
