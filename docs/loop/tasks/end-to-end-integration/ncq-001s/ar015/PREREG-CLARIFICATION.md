# AR-015 post-execution preregistration clarification | Q15 residual formula

**Recorded after AR-015's original native Rust execution and before publication, 2026-12-04. This is NOT a retrospective edit to ORDER.md.** Original `ORDER.md` SHA256: `606bea5a82e6dd818c80edd52703c9cf6262bfd39ba8ef57bc4e3baa6043ba88`.

The opening shorthand in registered ORDER line 11 includes:

`L_c = raw_c + round_shift_15(sum_h g_h * C_{h,c}) * G / 32768`

The same original ORDER line immediately specifies the explicit **operational** definition:

`C_{h,c}=sum_e p_{eh}[coarse(v_e)=c]`

`b_c=round_shift_15(sum_h g_h*C_{h,c})`

`L_c=clamp_i32(raw_c + gain*b_c)`, with `gain=1` or `gain=2`.

These cannot be treated as equivalent: the initial shorthand's final `/32768` would apply a **second** Q15 scale, contrary to the explicitly stated operational formula. The executed `src/main.rs`, mathematical `LAW.md`, and independent `src/bin/audit.rs` implement the **latter explicit operational definition** with exactly one signed right shift after the gate×vote sum, no extra division. The registered gain0/null, gain1 and gain2 controls confirm that numerical interpretation.

**Scientific consequence:** The observed 0/96 correct coarse selections and 83/96 exploratory unsaturated dominance witnesses apply only to the executed **single-Q15-scale residual operator** as defined operationally in ORDER and in LAW. They must not be described as direct empirical results for the inconsistent opening shorthand. This ambiguity **limits preregistration clarity**, and an external reviewer may mark that registration gate **PARTIAL/NEEDS CLARIFICATION** rather than PASS. The original order was preserved to allow that assessment. Neither operator has been shown to generate correct BPE or learn a relation.

No gain was adjusted after observing results, and no alternate double-scaled run was substituted after the fact. Testing the double-scaled shorthand would require a separately ordered experimental unit, not a silent replacement of AR-015 evidence.
