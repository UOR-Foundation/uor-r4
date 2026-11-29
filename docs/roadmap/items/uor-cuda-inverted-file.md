---
id: uor-cuda-inverted-file
title: Package a standalone UOR inverted-file CUDA example
milestone: research
area: mechanism
status: done
open_to: lab
needs_gpu: false
depends_on: []
done_class: host
scope: [projects/uor-cuda-inverted-file/**, docs/labs/uor-cuda-inverted-file/**, docs/loop/tasks/uor-cuda-inverted-file/kimi-1/**, docs/loop/tasks/uor-cuda-inverted-file/kimi-2/**, docs/loop/tasks/uor-cuda-inverted-file/kimi-3/**, docs/harness/prep/uor-cuda-inverted-file-sm120-2026-11-01.md, docs/harness/prep/uor-cuda-inverted-file-performance-2026-11-01.md, docs/superpowers/specs/2026-10-31-cuda-inverted-file-package-design.md, docs/superpowers/plans/2026-10-31-cuda-inverted-file-package.md, docs/superpowers/plans/2026-11-01-cuda-public-readiness.md, docs/roadmap/items/uor-cuda-inverted-file.md, docs/roadmap/README.md, docs/roadmap/issues.json]
---

## Why it matters

The CSR bucketed writer and PTX admission gate are the most transferable parts of UOR-R4's custom CUDA work. A small independent package lets others evaluate an exact integer inverted-file index and a mechanical instruction-budget check without adopting the model or its artifact schemas.

## What is missing

Nothing remains for this item's declared packaging and evidence scope. **Host correctness, clean-consumer validation, corrected two-card/two-driver measurements, independent corrected replication, and fresh exact-head review are complete at their declared scopes.** Final source `719a9a786` passes 504 correctness rows and 240 records on RTX 5090/580.178.04 and RTX 4090/580.95.05; the independent RTX 5090/595.71.05 rerun also passes with verified evidence. PR UOR-Foundation/uor-r4#3489 merged with fresh APPROVE records; earlier attempts remain rejected. Actual versioned releases are tracked separately by #123, and no upstream acceptance is inferred.

## Done when

- Admission rejects forbidden instructions and inventory drift, with comment handling and negative controls.
- CPU and CUDA behavior match for CSR build/update/probe/full-scan where a compatible GPU is available; otherwise CUDA compilation and execution are explicitly NOT_RUN.
- The 64-move incremental update matches a fresh build, and non-root endpoints, stale/corrupt CSR, over-pruning, and tie cases are covered.
- The standalone package builds from a clean copy with no UOR-R4 dependency, and README, provenance, evidence, and NOT_RUN scopes are accurate.
- A fresh exact-head review approves protected delivery. No release or NVIDIA submission occurs in this unit.

## How to start

- Implement `projects/uor-cuda-inverted-file` from the approved design and plan.
- Keep `crates/**`, model artifacts, API/worker/engine code, `.github/**`, and Claude paths out of scope.
- Run host tests and a clean-clone build before review. Additional hardware benchmarking is a separate pre-registered unit.

## Rules that apply

- **Preservation:** no model, artifact, Claude, API/worker/engine, generated binary, or production deployment changes.
- **Evidence:** no general exact-kNN, performance, portability, energy, Faiss-comparison, or language-capability claim.
- **Rust first/CUDA C++:** no Python or new third-party dependency; CUDA C++17 and Make are sufficient.

## Sources

- Issue #118 and `docs/labs/uor-cuda-inverted-file/`
- `crates/uor-r4-discrete/src/bucket_source.rs` and `build.rs`
- `docs/labs/m1-faster-writer/README.md`
- `docs/superpowers/specs/2026-10-31-cuda-inverted-file-package-design.md`
- `docs/superpowers/plans/2026-10-31-cuda-inverted-file-package.md`
