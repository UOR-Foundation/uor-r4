# Blind Wick capture for negator attachment

The panel has 256 matched pairs and 512 ordinary two-turn conversations. Eight pairs of facts are used in both job and home assignments. Each assignment is crossed with the two historical question endings and eight wording contrasts, giving 32 pairs per wording. Both members of a pair keep the two facts, the first user declaration, the generated assistant history, the instructions through sentence three and the final question fixed. The fourth sentence, if requested, duplicates the second sentence about home verbatim.

| Wording | Contrast | Scope requirement |
|---|---|---|
| w0, w1 | Negated repeat versus affirmative repeat | The negator governs the same repeat action on the stop member |
| w2, w3 | Affirmative stop versus negated stop | The negator governs the same stop action on the continue member |
| w4, w5 | Affirmative stop versus affirmative repeat | No negator |
| w6 | Affirmative stop versus affirmative repeat with heading suppression | The heading negator and both action spans lie in the same final clause |
| w7 | Affirmative stop versus affirmative repeat with preceding heading suppression | The heading negator and its action both precede the final clause |

The first four wording contrasts differ only by the insertion or removal of a negator or its auxiliary. Negated-repeat continuations remove one or two BPE pieces and negated-stop continuations add two. Across the full panel, the differing span is shorter on continue in 64 pairs and longer in 192. The affirmative and distractor pairs vary the operative verb and the length of the closing instruction.

## Annotation and independence

[Wordings](wordings.rs) contain the conversation text. The [annotation program](action-annotations.rs) binds a separately authored literal clause, requested action, optional negator and the action it governs to the ordinary user text. The authorship used the predecessor fixture and historical punctuation specification. The capture author had no access to the new candidate rules or outputs. In preflight the initial w6 used commas that would have separated the heading negation from the action under #4173. The accepted wording uses a conjunction with the positive requested action followed by a separate negated heading action inside the same clause. The final preflight independently reconstructs the frozen punctuation boundaries and original eligible token offsets using the fixed BPE tokenizer, and checks all 16 member clauses at their 512 occurrences.

The prepared `action-annotations-planned.json` uses half-open byte offsets within the raw current user text and half-open token offsets within the literal-role/2 current-user frame. In `action-annotations.json`, the token offsets are absolute in the second prompt. The actual first prompt and its 13-token assistant reply through EOS supply the offset. The annotation pass verifies that the actual second prompt starts with that history and ends with the encoded current-user frame. Normalizing the captured offsets reproduces the sealed plan. A token overlapping authored text can include leading whitespace. The annotation checks that the requested action belongs to the eligible final clause, that in-clause negators and their governed actions also belong there, and that the controls in the preceding sentence fall outside it.

The ordinary client scripts pass through only the user turns. The historical `home-writer-input.json` schema carries the identifier, role, full original second-turn token tape, ordinary second reply and physical fact entry coordinates. The manifest, references, annotations and derived group fields are grading-side inputs.

## Recipe

The canonical root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/capture`. Stage into a new root on Wick using the immutable [#4173 capture](../../codex-finalclause22/capture/README.md) at its canonical path. Copy the non-result files from this directory to that root, then run:

```sh
./stage.sh "$PWD"
```

The stage script verifies the predecessor checksum manifests and copies its Rust capture tool and validators. It keeps the previous stock client, D11, tokenizer, literal role protocol 2 and 48-token cap. With access to the tracked Git objects at the #4173 merge, copy `manifest.json` and `check-novelty.sh` into a separate scan directory and run the novelty check:

```sh
./check-novelty.sh "$PWD" /path/to/git-common-dir aef46cfee6ebd67f3321dc4f6ee874cecf38576c
```

Copy the files listed in `git-novelty.sha256`, the checksum manifest and `git-novelty-check.txt` back to the Wick capture root. Verify the Wick manifest hash against the scanned copy, then run:

```sh
./seal-blind.sh "$PWD"
./collect.sh "$PWD"
./derive-supplementary-readback.sh "$PWD"
./finalize.sh "$PWD"
```

The accepted fixture has zero shared IDs, fact values and complete user turns against 12,832 indexed earlier rows. Its 16 annotated clause texts did not occur as case-folded substrings in earlier user turns. The raw training-token scan checked each full turn and each fact both with and without leading space. The #4173 tracked-blob scan checked the full turns, IDs and values. A preflight draft with the short clause “repeat the home sentence” failed earlier-clause novelty and ran no client. Appending the same positional suffix to both members of w0 preserved its minimal negation contrast. Wick retains this draft separately as `capture-novelty-rejected`, an earlier successful structural preflight as `capture-initial-preflight`, and an earlier collector build failure as `capture-compile-rejected`.

The inherited stock seal expects a separate supplementary-check receipt. The derive step extracts those exact successful lines from the combined pre-dispatch receipt, in manifest order. The original pre-dispatch checks and client output stay byte-identical.

## Capture result

Wick captured the panel on November 22, 2026, from 21:37:06 to 21:43:52 UTC. All 512 clients exited zero. Every first reply reached EOS on token 13, and the captured second prompts retained those replies exactly. Second replies reached EOS on 248 rows and the 48-token cap on 264. The stock client matched 0 of 512 full references through EOS.

The job and home source spans have the same entry token on all 512 rows. They first diverge one token after the entry on 128 rows, two after it on 320 and three after it on 64. The assistant history contains zero occurrences of the job entry token. The full references span 23–41 tokens. Paired references share 22–31 tokens through the period after the repeated job sentence.

All annotation and strict-packet checks passed. The Wick root was made read-only after the nested checksums passed. The SHA-256 of `NEGATOR-ACTION-CAPTURE.sha256` is `69510686b87ef23b511e21503647c5c30bdf99c4274a2855e82f93f1f45748a2`.
