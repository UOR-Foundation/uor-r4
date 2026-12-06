# AR027c.2/3 analytic adjoint and reciprocal negative result
Native isolated optimized Rust: 9/9 tests for both analytic division and cubic reciprocal; 4000 randomized input-gradient comparisons each, max normalized error 0.00665372036, mean approximately 0.00096071. Output clipping masks direct and angular adjoints; exact boundaries use zero derivative convention. Forward unchanged.
Paired benchmark (10000 heads/trial), analytic/reciprocal ns: 527/535, 526/533, 525/533. Retain division: reciprocal slower on this Mac. Historical original median 6164 ns; not an end-to-end speedup.
Reciprocal Q30 Horner cubic 1-u+u²-u³, u=a²/2^30, relative real error <=1/65536 before rounding. Candidate not promoted.
Limitations: isolated module tests, no full crate or training run; near-boundary and extreme-value coverage incomplete. No semantic promotion.
