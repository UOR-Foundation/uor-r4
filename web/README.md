# web

`web/studio/` holds the Studio: a clean editor, chat and model-source page (`index.html`, `index.css`, `assets/js/`), the wasm worker, the build/publish helpers and the verification harnesses, plus the standalone geometry explorer (`geometric_prime_router_webapp.html`). It is the repository's web client; see [`docs/products/web-client.md`](../docs/products/web-client.md) and [`web/studio/README.md`](studio/README.md) for the current state, the build recipe and the limitations.

The WASM bundle, the demo stack, the tokenizer, the page-load/worker/parity checks and the publish step are one command (`web/studio/build_serve_wasm.sh`) plus the publisher (`scripts/studio/build-and-publish.sh`, dry run by default; `--push --yes` publishes). The published site is served by [`docs-site.yml`](../.github/workflows/docs-site.yml): the book is at the root and the Studio at `/studio/`; the workflow preserves an existing `studio/` directory, so a manual publish persists across later book deploys. `.github/**` is an owner path: the workflow change that would build the Studio automatically is proposed in the unit's REPORT, not applied. The old `deploy.yml` job remains disabled (D36).

## Build the WASM bundle and verify the Studio worker locally

Build the `crates/uor-r4-integer` WebAssembly bundle (features `reader-serving,butterfly-v4-serving`, which include `serving-wasm` and add the question reader's reply plus Butterfly V4 chat serving) into the gitignored `web/studio/pkg/` directory, generate the deterministic synthetic stack fixture (`synthetic-stack.lut`), and run the automated Studio worker verification and D11 instruction audit:

```sh
export CARGO_PROFILE_RELEASE_LTO=thin
# The scalar build, for browsers without WASM SIMD128, then the SIMD128 build.
RUSTFLAGS="-C target-feature=-simd128 -C link-arg=-zstack-size=8388608" wasm-pack build crates/uor-r4-integer --target web --no-opt --out-dir ../../web/studio/pkg --out-name uor_r4_integer_scalar -- --features reader-serving,butterfly-v4-serving
RUSTFLAGS="-C target-feature=+simd128 -C link-arg=-zstack-size=8388608" wasm-pack build crates/uor-r4-integer --target web --no-opt --out-dir ../../web/studio/pkg -- --features reader-serving,butterfly-v4-serving
unset CARGO_PROFILE_RELEASE_LTO
~/.cargo/bin/cargo run -p uor-r4-integer --features serving-wasm --bin mk-synthetic-stack -- 5 web/studio/pkg/synthetic-stack.lut
node web/studio/verify_studio_worker.mjs
UOR_INTEGER_KERNEL=scalar node web/studio/verify_studio_worker.mjs   # the same checks on the scalar build
node web/studio/verify_wasm_simd_parity.mjs   # SIMD128 and scalar kernels are bit-identical
node web/studio/verify_studio_page.mjs   # static page-load references; --strict-router also covers the demo page
node web/studio/verify_studio_page_load.mjs   # runtime page-load trap in headless Chrome; --strict-router also requires the demo page clean
python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --butterfly-v4 --call-graph --tap
```

Then serve `web/studio/` with any static file server and open it in a browser:

```sh
ruby -run -ehttpd web/studio -p 8000   # then open http://localhost:8000/
```

## Check the question reader against the command line

The answering artifact (schema `uor-r4.lut-discrete-question-reader/1`) is not in the repository. Since 30 November 2026 it is public in the Hugging Face repository [`caseyallard/uor-r4-m2-question-reader`](https://huggingface.co/caseyallard/uor-r4-m2-question-reader), with its tokenizer and a model card. These checks read local copies of the artifact, its parent, the tokenizer bound to the parent and a panel of `{prompt, reference}` rows, and reach no public address:

```sh
node web/studio/verify_reader_browser.mjs page --artifact A.d11 --panel panel.json --tokenizer tokenizer-seed-1.json --out browser-page.json
node web/studio/verify_reader_parity.mjs --artifact A.d11 --panel panel.json --parent seed1.d11 --cli path/to/question-reader-d11 --tokenizer tokenizer-seed-1.json --browser-report browser-page.json
node web/studio/verify_reader_browser.mjs studio --dist web/studio/dist --artifact A.d11 --panel panel.json --tokenizer tokenizer-seed-1.json --rows 8
```

The first runs the parity page in headless Chrome and writes its report. The second compares the reply ids of the command line, the engine under Node, the Studio worker under Node and that Chrome report, and fails on any differing id; it also fails when the Chrome report was made with another engine, glue or worker file than the ones it ran itself. The third drives the built Studio's Home Chat in headless Chrome.

Both Chrome runs fail on an HTTP or WebSocket request from the page's browser context to anywhere but its own origin, by two counts. The page runs in a browser context of its own, whose proxy for every address, loopback included, is the script's file server: it serves its own origin, writes any other request down and forwards nothing. The DevTools request log covers the pages, their frames, their dedicated workers and the Studio's service worker; a target that refuses the log fails the run, and the log does not reach a shared worker. Three probes must show up as required before a zero is believed: a request to an address that is not loopback and one to another loopback port, each in both counts, and a shared worker's request to that port, at the proxy. Neither count sees UDP, and a window opened by the page was not tried. What Chrome asks for on its own account goes to a second listener and is counted apart; three Chrome features that would otherwise use the page's context are turned off by flag, and the script's comments name them.

A Studio built from this source lists `uor-r4:m2-question-reader` and reads its two files, `m2-question-reader.d11` and `tokenizer-seed-1.json`, from that repository on the first message to the reader. The public Studio page lists the reader only once a publish has been made from a `main` that holds this entry; pull request 237 records that publish. Both addresses name one commit of it, and the load checks each file's SHA-256. A same-origin or loopback folder that serves the two files is read in place of the public address: open the Studio with `?readerMirror=<folder>/`. The Chrome check of the Studio uses such a folder, so it does not test the public address. None of these checks runs in CI.
