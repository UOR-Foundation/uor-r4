# 4418 source-writer physical stage

This private stage contains the Linux x86_64 host launcher and the exact Rust/CUDA source closure for the registered 4418 finite, fit, and cold-replay commands. It is portable only to a CUDA-driver host with an NVIDIA RTX 4090 (SM 8.9); each release additionally binds the raw device UUID in its GO.

Commands are deliberately separate:

- `released-writer-finite GO SHA FIT SHA` runs only the synthetic physical differential and writes a sealed finite receipt.
- `released-writer-fit GO SHA FIT SHA` requires that prior receipt, opens only the registered fit truth plus target-blind internal input, and writes four bound `UORPW001` bundles.
- `released-writer-cold GO SHA FIT SHA` performs the separately authorized self-fed 16-prompt replay.

All commands verify the running executable and every file in `members.sha256` before CUDA initialization. The fit command uses the physical source decision/carry after checking it against the shared typed host operator. Source election, P4 priors, lexical capture, and writer updates share the one authenticated CUDA primary context. The P4 artifact, tokenizer, packet, reader attachments, GO, and non-author FIT remain external pinned inputs and are not copied into this source stage.

No command has been run while constructing this stage. Host tests exercise parsing, driver/cubin allowlists, schedules, packet refusals, repeated original-ID packing, and CLI gates without loading a model or launching CUDA.
