# Prospective reserve for governor-to-argument binding

The Codex reserve contains 256 conversations with 64 in each of four independently written wording families. The families cross two job/home fact pairs, both neutral sentence placements, both governing noun orders, both requested first roles and three- or four-sentence replies. Each of the resulting 128 matched pairs exchanges only the governors. It holds the later noun, both earlier noun spellings, their order, their exact script byte spans and their absolute prompt token spans fixed. The intervening token gaps between governor and noun are 1, 2, 20 and 14 by family. Two families put the requested first role ahead of the other role in the request. Two put it after.

The generator checks protocol-2 bytes with the frozen tokenizer and constructs the typed `Turn` and `Query` from the actual history and current-user range. It loads the original #4278 pooled fold-8 D11 to extract the codebook roots and the writer's copy signatures. The fresh cases each contain one exact and one swapped tuple as enumerated by `Query::scope_triples`. Both action spans are present once in `Query::action_candidates`. The two writer signatures resolve uniquely to the original fact bodies through their periods via `Turn::resolve`. The literal groundings are 21–33 IDs including EOS. Proposal and copy coverage passed on all 256 rows. No reserve inference, model scores or second-turn stock capture were collected.

The first assistant reply is the genuine signed stock response to the historical #4281 first user turn `Hello.`. Its 13 emitted IDs through EOS are reused byte-for-byte from the first record of the sealed stock capture. The generator checks the original prompt against the protocol-2 encoder before attaching the new suffix. The source-only arm can construct the exact prompt as `structural_history.prompt + structural_history.ids + second_suffix`. The raw script byte ranges are under `gold_binding`. The parallel `native_scope` array holds the corresponding affirmative, excluded and later-reference `Occurrence` values. Its byte ranges include the encoder's leading blank and its token ranges are absolute. The `governors` object records both governor spans and their owned noun spans. The prompt-digest-bound reference sidecars in `structural-controls` differ only in which earlier noun receives each polarity. A future ordinary-pipeline study must bind its own stock capture to these scripts to obtain second-turn fallback references.

## Commitments

All private wording and the raw prompts live on Wick, under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs/reserve`. The source-only fixture is sealed under `panel-v1`. A second independent output directory reproduced the entire manifest and reference byte-for-byte.

| File under the reserve root | SHA-256 |
| --- | --- |
| `panel-v1/SHA256SUMS` | `46ebb9f5591ce9e5658846d8c3bd63af2528a8d5ff1959d1b9b5c705042f1f35` |
| `panel-v1/fresh/reference.json` | `9229e98dc330b73eca6e6564c627c8149664ed3c87de913b127a8a5cd077b634` |
| `panel-v1/authority.sha256` | `d135d88590cc386132e72dce8cee5cfa70f5542e006a77204c3edf600afc9f8d` |
| `grammar-v6.json` | `0cbfb051cbdde717466f99acd19e6e4d8444a3392e3c0949d8838f10735f8955` |
| `history.json` | `45731c74f2141da030adf0fb3920a601dd9edf2c0516cb2962b538fe194eb389` |

The source history capture's `stock/fresh/rows.jsonl` checksum was `e7f405e46dfdc58296b494b5940ff0d6e96409bfb5997eeaca31096760f1aa12`. Before sealing, the structural fixture rejected trial variants with a split common fact token, a literal over the 48-ID cap, or shifted noun token positions. Trial inputs remain on Wick. All 256 final design cells stayed enrolled.

On Wick, verify the frozen input before supplying `panel-v1/fresh/reference.json` to the independent source-only instrument.

```sh
reserve=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs/reserve
(
  cd "$reserve/panel-v1"
  printf '%s  %s\n' 46ebb9f5591ce9e5658846d8c3bd63af2528a8d5ff1959d1b9b5c705042f1f35 SHA256SUMS |
    sha256sum --strict -c -
  sha256sum --strict --quiet -c SHA256SUMS authority.sha256
)
```

Replay the structural fixture on Wick in an unused positive version.

```sh
method="$reserve/source-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4283/reserve"
bash "$method/prepare-wick.sh" 3
cmp "$reserve/panel-v1/SHA256SUMS" "$reserve/panel-v3/SHA256SUMS"
```
