# Input-only check for these two TRAIN articles. No model scores are read.
# Run with jq -n --slurpfile blind blind/blind.jsonl --slurpfile truth truth/truth.jsonl.
def require($condition; $message):
  if $condition then . else error($message) end;

def assemble:
  require(($blind | length) == 12 and ($truth | length) == 12; "expected twelve histories")
  | require(($blind | map(.id) | sort) == ($truth | map(.id) | unique);
            "duplicate or mismatched row identity")
  | [$truth[] as $ref
     | ($blind[] | select(.id == $ref.id) | .messages) as $messages
     | require(($messages | length) == 1 and $messages[0].role == "user"; "unexpected roles")
     | $messages[0].content as $text
     | ([$text | capture("^(?<passage>.+[.!?]) (?<question>[^.!?]+[?])$")] | first) as $parts
     | require($parts != null and ($parts.passage + " " + $parts.question) == $text;
               "literal passage and question split failed")
     | {id:$ref.id, article:$ref.pair_id, edition:$ref.edition, slot:$ref.question_slot,
        target:$ref.target_ids, question:$parts.question, passage:$parts.passage, full:$text,
        constant:"same input", passage_with_supplied_prefix:[$parts.passage,$ref.target_ids[:4]]}]
  | require((map([.article,.edition,.slot])|unique|length) == 12
            and (group_by(.article)|length) == 2
            and all(group_by(.article)[];
                    (map(.edition)|unique) == [0,1,2] and (map(.slot)|unique) == [0,1]);
            "invalid article/edition/question cross")
  | require(all(group_by(.article,.slot)[]; (map(.question)|unique|length) == 1)
            and all(group_by(.article,.edition)[]; (map(.passage)|unique|length) == 1)
            and (map(.question)|unique|length) == 4 and (map(.passage)|unique|length) == 6
            and (map(.full)|unique|length) == 12; "unexpected text equality classes")
  | require(all(.[]; (.target|length) == 6 and .target[-1] == 1 and (.target[:-1]|index(1)) == null);
            "target lacks its registered length or natural EOS")
  | require(all(group_by(.article,.slot)[];
               sort_by(.edition) as [$original,$one,$two]
               | (if $original.slot == 0 then [$one,$two] else [$two,$one] end) as [$edit,$other]
               | $other.target == $original.target and $edit.target[:4] == $original.target[:4]
                 and $edit.target[4] != $original.target[4]);
            "the relevant edit must change only the final digit; the other answer must stay fixed");

# For each distinct visible input, try every complete reference output seen with it.
# Any other output scores zero for that class and cannot improve any reported maximum.
def assignments($classes):
  reduce $classes[] as $group
    ([{}]; [.[] as $prior | ($group | map(.target) | unique[]) as $choice
            | reduce $group[] as $row ($prior; .[$row.id] = $choice)]);

def counts($rows; $choices):
  [$rows[] | . + {hit:(.target == $choices[.id])}] as $graded
  | [$graded | group_by(.article,.slot)[] | sort_by(.edition) as [$original,$one,$two]
     | [$one,$two][] | {changed:(.target != $original.target), correct:(.hit and $original.hit)}] as $pairs
  | {replies:([$graded[]|select(.hit)]|length),
     changed_pairs:([$pairs[]|select(.changed and .correct)]|length),
     preserved_pairs:([$pairs[]|select((.changed|not) and .correct)]|length),
     articles:([$graded|group_by(.article)[]|select(all(.[];.hit))]|length)};

def ceiling($rows; $key):
  ($rows|group_by(.[$key])) as $classes
  | [assignments($classes)[] | counts($rows; .)] as $results
  | {input:$key, distinct_inputs:($classes|length), assignments:( $results|length ),
     separate_maxima:(reduce ($results[0]|keys[]) as $field
                      ({}; .[$field]=([$results[]|.[$field]]|max)))};

assemble as $rows
| {schema:"uor-r4.4414-literal-input-ceilings/2", scope:"input and reference labels only",
   ceilings:[["constant","question","passage","full"][] as $key|ceiling($rows;$key)],
   conditional_ceiling_ignoring_question:ceiling($rows;"passage_with_supplied_prefix")}
