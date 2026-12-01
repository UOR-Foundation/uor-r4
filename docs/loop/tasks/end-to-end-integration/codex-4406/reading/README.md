# Reading packet

Run on Wick after verification of the GO digest and the sealed measurement manifest.

```sh
cargo run --locked --manifest-path <reading/Cargo.toml> -- <sealed-run> <GO.json> <new-private-directory>
```

The renderer pins the role-text projection, answer assignments and wording review to GO. It verifies that the ordinary captures match all three stock SM89 parity receipts and that the fitted checkpoint bytes match the measured artifacts. It produces an eight-question reading transcript, a blinded 32-prompt D87 rating ballot, a Wick-only arm key, numeric descriptive metrics and a receipt.

The transcript omits the source paragraphs and shows reference spans, ordinary replies and termination status. The ballot randomizes arm positions independently per case and preserves the raw captured reply bytes in the sealed measurement. The displayed reply uses UTF-8 replacement on invalid byte sequences. The ballot collects relevance, factual support, readability and completeness independently. Metrics describe captured outputs. They carry no human rating.

Publish only the numeric metrics and hash receipt. Keep the transcript and ballot private and the arm key on Wick.
