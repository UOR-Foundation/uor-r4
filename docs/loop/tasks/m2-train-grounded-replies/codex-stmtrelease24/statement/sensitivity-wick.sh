#!/usr/bin/env bash
set -euo pipefail
primary=$(realpath "${1:?sealed primary root}")
finite=$(realpath "${2:?sealed primary finite root}")
dest="$primary/sensitivity"
(cd "$primary" && sha256sum --quiet --check CANDIDATE.sha256)
mkdir "$dest"
cd "$dest"
sed 's#../../20261124-codex-factbind/#../../../20261124-codex-factbind/#g' \
    "$primary/Cargo.toml" > Cargo.toml
cp "$primary"/{Cargo.lock,reader.rs,support.json} .
patch --fuzz=0 -p1 < "$primary/sensitivity.patch" > patch.log
"$HOME/.cargo/bin/rustup" run 1.97.1 cargo build --release --offline --locked > build.log 2>&1
mkdir bin
cp target/release/native-statement-reader bin/native-statement-reader
for probe in home job rival neg-home neg-job q-home q-job no-declaration neutral prior-history prior-rival; do
    bin/native-statement-reader < "$finite/$probe.request.json" > "$probe.json"
    bin/native-statement-reader < "$finite/$probe.request.json" > "$probe.replay.json"
    cmp "$probe.json" "$probe.replay.json"
    jq -en --slurpfile p "$finite/$probe.candidate.json" --slurpfile s "$probe.json" '
      def fixed: {role,question:.evidence.question,user:.evidence.user_ranges,
                  assistant:.evidence.assistant_ranges};
      ($p[0]|fixed)==($s[0]|fixed) and
      all($s[0].evidence.declarations[] | .nearest? | select(.!=null); 
          .distance[0]>0 and .distance[1]>0) and
      all($s[0].evidence.declarations[].masked_exact[]?; .distance[0]==0 or .distance[1]==0)
    ' > "$probe.check"
done
jq -en --slurpfile home home.json --slurpfile job job.json \
       --slurpfile prior prior-history.json --slurpfile rival prior-rival.json '
   $home[0].home==[13,18] and $job[0].job==[33,38] and
   all($home[0].evidence.declarations[].masked_exact[]?; false) and
   any($prior[0].evidence.declarations[].masked_exact[]?; .interval==[11,17]) and
   any($prior[0].evidence.declarations[].masked_exact[]?; .interval==[49,53]) and
   any($rival[0].evidence.declarations[].masked_exact[]?; .interval==[62,66])
' > transfer.check
prior=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind
artifact=$(awk 'NR==2 {print $2}' "$finite/stock-inputs.sha256")
UOR_FACT_READER="$dest/bin/native-statement-reader" \
    "$prior/writer/target/release/factbind-batch" "$artifact" ii "$finite/blind.json" > candidate.batch.json
jq -en --slurpfile p "$finite/candidate.batch.json" --slurpfile s candidate.batch.json '
    ($p[0].rows|INDEX(.id)) as $p | ($s[0].rows|INDEX(.id)) as $s |
    def passed_writer: {status,span,role,reply,terminal,forms,passes};
    all(["home","job"][]; ($s[.]|passed_writer)==($p[.]|passed_writer)
                         and $s[.].terminal=="eos") and
    all(["neg-home","neg-job","q-home","q-job","rival","prior-rival"][];
        $s[.].status=="missing_span" and $s[.].reply==[])
' > writer.check
date -u +'%Y-%m-%dT%H:%M:%SZ' > SENSITIVITY.utc
sha256sum ../CANDIDATE.sha256 ../sensitivity.patch ../sensitivity-wick.sh \
  Cargo.toml Cargo.lock reader.rs support.json build.log patch.log SENSITIVITY.utc \
  bin/native-statement-reader ./*.json ./*.check > SENSITIVITY.sha256
sha256sum --quiet --check SENSITIVITY.sha256
sha256sum SENSITIVITY.sha256 bin/native-statement-reader
