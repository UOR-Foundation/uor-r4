# Present home relation admission

The Wick build applies [writer.patch](writer.patch) to the verified #4206 sealed writer source. It uses the same D11 artifact, integer token IDs, prompt addresses, ordinary replay and selective retry. The patch adds two dispatch modes.

| Mode | Input | Home address at admission |
| --- | --- | --- |
| `pending-home-relation-auth` | Blind | One source-authenticated value inside an asserted present-home sentence. |
| `pending-home-supplied-oracle` | Supplied | The labeled coordinate, checked for current user scope and a nonempty original span ending at a period. |
| `pending-home-locate-auth` | Blind | The predecessor’s literal declaration scan and its original validator. |
| `pending-home-value-auth` | Supplied | The predecessor’s source predicate, which requires the token pair for ` live in` immediately before the address. |

Call `direct-retry-writer ARTIFACT MODE both INPUT`. The blind input accepts exactly `job_form`, `home_form` and `rows`, with exact row fields `id`, `role`, `prompt`, `ordinary_reply` and `job_entry_start`. Unknown fields, including a null home coordinate, and extra address sidecars are refused. The reader gets only the prompt tape. Admission checks the supplied job and inferred home source ranges, and dispatch validates the stored ordinary reply against pinned integer replay. Supplied modes use the inherited supplied schema and output shape.

The relation reader scans sentence boundaries inside the original current user interval. It recognizes a first-person residence with optional `currently` or `now`, and the first-person possessive `My home is`. A candidate must end at an original period. Question, exclamation and newline tokens terminate the sentence outside that grammar. The reader treats the pinned `not`, `no`, `never`, `nowhere` and tested contraction spellings in a would-be value as negation. Only a unique period-bounded span can be admitted. This is a D11 token grammar over four prefixes and observed punctuation and negative spellings. Value names containing these negative tokens can cause abstention, and punctuation within a value can end the scan early.

The blind output retains the predecessor’s `home_locator` receipt. It records the half-open original current user interval, number of candidates, declaration start, value start, exclusive value end at the original period, first value token, proposed address and token, source verification and admitted address. An abstention records zero generated passes. If admission succeeds, the exact inherited writer runs. Its downstream live/in condition is independent of the new intake rule. The supplied oracle and relation hand the same original value coordinate to that writer, and downstream failures remain in their raw outputs.

On Wick, run [build-wick.sh](build-wick.sh), [finite-wick.sh](finite-wick.sh) and [seal-wick.sh](seal-wick.sh) with the new writer root and the prior sealed #4206 writer root. The finite run uses the locked predecessor fixture data and stock tokenizer. It checks inherited bytes, the independent positive oracle, assertion and ambiguity cases, strict blind dispatch, and original trace outcomes. The seal binds both altered source paths, source reconstruction, unchanged files and symlinks, the actual executable and all finite outputs.
