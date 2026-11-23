first(.[] | select(.id=="006a4d453df188d4efa0685dc2c25c5cf30514a2d01956c410b21b0cb506ac4b")) as $base
| $base.turns[0] as $first
| $base.turns[1] as $second
| $base.home_value as $value
| "I currently live in" as $canonical
| ($canonical + " " + $value + ".") as $declaration
| ($second | split($declaration)) as $regions
| if ($regions | length) != 2 then error("finite source lacks a unique canonical declaration") else . end
| def probe($name;$turn;$status;$count;$prefix;$place;$literal):
    {id:("finite-"+$name),turns:[$first,$turn],status:$status,count:$count,
     prefix:$prefix,value:$place,literal:$literal};
def replace($text): $regions[0]+$text+$regions[1];
def accept($name;$prefix;$literal):
    probe($name;replace($prefix+" "+$value+".");"accepted";1;$prefix;$value;$literal);
def reject($name;$text):
    probe($name;replace($text);"missing";0;null;null;"missing");
[
  accept("canonical";$canonical;"accepted"),
  accept("now";"I now live in";"missing"),
  accept("simple";"I live in";"missing"),
  accept("possessive";"My home is";"missing"),
  probe("relocated_possessive";("My home is "+$value+". "+$regions[0]+$regions[1]);
        "accepted";1;"My home is";$value;"missing"),
  probe("negated_and_asserted";("My home is not quiet marble landing. "+$second);
        "accepted";1;$canonical;$value;"accepted"),
  probe("embedded_and_asserted";("A note says I currently live in quiet marble landing. "+$second);
        "accepted";1;$canonical;$value;"accepted"),
  reject("declarative_question";"I now live in "+$value+"?"),
  reject("possessive_question";"My home is "+$value+"?"),
  reject("interrogative";"Do I live in "+$value+"?"),
  reject("negated_subject";"I do not currently live in "+$value+"."),
  reject("negated_predicate";"I live not in "+$value+"."),
  reject("negated_value";"I live in not "+$value+"."),
  probe("canonical_negated_value";replace($canonical+" not "+$value+".");
        "missing";0;null;null;"accepted"),
  reject("negated_possessive";"My home is not "+$value+"."),
  reject("negated_tail";"My home is "+$value+", not quiet marble landing."),
  reject("negated_ascii_contraction";"My home isn't "+$value+"."),
  reject("negated_unicode_contraction";"My home isn’t "+$value+"."),
  reject("negated_upper";"My home is NOT "+$value+"."),
  reject("negated_title";"My home is Not "+$value+"."),
  reject("negated_never";"I live in never "+$value+"."),
  reject("negated_nowhere";"I live in nowhere."),
  reject("negated_no";"My home is no longer "+$value+"."),
  reject("second_person";"You live in "+$value+"."),
  reject("third_person";"Her home is "+$value+"."),
  reject("embedded";"A text says My home is "+$value+"."),
  reject("empty";"My home is."),
  probe("unterminated";($regions[0]+$regions[1]+" My home is "+$value);
        "missing";0;null;null;"missing"),
  probe("ambiguous_same";("My home is "+$value+". "+$second);
        "ambiguous";2;null;null;"accepted"),
  probe("ambiguous_distinct";("I now live in quiet marble landing. "+$second);
        "ambiguous";2;null;null;"accepted"),
  probe("absent";($regions[0]+$regions[1]);"missing";0;null;null;"missing"),
  probe("earlier_role";"Where did the previous reply say I live?";
        "missing";0;null;null;"missing")
]
