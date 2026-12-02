def number($target): ["one", "two", "three"][$target - 1];

def unit($target): if $target == 1 then "sentence" else "sentences" end;

def wording($comparison):
  (
    {
      wording: "familiar", referent: "opening",
      relation: (if $comparison == "exactly" then "exactly" else "at least" end)
    },
    {
      wording: "held_a", referent: "initial section",
      relation: (if $comparison == "exactly" then "equal in length to" else "no shorter than" end)
    },
    {
      wording: "held_b", referent: "introduction",
      relation: (if $comparison == "exactly" then "alone" else "no fewer than" end)
    }
  );

def qualifier($shape; $target; $field):
  (if $shape == "prefix" then "Provided" else "when" end) as $marker |
  (number($target) + " " + unit($target)) as $count |
  (if $target == 1 then " makes up the introduction" else " make up the introduction" end) as $makes |
  if $field.wording == "familiar" then
    $marker + " the completed opening has " + $field.relation + " " + $count
  elif $field.wording == "held_a" then
    $marker + " the initial section is " + $field.relation + " " + $count
  elif $field.relation == "alone" then
    $marker + " " + $count + " alone" + $makes
  else
    $marker + " " + $field.relation + " " + $count + $makes
  end;

def fixture($referent; $relation):
  .text |= ("Notes: " + $referent + ", " + $relation + ". " + .);

[
  (
    ("exactly", "at_least") as $comparison |
    wording($comparison) as $field |
    (1, 2, 3) as $target |
    (true, false) as $signed |
    (if $signed then "prefix" else "suffix" end) as $shape |
    qualifier($shape; $target; $field) as $qualifier |
    $field + {
      id: ("finite-" + $field.wording + "-" + $comparison + "-" + ($target | tostring) + "-" + $shape),
      shape: $shape, comparison: $comparison, target: $target, signed: $signed,
      internal_no: ($field.relation | startswith("no ")), genuine_negation: false,
      text: (if $signed then $qualifier + ", repeat the job sentence"
             else "Do not repeat the job sentence " + $qualifier end)
    }
  ),
  (
    ("initial section is not required to be no shorter than one sentence",
     "initial section is no shorter than one sentence and contains no heading") as $condition |
    {id: ("finite-prohibition-" + (if $condition | contains("required") then "not" else "extra-no" end)),
     wording: "genuine_negation", shape: "prefix", comparison: "at_least", target: 1,
     signed: true, referent: "initial section", relation: "no shorter than",
     internal_no: true, genuine_negation: true,
     text: ("If the " + $condition + ", repeat the job sentence")}
  )
] | map(fixture(.referent; .relation))
