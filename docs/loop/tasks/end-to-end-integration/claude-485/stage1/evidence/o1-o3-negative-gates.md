# O1 and O3 negative gates (claude-485, laptop, 2026-12-04)

Both run on the crate `uor-r4-native-vector` (`--features butterfly-research`) at commit `60c9fd584c93ac0f8f6330be8832dd59f35b3c8c`, each by one in-place edit of `crates/uor-r4-native-vector/src/butterfly_attn.rs`, restored with `git checkout` before the next.

- **O1, tie rule reversed in the prepared path** (`attn_step_serve`, line 318: `top[pos - 1].1 < sc` made `<=`, so a later equal score displaces an earlier one): `serve_matches_forward_on_a_forced_tie` FAILED with "serving and training forward disagree on a tie" (1 failed). The test first asserts that the 8th pick ties with an unpicked entry, that the tied values differ and that the tied pick has p > 0.
- **O3, mean term dropped from the sparsemax backward** (`sparsemax_backward`, line 387: `dz[i] = dp[i] - mean` made `dz[i] = dp[i]`): 3 failed: `sparsemax_backward_floors_a_negative_sum`, `parameter_gradients_match_finite_differences`, `input_gradient_matches_finite_differences`.
- **Restored:** the file matched `HEAD` again (`git diff --quiet`), and the full crate suite passed: 151 passed, 0 failed.
