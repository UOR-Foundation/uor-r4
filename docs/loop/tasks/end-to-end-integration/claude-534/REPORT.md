# claude-534 REPORT: a float-trained ternary model writes TinyStories from an integer XOR/popcount server; it does not chat yet

7 Dec 2026. All numbers are from run files on Wick under `/mnt/plexpool/uor-r4-archive/c534/` (named per section). Text was read by eye. State as of the first chat-corpus run (chat1); later runs are added as amendments.

## Failures and limits first

1. **Chat: 0 of 8 everyday prompts answered**, from the integer server and from the float model, greedy and no-repeat-trigram decode (`runs/chat1/int-new.txt`, `decode.txt`). The replies are the chat corpus's surface forms: bold markdown lists, boxed LaTeX, "Answer: A". Told facts are not returned. 13 of 16 greedy decodes run to the 200-token cap. The run saw 51,099,648 tokens, 6.9% of the 737,542,620-token stream.
2. **The integer server is not text-identical to the float model.** Same next token at 254 of 256 positions on the port's weights, 220 of 225 on TinyStories run 2, 217 of 220 on chat1. One different pick sends a greedy decode down another path: text is identical in 2 of 10 decodes (run 2) and 3 of 16 (chat1). Largest logit difference 0.186 (run 2) and 0.429 (chat1).
3. **TinyStories text has faults.** Greedy float decode loops on 1 of 5 openings in run 2; one story is nonsense ("I can use this hole to get the hole"); stories contradict themselves.
4. **Runs 1 and 2 read the token files' 64-byte header as 32 tokens** (first id 20309, outside the vocabulary). Whether a training window covered them is not known; the logs show no error. Fixed with two tests in eb8cf2be; chat1 ran with the fix.
5. **Run 1 died** of GPU out-of-memory at the step-3000 evaluation; fixed in 9cc51e4a (free the step's tensors and save before evaluating). GPU memory also creeps upward during a run (18.0 GB to 23.4 GB in chat1, `runs/chat1/gpumem.log`); cause not found.
6. **The Rust trainer is slower than the PyTorch port and needs more memory:** about 20,600 tokens per second at batch 24 against the port's about 28,300 at batch 48 (76,394,496 tokens in 2,702 s, port log). f32 only; candle has no mixed precision.
7. **Speed is measured on Wick's desktop CPU only.** The 1,014 to 1,094 tokens per second of the server are with `-C target-cpu=native` on a Ryzen 9 9950X, one thread; the default build gives 309 to 313. The printed rate is prefix plus new tokens over the whole decode time. No laptop and no browser (WebAssembly) measurement exists.
8. The tests for the header fix and for record-start windows were not run with the fix set aside. The held-out numbers below use the project tokenizer and are not comparable one to one with the port's (own tokenizer).
9. This unit's first code was written before its ORDER file.

## Gates

- **Gate G** (CPU): finite-difference gradient checks and the overfit check pass (`log/`).
- **Gate F:** the Rust forward pass on the port's trained weights gives loss 0.5813794 (f64) and 0.5810095 (f32) against the port's 0.581217; same next token on 8 of 8 checked positions, largest logit difference 0.066 (`serve/gateF-*.txt`).
- **Server parity on the port's weights:** same next token as the Rust float model at 254 of 256 positions, mean absolute logit difference 0.0067, largest 0.27 (`serve/compare-*.txt`).

## TinyStories, project tokenizer (run 2)

Batch 24, sequence 256, 8,445 steps, 2,520 s, 51,886,080 tokens, checkpoint sha256 e5355509..., export 15,929,760 bytes sha256 b2f879a0... (`runs/run2/`). The model has 31,507,456 parameters (the port's count). Held-out (512 windows): loss 0.5182, next-token accuracy 61.27%. The port's own run ended at 0.5437 and 59.28% after 76.4M tokens of its own tokenization.

Integer server, no-repeat-trigram decode, forced start " Tom and his dog went to the park.", stops at the end token after 168 new tokens:

> Tom and his dog went to the park. They saw a big tree with many leaves. Tom wanted to climb the tree. He was very excited.
> "Come on, Tom, let's go!" said his mom. Tom was happy. He ran to the tree and started to climb. He climbed up the tree, but he was not careful. He fell down and hurt his knee.
> Tom cried. He cried. His mom came to help him. She said, "Don't worry, Tom. I will help you." She took Tom's hand and they went home. Tom's mom was not mad. She was not angry. She hugged Tom and said, 'It's okay, Tom."
> Tom felt better. He learned to be more careful when playing. He also learned to listen to his mom and dad. He knew that he was a good boy.

With that decode all five openings end at the end token in both the float model and the integer server. For comparison, the claude-532 runs on the same corpus and tokenizer: no model wrote a story that holds a thread in any decode mode.

Where the trainer's time goes (batch 24, `log/profile-gpu.txt`): forward 86 ms, loss 44 ms (the entmax threshold 29 ms of it), backward 154 ms, optimizer 21 ms. The prefix-scan recurrence is 1.64 times faster per step than the plain loop.

## Chat corpus (chat1)

Started from run 2's weights; proto2 TRAIN stream, held-out the same corpus run's DEV-tune file; batch 24, sequence 256, 8,317 steps, 51,099,648 tokens; checkpoint sha256 ef247847..., export sha256 5e61e29e... (`runs/chat1/`). Held-out loss 0.5318, next-token accuracy 59.75%.

Integer server, greedy:

> **Hello!** Here's a **classical-class**: **"I'm not a **classical**, but I'm not a **confidence**. I'm a **confidence-based**, not a **context-dependent**. [...]

> **What is the capital of France?** The **construction** is the **construction** (e.g., **production**). - **Choose the **product** (e.g., **production**). [...]

> **Tell me a short story about a dog.** **Answer: A** **Answer: A** **Answer: A** **Answer: A** **Answer: A**

The held-out accuracy is close to the TinyStories one while the replies are useless: the measure counts every next token of long assistant text and does not measure answering.

## What this does and does not show

Shown: a model trained in float with straight-through ternary weights, served with integer adds, shifts, popcounts and an integer square root, writes simple coherent stories, at about a thousand tokens per second on one desktop CPU thread from a 16 MB file. Not shown: chat, or any reply to an everyday prompt. Not separated for the chat failure: training budget (6.9% of one pass), model size (31.5M parameters), and the window sampling. On the last: the trainer draws 256-token windows at random offsets and resets the recurrent state at each window (read from `crates/uor-r4-ste-train/src/main.rs` and `model.rs`), while records are about 1,400 tokens, so few windows hold a question with the start of its answer. That this matters is an inference, tested next.

## Also in this pull request

- `crates/uor-r4-discrete` builds and passes its tests again: code that #4136 and #4139 dropped from `corpus_train.rs` and `training.rs` is restored from the commits before them; `kin-probe` and the `native_bind_train` example, whose library code is absent since #4139, are gated behind a named feature and left in place; the driver source pin is recomputed. The restored hunks are the reverse of those two commits' diffs for these files; they bring back the 4,096-row validation message and the `batch_in_order` path that the crate's own tests expect.

## Review

One fresh-context review of the diff: CHANGES NEEDED, applied. The dependency guard now also reads every Rust source (so `include!` and `#[path]` uses are caught) and checks that the root manifest names the trainer only under `exclude`; a probe file naming the trainer in another crate makes the test fail. The server computes its norm, gate and gated product in 128-bit integers, refuses a weight scale out of range and mask bits past a row's inputs, and refuses an id file of the wrong length.

## Next

chat2: the chat training continues in 42-minute segments with half of the windows starting at a record start, the eight prompts decoded after each segment.
