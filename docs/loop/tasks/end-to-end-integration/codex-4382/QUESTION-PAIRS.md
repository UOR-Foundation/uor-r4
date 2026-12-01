# Natural question pairs in released TRAIN

[codex] The 89-pair treatment roster has **zero same-passage, same-prior-history, different-question pairs**, even when pairing across the original pair assignments. Every registered pair has the same literal final user question and two different passage hashes. Across all 178 sides, there are 178 passage hashes, 178 source dialogue IDs, and 178 exact prior role histories. Consequently there are also zero same-passage, different-question pairs when prior history is ignored.

| Released TRAIN roster | Registered pairs | Sides | Fixed literal question in registered pairs | Distinct exact prior histories | Prior groups with two different final questions |
|---|---:|---:|---:|---:|---:|
| QuAC #4371 treatment | 89 | 178 | 89 | 178 | 0 |
| QuAC #4363 original graph-first TRAIN | 101 | 202 | 101 | 202 | 0 |
| CoQA #4363 strict TRAIN | 3 | 6 | 3 | 6 | 0 |
| CoQA #4363 target-only TRAIN | 76 | 152 | 76 | 152 | 0 |

[codex] The broader QuAC roster includes the treatment subset. The two CoQA rosters are two selections of the same source family. Their counts are reported separately. The exact prior history is the ordered array of original `role/content` objects before the final user message, including the original first user message that carries the passage. Object comparison ignores JSON key order and preserves exact role and content strings. For the 178 treatment sides, passage identity comes from the separately sealed digest of the original passage bytes. The historical CoQA and QuAC checks use exact prior arrays, which already contain passage text, so their zero prior collisions suffice for this comparison without deriving new passage hashes. [Treatment source-rejoin receipt](../codex-4371/evidence/train-intake.json) · [QuAC roster and reconstruction](../codex-4363/evidence/quac/REPLAY.md) · [CoQA selector and receipt](../codex-4363/pairs/README.md)

## Reproduce on Wick

[codex] Run against the named already-released files. These commands print only aggregate counts and digest verification. The #4372 inputs are read from its verified custody packet. The two labeled rosters are projected immediately to causal roles and source identity; answer strings and output targets are never used to form pairs.

```sh
set -euo pipefail
r=/mnt/plexpool/uor-r4-corpus/runs
p="$r/20261128-codex-4372-wick.V02StqkU/custody-Pe5pSGRm/packet"
g="$r/20261128-codex-grounded-margin/pairs"
cd "$p"
printf '%s  %s\n' \
  23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c inputs/role-and-source.jsonl \
  b256b8e577f38e90793292b96a5d240e9eaa0980c08c28831a9ad0228506e584 inputs/source-row-receipts.jsonl \
  04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072 inputs/train.jsonl \
  | sha256sum --strict -c -
jq -n --slurpfile roles inputs/role-and-source.jsonl \
      --slurpfile receipts inputs/source-row-receipts.jsonl \
      --slurpfile tape inputs/train.jsonl '
  def key: [.id,.pair,.side] | tojson;
  ($receipts|INDEX(key)) as $receipt | ($tape|INDEX(key)) as $tokens |
  if any([$roles,$receipts,$tape,$receipt,$tokens][]; length!=178) then
    error("unexpected treatment roster size")
  else
    [$roles[] | . as $row | $receipt[key] as $rc |
      if $tokens[key]==null or $rc==null or .role_messages[0].role!="user"
         or .role_messages[-1].role!="user"
         or (.role_messages|length)!=$rc.causal_messages
      then error("bad causal join")
      else {pair,side,dialogue:.source_dialogue_id,passage:$rc.passage_sha256,
            prior:.role_messages[:-1],question:.role_messages[-1].content}
      end] as $rows |
    if ([$rows[]|[.pair,.side]]|unique|length)!=178 then error("duplicate side")
    else
      {rows:($rows|length), dialogues:([$rows[].dialogue]|unique|length),
       passages:([$rows[].passage]|unique|length), priors:([$rows[].prior]|unique|length),
       fixed_question_pairs:($rows|group_by(.pair)|map(select(length==2 and .[0].question==.[1].question))|length),
       different_passage_pairs:($rows|group_by(.pair)|map(select(length==2 and .[0].passage!=.[1].passage))|length),
       passage_groups_with_multiple_questions:($rows|group_by(.passage)|map(select(([.[].question]|unique|length)>1))|length),
       passage_prior_groups_with_multiple_questions:($rows|group_by([.passage,.prior])|map(select(([.[].question]|unique|length)>1))|length)}
    end
  end'
quac="$g/quac-train/gate/graph-first/reserved/train-pairs.jsonl"
coqa_strict="$g/independent/strict/train-pairs.jsonl"
coqa_target="$g/independent/target-only/train-pairs.jsonl"
printf '%s  %s\n' \
  a268cd3fed9f327b3f7c1a105a3341b0a08513d1328ab72d5e3ec44d0896bbd7 "$quac" \
  8d6f770bd4ad4a55440d2962759c373523a02c7985bb1bbab8e294adf1a9484a "$coqa_strict" \
  634c44914e3a6316a0cf3146bb64340220da3a4aebb85d632e0c0614772cb411 "$coqa_target" \
  | sha256sum --strict -c -
for roster in "$quac" "$coqa_strict" "$coqa_target"; do
  jq -s '
    [.[] | .a,.b | {prior:.role_messages[:-1],question:.role_messages[-1].content,
                    role:.role_messages[-1].role,component:.component_sha256}] as $rows |
    if any($rows[]; .role!="user" or (.prior|length)==0) then error("bad causal input")
    else
      {pairs:length,sides:($rows|length),
       fixed_question_pairs:(map(select(.a.role_messages[-1].content==.b.role_messages[-1].content))|length),
       components:([$rows[].component]|unique|length),
       priors:([$rows[].prior]|unique|length),
       prior_groups_with_multiple_questions:($rows|group_by(.prior)|map(select(([.[].question]|unique|length)>1))|length)}
    end' "$roster"
done
```

## What the available data can support

[codex] QuAC records a human questioner following one sequence of earlier question-answer turns about a Wikipedia passage. Two different turns on that sequence share a passage, but the later turn has additional dialogue history. Transplanting a later human question onto an earlier transcript creates a counterfactual that may remove its antecedent. It would require an independent human answerability and span audit on the revised history before it could serve as supervision, and would still be a separate experimental cohort. The official corpus is distributed under CC BY-SA 4.0. Preserve attribution and source identity if redistributing examples. This inventory examined no official validation, internally reserved question pairs, or whole archived TRAIN file. [QuAC paper](https://aclanthology.org/D18-1241/) · [Official dataset site](https://quac.ai/) · [Project reservation conditions](../codex-4371/eval/README.md#exploratory-held-reservation)

[codex] An exact-pair construction from existing material is a source intake conditional on finding independent human-authored records with the same passage and byte-identical preceding role history. Use the real message arrays from those records. Group by a verified passage digest and exact prior role objects, require two distinct original final questions and distinct original query IDs, and retain original dialogue/turn metadata. Freeze that roster from input-only data before a separate grader requires distinct, byte-authenticated source spans. Any records beyond the released rosters above need their own approved TRAIN-only input manifest and component, question-family, and historical-overlap exclusions. The known 26 internally reserved pairs are a subset of upstream TRAIN, so a file named upstream TRAIN is insufficient authority by itself. Among the inspected releases the exact-pair supply is zero, and no qualifying multi-turn alternative was verified. Pure passage plus empty history can test section-level source localization if someone identifies an independently human-authored same-passage fork, but it cannot substitute for this multi-turn condition.

[codex] The frozen ordinary interface accepts alternating role/content objects and uses `literal_roles_v2` to render an original-ID causal prefix. Enumerate passage-bearing message coordinates and their occurrences on that input, with the final user question distinguished by turn index. Record prefix hash, role/turn, half-open original byte/token ranges, and the emitted original IDs for each occurrence. Leave answer annotations, authority and expected source offsets in the grading path. The #4372 `--source-action` path deliberately takes supplied authority and proves a byte-verified copy intervention. It cannot serve as the blind candidate enumerator. The #4330 whole-turn work is a useful single-turn interface reference; its learned or supplied results do not increase the available natural multi-turn paired denominator. [Ordinary input encoder](../../../../../crates/uor-r4-integer/src/ordinary_p4.rs) · [Supplied source interface](../codex-4372/CLIENT-CHECKS.md) · [Whole-turn prior work](../../written-state-count-model/codex-4330/ORDER.md)

## Released single-turn alternative

[codex] The #4329 SQuAD 2.0 fit cohort **does support a fixed-passage, different-question comparison with one published positive and one published impossible question**. It contains 130 such pairs from 130 distinct paragraph texts and 25 articles. The exact prompt join confirms that both sides preserve the same paragraph followed by one space and their own unmodified human-authored question. The two question IDs in every pair are different, with exactly one positive row per paragraph. Across the whole released fit cohort there are **zero same-paragraph positive/positive pairs with different addresses**.

| Property of the #4329 released TRAIN cohort | Count |
|---|---:|
| Registered positive / published-impossible pairs | 130 |
| Pairs where the positive and the impossible question's plausible-only distractor share the first annotated position | 96 |
| Pairs where those annotations share the entire span | 92 |
| Immediate pairs whose two original prefixes and user bounds match #4330 training inputs exactly | 114 |
| Pairs with one leading space before the positive lexical output, absent from that #4330 fit | 16 |
| Immediate fitted pairs flagged by later passage review | 5 |
| Immediate fitted pairs remaining after the known flags | 109 |

[codex] Each pair is one passage-level component in this released tape. Grouping by article gives 25 components, and five articles contribute exactly one pair. No question group under ASCII lowercase and punctuation splitting occurs across two paragraphs or two articles. These are exact-overlap checks inside the released tape. They do not certify approximate or broader pretraining disjointness. Keep each article, paragraph, and both matched questions together in any new partition. A paragraph-disjoint split within this cohort would still reuse examples that informed the historical fit.

[codex] Published impossible labels propose a **NoRead control**, with no gold answer and an annotated plausible distractor. They do not establish semantic unanswerability: a later passage review flagged five of the immediate TRAIN pairs. The 109 unflagged pairs have not all been independently adjudicated. The #4330 fitted reader selected 2/114 correct TRAIN source openings and won 0/114 strict pairs, with 0/109 after removing the flagged pairs. This is in-sample evidence about a particular opening selector and its abstention rule. Its source grade compares the winner position with the annotated original first position and requires a null winner on the counterpart. Panel preparation separately binds the token at that position. The grade does not measure full-span election. The 16 delayed pairs were absent from the #4330 immediate fit, which does not establish independence from other training or prior study use. [Released SQuAD supply](../../written-state-count-model/codex-4329/supply/README.md) · [TRAIN label adjudication note](../../written-state-count-model/codex-4329/evidence/label-review.md) · [Historical fit](../../written-state-count-model/codex-4330/REPORT.md) · [Exact source grader](../../written-state-count-model/codex-4330/run/source-grade.jq)

[codex] The #4375 SQuAD supplement published an aggregate source census, with 511 same-site proper-prefix opportunities among anchored TRAIN annotations and zero whose shorter answer ended in a period. Its candidate list is empty. No SQuAD examples from that census entered the release fit. The separately released three QuAC fit pairs use the same source occurrence with short and long answers, and both the questions and earlier histories differ within every pair. Those data address how generation continues at an already supplied source, rather than how two questions select different sources in the same history. The present audit used the published #4375 aggregates and report without opening the full raw census input or any reserved cases. [Supplement aggregate](../codex-4375/supplement/supply.json) · [Release experiment](../codex-4375/REPORT.md)

[codex] The SQuAD fit cohort can be used for a bounded **single-turn, fixed-passage positive / NoRead instrument check**, with the known-label flags and historical exposure declared. A new semantic result requires passage-level confirmation of the negative label. A two-positive, different-address test requires additional released human questions about the same exact paragraphs or another authorized cohort. The SQuAD examples have no preceding dialogue and cannot fill the genuine multi-turn gap.

### Reproduce the single-turn join on Wick

```sh
set -euo pipefail
r=/mnt/plexpool/uor-r4-corpus/runs
s="$r/20261127-codex-whole-turn-census/supply-v1"
f="$r/20261127-codex-whole-turn-fit/panel-v1/train.jsonl"
cd "$s"
printf '%s  %s\n' \
  c248dcc6b924561180488bfb03a5e086038cae25c1e44a1b6bb39787f7ee8ab9 train-prompts.jsonl \
  5a37a98929535b0a829c7b4bb50146fc7dece1650a652d947dbc2f83456cbe88 train-truth.jsonl \
  6ecf447629ee5a4f103b38f3046afc1693f5ed6b37ef893a2d20509392ef9b01 "$f" | sha256sum --strict -c -
jq -n --slurpfile truth train-truth.jsonl --slurpfile prompts train-prompts.jsonl --slurpfile fitted "$f" '
  def question_key: ascii_downcase | gsub("[^a-z0-9]+";" ") | gsub("^ +| +$";"");
  ($truth|INDEX(.case_id)) as $tr |
  ($prompts|INDEX(.case_id)) as $pr |
  ([$fitted[]|select(.case_id|startswith("squad-train-"))]
    | INDEX(.case_id|ltrimstr("squad-train-"))) as $fit |
  ["5a7b67b621c2de001afe9fd6","5ad4f0d05b96ef001a10a6f2","5a5ad4db9c0277001abe71ce",
   "56de7016cffd8e1900b4b8c8","5a5ab76c9c0277001abe714b","56f75185aef2371900625b0c",
   "5ad4c5ed5b96ef001a10a009"] as $flag |
  if ($truth|length)!=260 or ($tr|length)!=260 or ($pr|length)!=260 or ($fit|length)!=228 then
    error("unexpected roster size")
  else
    [$truth[] | . as $row | $tr[.paired_with] as $peer |
      ($pr[.case_id].prompt|rtrimstr(" "+$row.question)) as $text |
      if $text==$pr[.case_id].prompt or $peer.paired_with!=.case_id or
         .article!=$peer.article or .paragraph!=$peer.paragraph or
         .passage_sha256!=$peer.passage_sha256 or .question==$peer.question or
         $text!=($pr[$peer.case_id].prompt|rtrimstr(" "+$peer.question)) or
         .is_impossible==$peer.is_impossible or (.gold_source!=null)==.is_impossible or
         ($fit[.case_id]!=null and ($fit[.case_id].prefix!=.prefix or
                                  $fit[.case_id].user_bounds!=.user_bounds))
      then error("invalid passage, pair, or fitted input")
      else {pair:([.case_id,.paired_with]|sort),text:$text,passage:.passage_sha256,
            article,question,positive:(.gold_source!=null),fit:($fit[.case_id]!=null),
            flagged:any($flag[]; .==$row.case_id or .==$row.paired_with),
            same_first:.same_first_position,same_span:.same_annotated_span}
      end] as $rows |
    ($rows|group_by(.passage)) as $passages |
    ($rows|group_by(.pair)) as $pairs |
    {rows:($rows|length),pairs:($pairs|length),passages:($passages|length),
     exact_passage_texts:([$rows[].text]|unique|length),
     articles:([$rows[].article]|unique|length),
     max_rows_per_passage:($passages|map(length)|max),
     passages_with_two_positives:($passages|map(select((map(select(.positive))|length)>1))|length),
     same_original_start:($rows|map(select(.positive and .same_first))|length),
     same_span:($rows|map(select(.positive and .same_span))|length),
     full_pairs_in_4330_fit:($pairs|map(select(all(.[];.fit)))|length),
     flagged_pairs:($pairs|map(select(any(.[];.flagged)))|length),
     unflagged_fit_pairs:($pairs|map(select(all(.[];.fit) and (any(.[];.flagged)|not)))|length),
     full_pairs_outside_4330_fit:($pairs|map(select(all(.[];.fit|not)))|length),
     singleton_articles:($rows|group_by(.article)|map(select(length==2))|length),
     question_groups_crossing_articles:($rows|group_by(.question|question_key)|
       map(select(([.[].article]|unique|length)>1))|length),
     question_groups_crossing_paragraphs:($rows|group_by(.question|question_key)|
       map(select(([.[].passage]|unique|length)>1))|length)}
  end'
```
