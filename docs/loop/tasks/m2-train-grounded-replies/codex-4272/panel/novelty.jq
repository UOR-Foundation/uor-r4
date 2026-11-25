# Exact identities and named wording fields, plus native leading value token.
def names($field): map(.[$field] | select(type == "string" and length > 0)) | unique;
def slots($field): map(.fact_spans[]? | .[$field]) | unique;
def leading: map(.fact_spans[]?.body[0]) | unique;
def common($a; $b): [$a[] | . as $x | select($b | index($x))];
($old_train[0] + $old_held[0] + ($new_train[0] // [])) as $past |
$target[0] as $rows |
{
  rows: ($rows | length),
  history_rows: ($past | length),
  identity: common(($rows|names("id"));($past|names("id"))),
  family: common(($rows|names("family"));($past|names("family"))),
  command: common(($rows|names("command"));($past|names("command"))),
  direction: common(($rows|names("directions"));($past|names("directions"))),
  ending: common(($rows|names("instruction"));($past|names("instruction"))),
  literal: common(($rows|map(.turns[1])|unique);($past|map(.turns[1])|unique)),
  value: common(($rows|slots("value"));($past|slots("value"))),
  leading: common(($rows|leading);($past|leading))
} |
.writing_pass = ([.identity, .family, .command, .direction, .ending, .literal] | all(length == 0)) |
.values_pass = ([.value,.leading] | all(length == 0))
