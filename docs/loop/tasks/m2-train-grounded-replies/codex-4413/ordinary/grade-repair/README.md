# #227 observer identity intake repair

The original single-source grader source stage is private-73-single-source-grade.aeaTXPqV. Its original member manifest SHA-256 is 101a60edafb3fcf103a1b223b099c514d8718ad02eb9990d3bf7a1bfdffaf151. The copied predecessor member manifest records its identity.

The physical readout stage is private-kv-linear-five-arm-v2.oXAmoa8Z, member manifest SHA-256 1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef. It seals sequential.sm89.cubin (338,016 bytes, SHA-256 5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74). The exact producer emitted its raw included bytes in observer_sha256. The old grader compared that JSON array to the expected digest string.

The repair authenticates the separately sealed cubin and accepts either the ideal exact digest string or a JSON integer array with exactly the same bytes. observer-identity.patch contains all source changes. No other grading logic changed. No readout, trained endpoint, or capture was modified.

Build and test on Wick with the included locked vendor sources:

    sha256sum -c --strict --quiet source-closure.sha256
    cargo test --locked --offline --release
    cargo test --locked --offline --release linear::tests::sealed_physical_replay_carries_exact_observer_bytes -- --ignored --exact
    cargo build --locked --offline --release

The opt-in test checks the original sealed training-only readout codex-4413-ordinary-run-6pvoXlfO with member manifest SHA-256 13c781a390f8e4d64fe8f254f039fa09d6f5e32c6adafcb6f560f66a9641bbb0. It reads the five authenticated replay receipts and summary without invoking the grader. The independent metadata join audit checked the frozen capture/projection/trace and parity receipts across 60 rows and stock/null/alias bindings without comparing expected replies. No outcome grading, model execution or GPU work ran for this repair.
