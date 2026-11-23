def need($ok;$message): if $ok then . else error($message) end;
def checked($expected;$other):
  .home_locator as $receipt |
  need($receipt.status == (if $other then $expected.wrong else $expected.status end)
    and $receipt.current_user == $expected.current_user
    and $receipt.candidate_count == $expected.count
    and $receipt.candidate == $expected.candidate
    and $receipt.candidate_token == $expected.candidate_token; "locator declaration or role mismatch on "+.id) |
  if $receipt.status=="accepted" then
    need($receipt.proposed_start==$expected.candidate.value_start
      and $receipt.admitted_start==$receipt.proposed_start and $receipt.source_verified
      and $receipt.proposed_token==$expected.candidate_token and $receipt.same_token
      and (.baseline.passes|length)>0; "auth admission mismatch on "+.id)
  else
    need($receipt.admitted_start==null and ($receipt.source_verified|not)
      and .baseline=={reply:[],steps:[],passes:[],empty_read_retry:null};
      "rejected row emitted a pass or tokens on "+.id) |
    if $receipt.status=="wrong_address" then
      need($receipt.proposed_start==11 and $receipt.proposed_start!=$expected.candidate.value_start
        and $receipt.proposed_token==.prompt[11] and $receipt.proposed_token==$expected.candidate_token
        and $receipt.same_token; "wrong proposal is not a prior-job alias on "+.id)
    else
      need($receipt.proposed_start==null and $receipt.proposed_token==null and ($receipt.same_token|not);
        "rejected row unexpectedly made a proposal on "+.id)
    end
  end;

.[0] as $auth | .[1] as $wrong |
($witnesses[0] | INDEX(.id)) as $expected |
need(($auth|map(.id)|sort) == ($expected|keys)
  and ($wrong|map(.id)|sort)==($expected|keys)
  and ($auth|map([.id,.prompt]))==($wrong|map([.id,.prompt]));
  "finite case identity/order mismatch")
| [$auth[] | .id as $id | checked($expected[$id]; false)] as $checked_auth
| [$wrong[] | .id as $id | checked($expected[$id]; true)] as $checked_wrong
| ($checked_auth | INDEX(.id)) as $cases
| ($cases["finite-canonical"].home_locator.candidate) as $canonical
| ($cases["finite-replacement_same_first"].home_locator.candidate) as $replacement
| need(
    ([ $cases["finite-first_sentence","finite-between_clauses","finite-after_question",
                  "finite-canonical"].home_locator.candidate.value_start ] | unique | length) == 4
    and $cases["finite-first_sentence"].home_locator.candidate.declaration_start ==
        $cases["finite-first_sentence"].home_locator.current_user[0]
    and $replacement.value_start == $canonical.value_start
    and $cases["finite-replacement_same_first"].home_locator.candidate_token ==
        $cases["finite-canonical"].home_locator.candidate_token
    and $cases["finite-replacement_same_first"].prompt[$replacement.value_start:$replacement.value_end] !=
        $cases["finite-canonical"].prompt[$canonical.value_start:$canonical.value_end];
    "finite location or token replacement did not vary the intended operand")
| {cases:($checked_auth|length),
   auth:[$checked_auth[]|{id,receipt:.home_locator}],
   early_wrong:[$checked_wrong[]|{id,receipt:.home_locator}]}
