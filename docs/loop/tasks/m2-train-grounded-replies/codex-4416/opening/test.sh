#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
run() {
  jq -en --argjson open "$opening" --argjson truth "$truth" --argjson gold "$gold" -f "$here/ceiling.jq"
}
opening='[{"case_id":"a","user":[1,5],"ids":[0,20,21,20,21]},{"case_id":"b","user":[1,5],"ids":[0,20,21,20,21]},{"case_id":"excluded","user":[1,2],"ids":[0,20]}]'
gold='[{"case_id":"a","swapped_case_id":"b","group":"g","start":1,"end":3},{"case_id":"b","swapped_case_id":"a","group":"g","start":null,"end":null}]'
truth='[{"case_id":"a","source_ids":[20,21],"expected_ids":[223,20,21,1],"response_lexical_offset":1},{"case_id":"b","source_ids":null,"expected_ids":null}]'
run | jq -e '.supported == 1 and .correct_first_id_given_exact_start==0 and .reference_body_needs_single_leading_id==1 and .multiple_user_sites_with_same_source_first_id==1 and .multiple_user_sites_with_same_whole_span==1 and .no_source_without_canonical_reply==1' >/dev/null
truth=$(jq -c '.[0].source_ids=[20,22]' <<<"$truth")
if run >/dev/null 2>&1; then exit 1; fi
echo 'Repeated-ID, repeated-span, formatting, excluded-opening, NoSource and wrong-span controls passed.'
