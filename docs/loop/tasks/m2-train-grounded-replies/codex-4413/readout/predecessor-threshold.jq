# Feed only authenticated, independently replayed and graded article counts.
# A bare positive output is never proof; chain and per-arm custody are external.
def bounded: type=="number" and .>=0 and .<=2 and .==floor;
if (.instrument_pass!=true)
then {decision:"instrument_failed_or_incomplete"}
elif (.attributable_two_arm_weight_contrast!=true)
then {decision:"ineffective_or_aliased_treatment"}
elif ((.articles|keys)!=["frozen","omit-asked","omit-rival","stock-unmasked","zero-redirection"] or
      (all(.articles[];bounded)|not)) then error("expected the five exact article counts")
elif .articles["stock-unmasked"]!=.articles["zero-redirection"]
then {decision:"instrument_failed_stock_null"}
else
  .articles as $a |
  {complete_articles:$a,decision:
    (if $a["stock-unmasked"]==2 then "stock_suffices_on_train"
     elif $a["omit-rival"]==2 and
          $a["omit-rival"]>$a["stock-unmasked"] and
          $a["omit-rival"]>$a["omit-asked"] and
          $a["omit-rival"]>$a.frozen then "eligible_to_propose_new_train_repeat"
     else "descriptive_only" end)}
end
