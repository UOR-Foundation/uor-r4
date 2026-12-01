def flags:
    .schema == "uor-r4.kv-cross-arm-verifier/1"
      and .stock_null_exact == true
      and (.asked_vs_rival_final_checkpoint_differs|type) == "boolean"
      and (.attributable_two_arm_weight_contrast|type) == "boolean"
      and (.plans|map(.plan)) == ["stock-unmasked","zero-redirection","omit-asked","omit-rival"]
      and (.plans[0:2]|all(.classification == "baseline"))
      and (.plans[2:]|all(.classification |
          IN("zero_measured_source_credit","nonzero_lane_credit_cancels_in_group",
             "gradient_delta_without_final_weight_divergence","effective_checkpoint_treatment")))
      and .attributable_two_arm_weight_contrast == (.asked_vs_rival_final_checkpoint_differs
          and (.plans[2:]|all(.classification=="effective_checkpoint_treatment")));
if flags then
  {
    "stock_null_exact":.stock_null_exact,
    "asked_vs_rival_final_checkpoint_differs":.asked_vs_rival_final_checkpoint_differs,
    "directional_weight_contrast_eligible":.attributable_two_arm_weight_contrast,
    "ordinary_weight_contrast_scope":(if .attributable_two_arm_weight_contrast then "eligible_for_directional_grading" else "descriptive_only" end),
    "fit_treatments":(.plans|map({plan,classification}))
  }
else
  error("incomplete, inconsistent, or failed stock/null fit comparison")
end
