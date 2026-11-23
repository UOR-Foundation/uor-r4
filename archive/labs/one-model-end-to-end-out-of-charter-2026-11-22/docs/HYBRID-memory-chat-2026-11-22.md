# Hybrid chat: a 14B language model + the exact memory (22 Nov 2026)

## The product

`scripts/hybrid_chat.py`: every user turn goes to the exact nine-attribute memory first.

- A fact statement is written (`noted`).
- A fact question with a stored value is answered **exactly**, without the language model.
- A formed address with no value abstains (`I don't know that.`).
- Only a turn the memory cannot address goes to the language model.
- The model's system prompt carries the store's facts, so open conversation can refer to them.
- The model's dialogue history is bounded; the facts are not.

Language layer: **Qwen2.5-14B-Instruct Q4_K_M** (8.4 GB) on the RTX 4090 through `llama-server`,
8,192-token context, ~10.3 GB VRAM. It is a capable open-weight model, not Opus.

## The simple conversation

`example-hybrid-chat.txt`:

```
user: Dana works as a nurse.
assistant: noted.
...
user: What does Dana do for work?
assistant: a nurse
user: Dana works as a pilot now.
assistant: noted.
user: What does Dana do for work?
assistant: a pilot now
user: What is Dana's favourite colour?
assistant: I don't know that.
user: Dana moved to Oslo.
assistant: noted.
user: Where does Dana live?
assistant: Oslo
user: Tell me about Dana and Tomas in two sentences.
assistant: Dana is a pilot who lives in Oslo, and her neighbor Tomas drives a Volvo and was born in March.
```

The model alone answered the recent facts correctly too, because they were still in its context; that
transcript does not show the memory's value.

## The stress conversation

Five facts, then forty unrelated turns (the model's history is bounded at 6,000 characters), then the
early facts are asked again.

| question | hybrid | model alone |
|---|---|---|
| Where does Alice live? | **Paris** | “Alice in Wonderland… Oxford” |
| Where does Albert live? | **Warsaw** | “not a specific character” |
| Where does Alexandra live? | **Vienna** | “could live anywhere” |
| Tell me about Alice and Albert | “Alice lives in Paris, while Albert resides in Warsaw” | Alice in Wonderland; Albert undefined |

The model's window no longer held the facts; the store did. The hybrid answered exactly and the
model-only run confabulated. This is the reason for the memory layer: **facts outlive the context
window, and a fact question never depends on the model's recall.**

## Limits

- The language layer is 14B-class, not Opus. A larger open-weight model (a 32B Q4 fits a 24 GB card
  tightly; a 70B needs offload or more VRAM) is the next language upgrade, not a frontier claim.
- The memory covers nine attributes. A fact outside them is an ordinary model turn and can be
  invented; the hybrid does not claim exactness there.
- The facts list in the system prompt grows with the store; at hundreds of entities it competes with
  the model's context. The routing still answers direct fact questions without the prompt.
- One conversation per process; `/reset` clears it.

## Run

```sh
# server (already running on this machine)
LD_LIBRARY_PATH=/home/callard/local-ai/src/llama.cpp/build/bin \
  /home/callard/local-ai/src/llama.cpp/build/bin/llama-server \
  -m /home/callard/local-ai/models/qwen2.5-14b-q4/qwen2.5-14b-instruct-q4_k_m-00001-of-00003.gguf \
  --host 127.0.0.1 --port 8088 -ngl 99 --ctx-size 8192 --threads 8 --alias qwen2.5-14b

# hybrid
python3 scripts/hybrid_chat.py \
  --memory-chat local/probe-target/release/memory-chat \
  --artifact runs/20261122-slot-name/L6-ask-s2-slot70.uorlut \
  --tokenizer runs/20261122-slot-name/tokenizer-8k.json \
  --endpoint http://127.0.0.1:8088/v1 --model qwen2.5-14b \
  < docs/labs/one-model-end-to-end/example-hybrid-chat.txt

# model alone, same conversation
python3 scripts/hybrid_chat.py --lm-only \
  --endpoint http://127.0.0.1:8088/v1 --model qwen2.5-14b \
  < docs/labs/one-model-end-to-end/example-hybrid-chat.txt
```

The memory interface is `memory-chat --json`: one JSON object per turn with the action, the entity,
the attribute, the value, and the current facts. The language model never overrides an exact answer.

## Why this path

The one-day scaling probe (`PROBE-scaling-2026-11-22.md`) refuted the no-matmul training path: at
6.3 M parameters it was 2.80 bits worse and 31× slower than a matched transformer. The capability
path is a proven open-weight model for language plus the exact memory for facts; the memory product
stays as it is (45/64, 21–0 against the best constant).

## Superseded as the general path

This document describes the **scaffold**: a nine-attribute tagger in front of the exact store, which
can only remember the nine attributes. The generalized replacement is
`GENERAL-memory-tool-2026-11-22.md`: an open-relation store (`open_memory.rs`, `open-memory`), a
model that chooses every write with a grounding guard, and 9/9, 8/8 and 6/6 against the model alone
on three suites. The numbers above remain the record for the closed product and for `memory-chat`.
