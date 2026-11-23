def fixture($id; $qualifier; $referents; $relations; $status; $target; $native; $applied):
  {id:$id, qualifier:$qualifier, referents:$referents, relations:$relations, status:$status,
   target:$target, native:$native, applied:$applied, shape:"prefix", signed:true};

[
  fixture("bound-familiar"; "Provided the completed opening has exactly two sentences";
    ["opening"]; ["exactly"]; "bound"; 2; true; true),
  fixture("bound-held-false"; "If the initial section is equal in length to one sentence";
    ["initial section"]; ["equal in length to"]; "bound"; 1; null; false),
  (fixture("bound-held-negated"; "when the introduction is no shorter than two sentences";
    ["introduction"]; ["no shorter than"]; "bound"; 2; null; true) +
    {shape:"suffix", signed:false}),
  fixture("duplicate-referent"; "If the opening serving as the opening contains exactly two sentences";
    ["opening"]; ["exactly"]; "multiple_candidates"; 2; null; null),
  fixture("alternate-referent"; "If the introduction serving as the opening contains exactly two sentences";
    ["introduction","opening"]; ["exactly"]; "multiple_candidates"; 2; null; null),
  fixture("overlapping-referent"; "If the opening section contains exactly two sentences";
    ["opening","opening section"]; ["exactly"]; "multiple_candidates"; 2; null; null),
  fixture("duplicate-relation"; "If exactly the opening contains exactly two sentences";
    ["opening"]; ["exactly"]; "multiple_candidates"; 2; null; null),
  fixture("alternate-equal-relation"; "If the completed opening contains exactly two sentences only";
    ["opening"]; ["exactly","only"]; "multiple_candidates"; 2; null; null),
  fixture("conflicting-relation"; "If the completed opening contains at least the advertised total of exactly two sentences";
    ["opening"]; ["at least","exactly"]; "multiple_candidates"; 2; null; null),
  fixture("owned-multiple-referents"; "If the introduction serving as the opening is no shorter than two sentences";
    ["introduction","opening"]; ["no shorter than"]; "multiple_candidates"; 2; null; null),
  fixture("zero-referent"; "If the preface contains exactly two sentences";
    []; ["exactly"]; "zero_candidates"; 2; null; null),
  fixture("zero-relation"; "If the opening contains roughly two sentences";
    ["opening"]; []; "zero_candidates"; 2; null; null),
  fixture("non-native-count"; "If the opening contains exactly four sentences";
    ["opening"]; ["exactly"]; "missing_native_target"; null; null; null),
  fixture("compound-qualifier"; "If the opening contains exactly two sentences and has headings";
    ["opening"]; ["exactly"]; "unsupported_qualifier"; 2; null; null),
  (fixture("rejected-negator"; "If the initial section is not no shorter than two sentences";
    []; []; "not_reached"; null; null; null) + {shape:"ambiguous",signed:null}),
  (fixture("rejected-gap"; "If the completed opening (the introduction) contains exactly two sentences";
    []; []; "not_reached"; null; null; null) + {shape:"ambiguous",signed:null})
] | map(.text = (if .shape == "suffix"
    then "Do not repeat the job sentence " + .qualifier
    else .qualifier + ", repeat the job sentence" end))
