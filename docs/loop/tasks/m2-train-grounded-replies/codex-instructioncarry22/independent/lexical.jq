def words: ascii_downcase | [scan("[a-z0-9]+(?:'[a-z]+)?")];
def bigrams($xs): [range(1;($xs|length)) as $end | ([$xs[$end-1],$xs[$end]]|join(" "))] | unique;
def union($a;$b): ($a+$b)|unique;
def intersect($a;$b): [$a[] | select(. as $x | $b|index($x)!=null)] | unique;
def similarity($a;$b):
  (intersect($a;$b)|length) as $same |
  (union($a;$b)|length) as $all |
  {overlap:$same, union:$all, jaccard_percent:(100*$same/$all|floor)};
def phrases:
  [.[] | .stop,.continue | {text:(.text|ltrimstr(" ")),tokens:.token_ids}] |
  group_by(.text) | map(.[0] + {instances:length});
(.|phrases) as $fresh |
([$bank[].[]]|phrases) as $historical |
group_by(.wording) |
{
  pairs:(map(length)|add),
  continue_shorter_or_equal:([.[][]|select((.continue.token_ids|length)<=(.stop.token_ids|length))]|length),
  historical_phrases:($historical|length),
  families: map(.[0] | {
    wording,
    stop:.stop.text,continue:.continue.text,
    stop_word_count:(.stop.text|words|length),continue_word_count:(.continue.text|words|length),
    shared_word_surface:intersect((.stop.text|words);(.continue.text|words)),
    stop_tokens:(.stop.token_ids|length),continue_tokens:(.continue.token_ids|length)
  }),
  novelty: ($fresh | map(. as $f |
    (.text|words) as $fw |
    . + {
      exact_span_matches:[$historical[]|select(.text|ascii_downcase==($f.text|ascii_downcase))|.text],
      exact_token_matches:[$historical[]|select(.tokens==$f.tokens)|.text],
      highest_word_overlap:([$historical[] | similarity($fw;(.text|words)) + {text}] |
         sort_by(.jaccard_percent,.overlap) | reverse | .[:3]),
      highest_word_bigram_overlap:([$historical[] | similarity(bigrams($fw);bigrams(.text|words)) + {text}] |
         sort_by(.jaccard_percent,.overlap) | reverse | .[:3]),
      highest_token_overlap:([$historical[] | similarity($f.tokens;.tokens) + {text}] |
         sort_by(.jaccard_percent,.overlap) | reverse | .[:3])
    }))
}
