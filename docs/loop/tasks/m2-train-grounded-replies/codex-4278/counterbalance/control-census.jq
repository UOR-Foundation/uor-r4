include "factors";

([$old[0][] | factors(.) + {generation:"original"}] +
 [$new[0][] | factors(.) + {generation:"complement"}]) as $rows |
require(($rows|length)==256 and ($rows|map(.id)|unique|length)==256;
  "control census lacks 256 unique literal rows") |
def polarity_counts:
  group_by(.[0].expected_scope)|map({key:.[0][0].expected_scope,value:length})|from_entries;
{literal_cases:($rows|length),
 role_pairs:($rows|directional_pairs("role")|polarity_counts),
 pending_pairs:($rows|directional_pairs("pending")|polarity_counts),
 first_referent_fixed_scope_pairs:($rows|scope_pairs("referent")|length),
 first_speech_act_fixed_scope_pairs:($rows|scope_pairs("speech_act")|length)} |
require(.role_pairs=={take:64,defer:64} and .pending_pairs=={take:64,defer:64};
  "role or pending polarity denominators changed before measurement")
