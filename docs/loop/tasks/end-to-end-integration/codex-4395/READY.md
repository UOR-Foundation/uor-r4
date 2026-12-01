# [codex] Complete-answer experiment preflight

[codex] The 16-row sealed roster is feasible within the 32-proposal cap. Correct replay scores 16/16 and exchanged replay scores 0/16. Across all three previous checkpoints, 48/48 ordinary and device baseline captures matched and all 48 missed the first token and capped. These are historical captures. The two complete-answer fits have not contributed to those numbers.

[codex] The locked offline CUDA build on Wick used NVCC 13.1.115. The rebuilt device binary hashes to the canonical SM89 cubin, contains SASS, and has no embedded PTX. The trainer passed two host tests and reproduced the registered plan byte for byte from the read-back inputs. A portable planted finite check exercised the same interventions as the physical gate. The label-only change left causal state identical, changed 12 gradient words and changed four applied weight words. Removing the two EOS terms changed 758 gradient words and 275 applied weight words. The opening-only control was invariant. This numerical witness supports using this fixture on the GPU. Physical gradient, fit, teacher and self-fed results remain pending.

| [codex] Reproduced item | SHA-256 |
|---|---|
| Complete-answer plan | `df32184510d38988817f965beb63b71b638a6c86f0e964b7d276a5cbaf11aabf` |
| Independent fitness review | `b08fdb9feba796ea2f2d354c501e13fc257df2a637c5180eebf6f49edb1adeb3` |
| AOT trainer | `8c1d07ed02ea8a9970878546972e26b8b6cea978099c564deac0a5f89503064d` |
| Canonical cubin | `1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5` |
| Roster-only projection | `af9559633e4809d04fe2e9e1f3562c27608e9519a5b861ff296cc0ba2d52c070` |
| Ordinary and physical capture driver | `5ca7ff3f4d289163b984f20d281555564eed0004e3884981fdda4c7c93cba348` |
| Teacher reader | `36f0d7fb1840301fe273f9c37182086e0c00c650c4377ed1ba3e8280d6cf1df4` |

[codex] The normal client receives only the original messages. Teacher diagnostics use the stock record evaluator and its supplied target to compute an unused target mass. The evaluator computes the winning ID across its winning vocabulary cell. Compare teacher and ordinary predictions only while the preceding original IDs agree. A teacher-forced row cannot count as an exact self-fed reply.

[codex] After both arms finish, the fit checkpoint reader takes a separately pinned training GO and the returned fit seal, verifies every inventory, checks the original parent and exposure schedule, and proposes the cold release. The top session must authenticate its release pins before either physical capture. The five immutable inputs, selected roster, checkpoints and captured conversations stay under private custody on Wick.

[codex] A pre-outcome census of the original messages found 16 distinct dialogues but only one final question among the selected rows. All ask “Are there any other interesting aspects about this article?” The 178-row source set contains 16 distinct final questions, with one accounting for 146 rows. This makes the paired experiment a clean fixed-question training control. It cannot measure question understanding or breadth, and a different well-grounded fact can be a valid conversational answer. Review decoded replies against the supplied passage separately from the exact-reference result. Any subsequent transfer study needs distinct question forms and dialogue/article separation. [Question census](evidence/question-diversity.json)

[codex] Before the first trained reply is read, reserve the first and last registered pairs (6 and 60) for a qualitative reading of all three arms. Read the conversations and generated strings with arm identities hidden. Record whether each reply states an intelligible detail supported by the article, whether it repeats an earlier answer, and whether a useful alternative differs from the reference. Report this four-conversation reading as a sample. The complete-ID gate and the full 16-row denominator stay as registered.
