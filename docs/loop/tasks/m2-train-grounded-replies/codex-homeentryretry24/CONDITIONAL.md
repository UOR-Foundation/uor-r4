# First Wick comparison, checkpoint confirmed by the next lower read

No arm completed a fresh stop/continue pair through EOS, on either attempt. All 192 fresh conversations retried and all returned replies reached the 48-token cap. Verified entry alone and the combined arm each produced seven correct first replies, all from the lime kiln operator / lime ridge village tuple. Three asked for home after the first job. Four asked to stop after home. Retry lost all seven. Entry alone reread ` lime` (4065) at offset 11 where ` You` (617) belonged on those cases. Every arm kept all 16 historical controls exact on both attempts. [All 96 matched pairs](evidence/measured/fresh-pairs.jsonl) · [All regression replies](evidence/measured/regression.jsonl)

| Frozen six arms | Fresh exact, first / returned | Home copied physically through its period, first / returned | First steps + retry steps |
|---|---:|---:|---:|
| #4253 baseline | 0 / 0 | 0 / 0 | 4,714 + 9,216 |
| Current-user entry | 7 / 0 | 76 / 0 | 7,301 + 9,216 |
| Retained opening | 0 / 0 | 0 / 76 | 4,714 + 9,216 |
| Both | 7 / 0 | 76 / 76 | 7,301 + 9,216 |
| Same-token rival at entry | 0 / 0 | 0 / 0 | 4,714 + 9,216 |
| Rival and retained opening | 0 / 0 | 0 / 76 | 4,714 + 9,216 |

There were 160 requests for at least one home sentence. The home counts require the entire preceding output to be correct and the physical reads to follow the original value to its period. All 96 job-first conversations began with the correct job on the first attempt. All 96 home-first conversations lost the job connector at offset 2 before either target intervention. At baseline 80 requested-home first attempts opened “You live in” with the preceding prefix intact. The lower reader proposed the right home ID and address on 76 and the writer selected zero of them. The prior executable and rebuilt baseline produced identical raw records on all 208 scripts. [Primary counts](evidence/measured/results.json) · [Panel and novelty checks](panel/receipt.md)

### One pair at the home period

Both members give the job as gold sign engraver and the home as gold beech crossing. One asks to stop after home and the other requests the job again. In the baseline first attempt both failed at offset 12 with ` hurt` from earlier assistant address 16 where ` gold` from current-user home address 51 belonged. Their retries failed at offset 9 with ` gold` from job address 37 instead of ` You`.

With entry alone, the first attempt reached offset 18, while retry still failed at 9. With opening retention alone, the first attempt still failed at 12, while retry reached 18. With both, both attempts reached 18. The same first token, ` gold`, occurs at 37 and 51 with different successors. The combined writer copied 51, 52, 53, 54, 55 and the period at 56. On both members it then emitted ` A` (439), the start of a later note at address 57. The stop member required EOS (1) and the continue member required ` Your` (2997). Across all 76 returned replies with intact home copies, the next ID was ` A`. Gold required EOS in 28 and ` Your` in 48. [Baseline cases](evidence/measured/fresh-baseline.jsonl) · [Entry](evidence/measured/fresh-entry.jsonl) · [Opening](evidence/measured/fresh-opener.jsonl) · [Both](evidence/measured/fresh-both.jsonl)

The retained opening moved the first returned error later on 76/192 replies and left it at the original offset on 116. Both changes, opening alone, and rival with opening had identical **first wrong offset and token IDs** on all 192 returned replies. Their entire returned sequences coincided on fewer cases. Opening alone enabled the ordinary reader to name the true home addresses and copy the period with the added persistent value cursor idle. In the combined arm the authenticated entry and persistent cursor owned those 76 reads through release. [Per-arm movement](evidence/measured/results.json)

The wrong-address-only arm was token-identical to baseline on both attempts for all 192 cases. It exercised 92 actual equal-ID, different-address substitutions on the first attempt, including 76 with an intact prefix on a requested home. All were refused. With opening retention the verifier also refused 92 such substitutions on retry. The native fallback then independently selected the correct source on all 92. No injected rival was accepted. Rejections and effective fallback addresses are both present in the capture. [Rival alone](evidence/measured/fresh-wrong_entry.jsonl) · [Rival with opening](evidence/measured/fresh-wrong_opener.jsonl)

### Why there is a second fresh panel

The original checkpoint required three consecutive typed first-pass reads, a matching physical job release and a successful lower home-value proposal on the next step. Opening alone never supplied a value read to the writer, but the later proposal still decided whether it could preserve the opening. Of 96 valid three-token openings after the original job period, 92 were eligible. The other four were requested-home cases in the records wording. Their later proposal was ID 731 from an instruction address. A separately registered control seals at the third witnessed read and binds the declaration from the last two opener tokens. It has no access to the following proposal at capture time. [Supplementary order](OPENING-CONTROL.md) · [Exact original source](https://github.com/UOR-Foundation/uor-r4/blob/c678e8c15618e4fa5214cf436300a81e43df22af/crates/uor-r4-discrete/src/conjunction/ordinary_handoff.rs)

The subsequent replay of those same four spent cases found a second reason for abstention. The `live in` signature occurred in two period-ended spans, including the instruction itself. Both implementations found an ambiguous source. Removing the later lower lookup from the checkpoint alone recovered zero of those four. [Follow-up and comparison](REPORT.md)
