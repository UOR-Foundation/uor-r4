# Read stock candidate rows from stdin. The detached grade is used after projection.
def require($ok; $msg): if $ok then . else error($msg) end;
def tally: group_by(.) | map({key: .[0], value: length}) | from_entries;
def window($f; $span):
  [range(0;24) as $slot |
    (if $slot < 12 then $span[0]-1-$slot else $span[1]+$slot-12 end) as $i |
    if $i >= $f.content[0] and $i < $f.content[1] then $f.prefix[$i] else null end];
def occurrence($f; $m):
  [$f.candidates[] | select(.span == $m.tokens)]
  | require(length == 1; "gold query not uniquely admitted") | .[0];
def compact($g):
  . as $f | require(.prefix == $g.prefix; "mismatched original prefix")
  | ($g.mentions[] | select(.entity == $g.focal_entity)) as $m
  | occurrence($f; $m) as $c
  | {index, category:$g.category, group:$g.group, variant:$g.variant,
     focal_role:$m.role, requests:([$g.mentions[]|select(.role=="requested")]|length),
     excludes:([$g.mentions[]|select(.role=="excluded")]|length),
     ambiguous:any($g.mentions[]; .role=="ambiguous"),
     status:([$g.facts[]|select(.entity==$g.focal_entity)|.assertion]|first),
     eligible:any($g.eligible_sources[]; .entity==$g.focal_entity),
     original_window:window($f;$m.tokens), positional:$c.positional, identity:$c.identity,
     span:$m.tokens, focal:$g.focal_entity};
def oppose:
  group_by([.group,.variant,.focal])
  | map(require((map(.status)|sort)==["denied","direct","missing","unendorsed_quote"];
                "incomplete provenance quartet")
    | (.[]|select(.status=="direct")) as $positive
    | require($positive.eligible; "direct request lacks source")
    | [.[] | select(.status!="direct") | require(.eligible==false; "negative licenses copy")
       | {positive:$positive.index, negative:.index, other:.status,
          positive_span:$positive.span, negative_span:.span,
          same_token_window:(.original_window==$positive.original_window),
          same_positional:(.positional==$positive.positional), same_identity:(.identity==$positive.identity)}])
  | add;
def summarize:
  {pairs:length, equal_literal_windows:(map(select(.same_token_window))|length),
   equal_positional:(map(select(.same_positional))|length),
   equal_identity:(map(select(.same_identity))|length),
   additional_positional_aliases:(map(select((.same_token_window|not) and .same_positional))|length),
   additional_identity_aliases:(map(select((.same_token_window|not) and .same_identity))|length)};
[$grade[0] | length] as $n
| [inputs | .index as $i | compact($grade[0][$i])] as $a
| $a | require($n==[3648] and (map(.index)|sort)==[range(3648)]; "incomplete roster")
| (map(select(.category=="factorial" and .focal_role=="requested"))|oppose) as $p
| require(($p|length)==768; "expected 256 full four-way families")
| require(all($p[]; (.same_token_window|not) or (.same_positional and .same_identity));
          "equal original window gave unequal projected words")
| {rows:length, categories:(map(.category)|tally), ambiguous_rows:(map(select(.ambiguous))|length),
   unambiguous_role_shapes:([.[]|select(.ambiguous|not)|"requested=\(.requests),excluded=\(.excludes)"]|tally),
   unambiguous_rows_exceeding_single_slot:(map(select((.ambiguous|not) and (.requests>1 or .excludes>1)))|length),
   missing_excluded_addresses_even_under_best_slot_choice:([.[] | select(.ambiguous|not) | ([0,.excludes-1]|max)]|add),
   direct_request_vs_same_request_other_provenance:($p|summarize),
   by_other_provenance:($p|group_by(.other)|map({key:.[0].other,value:summarize})|from_entries),
   example_same_window:([$p[]|select(.same_token_window)]|first)}
