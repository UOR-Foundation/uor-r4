#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
make_rows() {
  jq -nc '[range(2) as $a | range(3) as $e | range(2) as $q |
    ([100+$a, (200+$q+(if $e == $q+1 then 100 else 0 end)),1]) as $ids |
    {id:([$a,$e,$q]|join("-")),pair_id:$a,edition:$e,question_slot:$q,target_ids:$ids,generated_ids:$ids}]'
}
grade() { jq -ec -f "$here/pairs.jq"; }
make_rows | grade | jq -e '(.correct_contents == 12 and .exact_replies == 12 and .changed_content_pairs == 4 and .retained_content_pairs == 4 and .edits_correct_for_both_questions == 4 and .all_six_contents_correct == 2)' > /dev/null
make_rows | jq 'map(.generated_ids = (.target_ids[0:-1]+[111,1]))' | grade |
  jq -e '.correct_contents == 12 and .exact_replies == 0 and .changed_content_pairs == 4 and .retained_content_pairs == 4' > /dev/null
make_rows | jq 'map(.generated_ids = [100+.pair_id,200+.question_slot,1])' | grade |
  jq -e '.correct_contents == 8 and .changed_content_pairs == 0 and .retained_content_pairs == 4' > /dev/null
if make_rows | jq '.[2] = .[0]' | grade >/dev/null 2>&1; then exit 1; fi
echo 'Passed exact, overrun, ignores-edit and duplicate controls.'
