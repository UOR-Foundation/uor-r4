# Restore the home-release experiment

The immutable Wick ZFS directory is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction-archive`. The [public identity](measured/archive-identity.sha256) pins the archive manifest and compressed evidence. It contains both executables, the fixed model and tokenizer, registration, runtime source records, all three input groups, oracle assignments, plain and traced client output, independent process replay, both grades and the connector investigation.

```bash
# Start in a checkout containing this report on Wick.
identity="$(git rev-parse --show-toplevel)/docs/loop/tasks/m2-train-grounded-replies/codex-homereleaseaction24/evidence/measured/archive-identity.sha256"
cd /mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction-archive
sha256sum --strict --quiet -c "$identity"
sha256sum --strict --quiet -c archive.sha256
target=$(mktemp -d)
zstd -dqc evidence.tar.zst | tar -C "$target" -xf -
cd "$target"
sha256sum --strict --quiet -c /mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction-archive/files.sha256
```

The last part of the [packaging script](package-wick.sh) regrades each complete raw stream with the extracted tokenizer, then replays both members of a fresh pair with each arm. The [readback receipt](measured/restore.check) describes what was executed. The client receives the raw script and fixed reader switches. The wording arm also receives `--question-reader-home-action wording`. Only the correct and swapped arms get the externally selected `stop` or `repeat` bit.
