# Existing impossible questions in the two accepted passages

Only the two original passages admitted by `reconcile-readers-v2/aggregate.json` were inspected. The extractor verifies the pinned projected source and certified candidate tape, joins the two exact article and paragraph identities, and checks the original SQuAD question IDs and certified text. It reports the existing `is_impossible` entries from those exact paragraphs.

| Accepted paragraph | Original questions | Existing human impossible questions |
|---|---:|---:|
| First accepted pair | 4 | 0 |
| Second accepted pair | 30 | 5 |
| Total | 34 | 5 |

The five impossible questions each have one plausible-answer annotation. Two refer to the birth event through an unsupported ordinal and ask for an identity or anaesthetic. The other three ask about other claims in the passage. None asks for either matched year. The five questions remain genuine human impossible prompts for a broader abstention diagnostic. They do not supply a matched year-source contrast. All five occur in one paragraph.

The verifier converts the original SQuAD character offsets to UTF-8 byte offsets and confirms the annotated text at every site. It uses the pinned tokenizer and ordinary literal-roles v2 opening to confirm that the two certified numeric regions retain their exact original IDs and positions in all five impossible prompts. Across the five plausible annotations, there are **zero** exact matches to either numeric surface, byte overlaps, original-token overlaps or occurrences of either complete numeric site ID sequence. This yields **zero natural unsupported controls for the matched facts**, so no blind candidate packet was prepared.

The scripts run on Wick in a private directory. Stage this directory and the original tokenizer crate at their repository-relative paths. Run `run-wick.sh NEW_PRIVATE_DIRECTORY`. The raw selection and site inventory reproduced byte for byte, and shifting one plausible-answer annotation by one character caused the verifier to reject it. The Wick output is `unsupported-verified-v1/` under the natural-credit run root. Its member manifest SHA-256 is `9f4116f9bded5f2603263bbe1bdc8adc1c25ed8d6c943200f64bf171d26f1ef8`. The [aggregate receipt](receipt.json) includes only identifiers and counts.
