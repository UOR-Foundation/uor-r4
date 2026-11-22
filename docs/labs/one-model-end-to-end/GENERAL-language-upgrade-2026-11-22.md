# The language upgrade: a 35B in place of the 14B

22 November 2026. Status: measured, decision recorded. The larger model buys nothing here and costs
2.3x the time.

## What was run

The 35B was already on the machine: a 26.5 GB Q5 mixture-of-experts model with 3B active parameters.
It does not fit 24 GB of VRAM whole, so the attention stays on the GPU and eight layers of experts run
on the CPU (`-ncmoe 8`). That puts 21.5 GB in use and gives ~90 tokens/s on a single stream, which is
the 14B's speed. Every request disables reasoning tokens (`chat_template_kwargs.enable_thinking`),
because without that the model spends the whole budget thinking and returns empty content.

Same suites, same harness, same fixed `today`, model swap only:

| suite | 14B | 35B-A3B |
|---|---|---|
| memory eval (8 facts, 9 questions) | 9/9 | 9/9 |
| memory stress (6 facts, overwrite, two entities) | 8/8 | 8/8 |
| paraphrase (5 facts, no shared words) | 7/7 | 7/7 |
| two tools (5 facts, 4 events, 10 questions) | 10/10 | 10/10 |
| two tools, wall time | **18.1 s** | 41.2 s |

The 35B is exactly as accurate on every question and 2.3x slower per conversation. Its advantage
would be world knowledge in open conversation, which none of these suites measures; the product this
work serves is exact memory and an exact calendar, and there the extra parameters do nothing.

**Decision: the 14B stays the default.** The 35B remains installed and starts with one command when a
task needs more knowledge than the protocol does.

## Three harness defects the swap exposed

The 35B's first numbers were much worse than the 14B's — 6/9, 7/8, 3/7 — and every one of those
gaps was a defect in the harness, not in the model. Each is fixed and the fixes help either model:

- **Extraction ignored the thinking switch.** `extract_facts` built its own request and never applied
  the extra fields, so the 35B reasoned inside a 400-token budget and returned `{"facts":[]}`. Three
  of eight facts vanished. Fixed by applying the request extras where every request is built.
- **The answering call offered a write action.** A model offered `remember` in the answering phase
  spends the turn writing it, gets "already stored", and writes it again until the loop runs out —
  ending on "I couldn't complete that". The answer call now uses a schema with reads only, so the
  action is not available. This was true of the 14B too; it just happened to stop after one.
- **The two-tool answer loop was constrained to the memory schema**, so `list_events` and
  `next_event` were unreachable and the model could only search memory for a calendar question. The
  agent's answer schema now carries both stores' reads.

A fourth, smaller one: the extractor now says an entity is the subject of a fact and never its value,
which stopped "Blue Lantern" becoming the entity of the project codename.

## What this says about "upgrade the model"

A bigger model did not improve a protocol that was already limited by the harness. Two of the three
defects above would have been blamed on the smaller model if only the 14B had been run: the schema
omission hid calendar actions from a model that can use them, and the write-in-answer loop wasted
turns. The lesson is the project's own: classify instrument before mechanism. The instrument was
wrong; the mechanism was fine.

## Reproduce

```bash
# 14B (the default)
cd /home/callard/local-ai
LD_LIBRARY_PATH=src/llama.cpp/build/bin ./src/llama.cpp/build/bin/llama-server \
  -m models/qwen2.5-14b-q4/qwen2.5-14b-instruct-q4_k_m-00001-of-00003.gguf \
  --host 127.0.0.1 --port 8088 -ngl 99 --ctx-size 8192 --threads 8 --alias qwen2.5-14b

# 35B-A3B, 21.5 GB VRAM, experts partly on CPU
LD_LIBRARY_PATH=src/llama.cpp/build/bin ./src/llama.cpp/build/bin/llama-server \
  -m models/qwen3.6-35b-a3b-ud-q5/model.gguf \
  --host 127.0.0.1 --port 8088 -ngl 99 -ncmoe 8 --ctx-size 8192 --threads 8 --alias big

# either model, any suite
python3 scripts/general_memory_eval.py --model big --no-thinking
python3 scripts/general_agent_eval.py --model big --no-thinking --suite mixed
```

`--model` and `--no-thinking` are on every suite; without them a suite uses the endpoint's first
model and leaves the template alone.

## Knowledge, on twelve objective questions

The accuracy suites score a protocol, so they cannot show what the extra parameters buy. A short quiz
with one verifiable answer each (two anchors, four hard facts, six exact values and arithmetic) was
asked with no tools, thinking disabled, temperature 0:

| model | score | time |
|---|---|---|
| 14B | **12/12** | 0.7 s |
| 35B-A3B | **12/12** | 2.1 s |

The 14B is saturated on this quiz, so it does not rank the models — but it does answer the question
that mattered: on objective knowledge at this level the 35B shows no advantage, and it is three times
slower. A harder quiz would need multi-step reasoning rather than recall, which is a different
measurement from the one the product needs.
