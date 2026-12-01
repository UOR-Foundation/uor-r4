# jq -n --slurpfile truth TRUTH --slurpfile frozen FROZEN_CAPTURE \
#   --slurpfile aligned1x ONE_CAPTURE --slurpfile aligned4x FOUR_CAPTURE -f first-move.jq

def validate_ids($rows; $ids):
  ($rows | map(.id) | sort) == $ids;

def classify($gold):
  .emitted as $actual
  | (.stop == "eos" and ($actual[-1] == 1)) as $eos
  | if ($gold | length) < 2 or $gold[-1] != 1
       or ($actual | length) > 32
       or ($eos and any($actual[0:-1][]; . < 2 or . >= 4096))
       or (($eos | not) and (.stop != "cap" or ($actual | length) != 32
                             or any($actual[]; . < 2 or . >= 4096)))
    then error("invalid reference or ordinary stop")
    else .
    end
  | ([range([($actual|length), ($gold|length)] | max)
      | select($actual[.] != $gold[.])] | first // null) as $wrong
  | {first_wrong: $wrong,
     exact: ($eos and $wrong == null),
     natural_eos: $eos,
     early_eos: ($eos and ($actual | length) < ($gold | length)
                 and $actual[0:-1] == $gold[0:(($actual | length)-1)]),
     correct_eos: ($eos and $wrong == null)};

def counts($rows; $arm; $assignment):
  [$rows[] | .[$arm][$assignment]] as $grades
  | {
      rows: ($grades | length),
      exact: ([$grades[] | select(.exact)] | length),
      natural_eos: ([$grades[] | select(.natural_eos)] | length),
      early_eos: ([$grades[] | select(.early_eos)] | length),
      correct_eos: ([$grades[] | select(.correct_eos)] | length),
      first_wrong_histogram: ($grades | group_by(.first_wrong)
        | map({key: (.[0].first_wrong | if . == null then "none" else tostring end),
               value: length}) | from_entries),
      exact_pairs: ($rows | group_by(.pair)
        | map(select(length == 2 and all(.[]; .[$arm][$assignment].exact))) | length)
    };

def movement($assignment):
  .aligned1x[$assignment] as $one | .aligned4x[$assignment] as $four
  | if $one.first_wrong == $four.first_wrong then "same"
    elif $one.exact then "later"
    elif $four.exact then "earlier"
    elif $one.first_wrong > $four.first_wrong then "later"
    else "earlier" end;

if any([$truth, $frozen, $aligned1x, $aligned4x][]; length != 1)
then error("expected one document per input") else . end
| $truth[0].rows as $refs
| ($refs | map(.id) | sort) as $ids
| if ($ids | length) == 0 or ($ids | unique) != $ids
     or any([$frozen, $aligned1x, $aligned4x][]; validate_ids(.[0].rows; $ids) | not)
  then error("mismatched or duplicate IDs") else . end
| ($frozen[0].rows | INDEX(.id)) as $fi
| ($aligned1x[0].rows | INDEX(.id)) as $oi
| ($aligned4x[0].rows | INDEX(.id)) as $qi
| [$refs[] | . as $ref | (.id | tostring) as $id
   | if any([$fi, $oi, $qi][]; .[$id].prefix_u16le_sha256 != $ref.prefix_u16le_sha256)
     then error("capture prefix differs from truth") else . end
   | {id, pair, cohort, domain}
   + (reduce [{name:"frozen", row:$fi[$id]}, {name:"aligned1x", row:$oi[$id]},
              {name:"aligned4x", row:$qi[$id]}][] as $arm ({};
       .[$arm.name] = {original: ($arm.row | classify($ref.original)),
                       exchanged: ($arm.row | classify($ref.exchanged))}))] as $rows
| {groups: ($rows | group_by([.cohort,.domain]) | map(
    . as $group
    | if any(($group | group_by(.pair))[]; length != 2)
      then error("incomplete paired cohort") else . end
    | {
        cohort: $group[0].cohort, domain: $group[0].domain,
        pair_count: ($group | group_by(.pair) | length),
        arms: (reduce ["frozen","aligned1x","aligned4x"][] as $arm ({};
          .[$arm] = {original: counts($group; $arm; "original"),
                     exchanged: counts($group; $arm; "exchanged")})),
        one_x_relative_to_four_x: (
          reduce ["original","exchanged"][] as $assignment ({};
            .[$assignment] = (reduce ($group[] | movement($assignment)) as $change
              ({later:0, earlier:0, same:0}; .[$change] += 1))))
      })),
   rows: ($rows | map(. + {one_x_relative_to_four_x:
       {original: movement("original"), exchanged: movement("exchanged")}}))}
