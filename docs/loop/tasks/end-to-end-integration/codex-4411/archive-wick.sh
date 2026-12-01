#!/usr/bin/env bash
# Archive and independently regrade the completed 4411 TRAIN run, on Wick.
set -euo pipefail
shopt -s inherit_errexit
umask 077
export LC_ALL=C

fail(){ printf '%s\n' "$*" >&2; exit 1; }
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
[[ $# == 2 && $2 =~ ^custody-[a-zA-Z0-9._-]+$ ]] ||
    fail 'usage: archive-wick.sh RUN_ROOT NEW_CUSTODY_NAME'
[[ $(hostname -s) == wick ]] || fail 'Wick is required'
root=$(realpath "$1")
runs=/mnt/plexpool/uor-r4-corpus/runs
[[ $root == "$runs"/codex-4411-recurrent.* && $(dirname "$root") == "$runs" ]]
out="$root/train-run-v1"
raw="$root/train-run-v1-members.sha256"
raw_ref="$out/../train-run-v1-members.sha256"
release="$root/release-v2"
go="$release/GO.json"
fit="$root/fit-review-v2.md"
custody="$root/$2"
go_sha=81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba
fit_sha=b7d9ddb45a8f2b28075bec7fb6b9f06854a0992a9fc5a93b1ca352328a7b253c
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }

[[ -s $out/STARTED && -s $out/ENDED && -f $out/exit-code && -s $out/SEALED && -s $raw ]] ||
    fail 'TRAIN run is incomplete or unsealed'
[[ $(< "$out/exit-code") == 0 ]] || fail 'TRAIN dispatcher did not complete successfully'
[[ -s $out/grade.json && ! -e $custody && ! -L $custody ]]
pid=$(< "$root/train-run-v1.pid")
[[ $pid =~ ^[0-9]+$ ]]
if [[ -r /proc/$pid/cmdline ]] && tr '\0' '\n' < "/proc/$pid/cmdline" | grep -Fx "$out" >/dev/null; then
    fail 'TRAIN dispatcher is still running'
fi
[[ $(findmnt -rn -o FSTYPE --target "$root") == zfs ]] || fail 'TRAIN custody must use Wick ZFS'
[[ $(sha "$go") == "$go_sha" && $(sha "$fit") == "$fit_sha" ]]
grep -Fx "GO SHA-256 $go_sha" "$fit" >/dev/null
grep -Fx "ORDER SHA-256 $(pin order)" "$fit" >/dev/null
grep -Fx 'Disposition: PASS for the 4411 TRAIN fits and ordinary TRAIN scoring.' "$fit" >/dev/null
jq -e '.schema=="uor-r4.4411-train-go/1" and .cohort=="train" and .groups==24 and .epochs==32' "$go" >/dev/null

regular_train_path(){
    local file=$1 real
    [[ -f $file && $file == "$runs/"* && ! $file =~ [[:space:]] ]] || fail "outside the TRAIN custody tree: $file"
    real=$(realpath -- "$file")
    if [[ $file != "$real" ]]; then
        # The signed build read this source through the 4411 crates directory alias.
        # Preserve the signed archive member name while admitting only those source bytes.
        local rotor=crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs
        [[ $file == "$root/$rotor" && ! -L $file &&
           $real == "$runs/codex-4410-fact-credit.ywYEEPvn/optimizer-src/$rotor" &&
           $(sha "$file") == 889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e ]] ||
            fail "symlink or unresolved TRAIN path: $file"
    fi
    case "$real" in
        *TRANSFER*|*/held*|*/reserve*|*/reasoning-*|*/chat-guard*) fail 'protected packet excluded from TRAIN custody';;
    esac
}
relative_manifest(){
    local sheet=$1 base_dir=$2 line digest name full
    [[ -s $sheet ]]
    while IFS= read -r line; do
        digest=${line%% *}; name=${line#*  }
        [[ $digest =~ ^[a-f0-9]{64}$ && $line == "$digest  $name" && $name != /* ]]
        full=$(realpath -m -- "$base_dir/$name")
        [[ $full == "$base_dir/${name#./}" && $full == "$base_dir/"* ]]
        regular_train_path "$full"
        printf '%s\n' "$full"
    done < "$sheet"
    (cd "$base_dir"; sha256sum --strict --quiet -c "$sheet")
}
absolute_manifest(){
    local sheet=$1 line digest file
    [[ -s $sheet ]]
    while IFS= read -r line; do
        digest=${line%% *}; file=${line#*  }
        [[ $digest =~ ^[a-f0-9]{64}$ && $line == "$digest  $file" ]]
        regular_train_path "$file"
        printf '%s\n' "$file"
    done < "$sheet"
    sha256sum --strict --quiet -c "$sheet"
}
packet=$(dirname "$(path projection)")
source_packet=$(dirname "$(path source_train)")
[[ $(path packet_members) == "$packet/members.sha256" && $(path packet_seal) == "$packet/SEALED" &&
   $(path source_members) == "$source_packet/members.sha256" && $(path source_seal) == "$source_packet/SEALED" ]]
[[ $(cat "$out/SEALED") == "$(sha "$raw")  $raw_ref" ]]
expected_auth=$(printf '%s  %s\n%s  %s' "$go_sha" "$go" "$fit_sha" "$fit")
[[ $(< "$out/authorization.sha256") == "$expected_auth" ]]
sha256sum --strict --quiet -c "$out/authorization.sha256"
actual_manifest=$(relative_manifest "$raw" "$out")
actual_pins=$(jq -er '.pins[] | .path' "$go")
while IFS= read -r file; do regular_train_path "$file"; done <<< "$actual_pins"
jq -er '.pins[] | .sha256+"  "+.path' "$go" | sha256sum --strict --quiet -c -
train_files=$(relative_manifest "$packet/SEALED" "$packet"; relative_manifest "$packet/members.sha256" "$packet")
source_files=$(relative_manifest "$source_packet/SEALED" "$source_packet"; relative_manifest "$source_packet/members.sha256" "$source_packet")
build_files=$(absolute_manifest "$(path source_build_members)")
audit_files=$(absolute_manifest "$(path audited_objects)")
# The launcher writes these three files only after it finishes hashing the raw run.
extras=$(find "$out" -type f -printf '%p\n' | LC_ALL=C sort)
[[ $(printf '%s\n' "$actual_manifest" "$out/SEALED" "$out/ENDED" "$out/exit-code" | LC_ALL=C sort -u) == "$extras" ]] ||
    fail 'unexpected file outside the raw run seal'
raw_bytes=$(du --apparent-size -s -B1 "$out" | cut -f1)
free=$(df -PB1 "$root" | awk 'END {print $4}')
[[ $free =~ ^[0-9]+$ && $free -ge $((3 * raw_bytes + 2000000000)) ]] ||
    fail 'insufficient Wick ZFS space for archive and fresh restore'

mkdir "$custody"
archive="$custody/4411-train-private.tar.zst"
manifest="$custody/members.sha256"
cp -- "$(realpath "$0")" "$custody/archive-wick.sh"
findmnt -rn -o SOURCE,FSTYPE --target "$custody" > "$custody/filesystem.txt"
jq -er '.pins[] | .sha256+"  "+.path' "$go" > "$custody/pins.sha256"
{
    printf '%s\n' "$extras" "$actual_pins" "$train_files" "$source_files" "$build_files" "$audit_files"
    printf '%s\n' "$fit" "$go" "$raw" "$custody/pins.sha256" "$custody/archive-wick.sh" "$custody/filesystem.txt"
    printf '%s\n' "$root"/train-run-v1.{pid,log,samples.csv}
    printf '%s\n' "$packet/SEALED" "$source_packet/SEALED"
} | LC_ALL=C sort -u > "$custody/files.absolute"
while IFS= read -r file; do
    regular_train_path "$file"
    printf '%s\0' "${file#"$runs/"}"
done < "$custody/files.absolute" > "$custody/files.nul"
relative=${manifest#"$runs/"}
(
    cd "$runs"
    xargs -0 sha256sum -- < "$custody/files.nul" > "$manifest"
    sha256sum --strict --quiet -c "$manifest"
    tar --null --verbatim-files-from -cf - -T "$custody/files.nul" "$relative"
) | zstd -q -T2 -3 -o "$archive"
zstd -tq "$archive"
restore=$(mktemp -d "$custody/extract.XXXXXXXX")
restored(){ printf '%s/%s\n' "$restore" "${1#"$runs/"}"; }
zstd -dc "$archive" | tar -xf - -C "$restore"
members=$(wc -l < "$manifest")
cmp "$manifest" "$restore/$relative"
[[ $(find "$restore" -type f | wc -l) == $((members + 1)) ]]
(cd "$restore"; sha256sum --strict --quiet -c "$relative")
check_restored_absolute(){
    local digest file
    while read -r digest file; do
        [[ $file == "$runs/"* && "$(sha "$(restored "$file")")" == "$digest" ]]
    done < "$(restored "$1")"
}
for sheet in "$custody/pins.sha256" "$out/authorization.sha256" "$(path source_build_members)" "$(path audited_objects)"; do
    check_restored_absolute "$sheet"
done
restored_run=$(restored "$out")
(
    cd "$restored_run"
    [[ $(< SEALED) == "$(sha "$(restored "$raw")")  $raw_ref" ]]
    sha256sum --strict --quiet -c "$(restored "$raw")"
)
for dir in "$packet" "$source_packet"; do
    (cd "$(restored "$dir")"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
done

# Audit native artifact bytes, without evaluating the checkpoint. UORBFY04 packs
# its 60-byte header and 4096 u16 vocabulary entries before the same i16 order
# as the CUDA flat buffer. 4410 measured the layer-4 contiguous start at
# flat word 10,088,704 and the six widths 1024,5120 per key/value/query bank.
cat > "$custody/verify-checkpoint.rs" <<'RUST'
use std::{env, error::Error, fs, io};

fn require(ok: bool, message: &str) -> Result<(), Box<dyn Error>> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn verified(path: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = fs::read(path)?;
    require(bytes.len() == 21_734_468 && &bytes[..8] == b"UORBFY04", "wrong checkpoint size or magic")?;
    let header = |at| u32::from_le_bytes([bytes[at], bytes[at+1], bytes[at+2], bytes[at+3]]);
    require([8,12,16,20,24,28,32].map(header) == [1,4096,1024,6,4,8,16]
        && bytes[37..40] == [1,0,0], "wrong integer checkpoint geometry or carry band")?;
    let checksum_offset = bytes.len() - 8;
    let stored = u64::from_le_bytes(bytes[checksum_offset..].try_into()?);
    bytes.truncate(checksum_offset);
    let actual = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    require(actual == stored, "checkpoint FNV-1a mismatch")?;
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [parent, model, arm] = args.as_slice() else { return Err("expected PARENT MODEL ARM".into()); };
    let allowed = match arm.as_str() {
        "frozen" => 0..0, "write" => 0..4, "query" => 4..6, "joint" | "exchanged" => 0..6,
        _ => return Err("unknown arm".into()),
    };
    let parent = verified(parent)?;
    let model = verified(model)?;
    let start = 60 + 4096 * 2 + 10_088_704 * 2;
    let boundaries = [0,1024,6144,7168,12288,13312,18432].map(|word| start + 2 * word);
    let changed: [usize; 6] = std::array::from_fn(|index| {
        let a = boundaries[index];
        let b = boundaries[index + 1];
        parent[a..b].chunks_exact(2).zip(model[a..b].chunks_exact(2))
            .filter(|(before, after)| before != after).count()
    });
    require(parent[..start] == model[..start] && parent[boundaries[6]..] == model[boundaries[6]..]
        && changed.iter().enumerate().all(|(i, count)| (*count > 0) == allowed.contains(&i)),
        "unexpected changed words in the checkpoint allowlist")?;
    println!("{changed:?}");
    Ok(())
}
RUST
export PATH="$HOME/.cargo/bin:$PATH"
rustc --edition=2021 -O "$custody/verify-checkpoint.rs" -o "$custody/verify-checkpoint"
parent=$(restored "$(path parent)")
tokenizer=$(restored "$(path tokenizer)")
panel=$(restored "$(path panel)")
export CUDA_VISIBLE_DEVICES="" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
"$panel" build-train "$tokenizer" "$(restored "$(path source_train)")" "$(pin source_train)" \
    "$custody/train-rebuilt" > "$custody/panel-rebuild.log"
diff -rq "$(restored "$packet")" "$custody/train-rebuilt"
arms=(frozen write query joint exchanged)
for arm in "${arms[@]}"; do
    dir="$restored_run/$arm"
    model="$parent"
    if [[ $arm != frozen ]]; then model="$dir/fit/checkpoint.bin"; fi
    model_sha=$(sha "$model")
    [[ $(< "$dir/checkpoint.sha256") == "$model_sha" ]]
    "$custody/verify-checkpoint" "$parent" "$model" "$arm" > "$custody/$arm.changed.json"
    if [[ $arm != frozen ]]; then
        mask=$arm
        if [[ $arm == exchanged ]]; then mask=joint; fi
        jq -e --arg arm "$mask" --arg model "$model_sha" --arg parent "$(pin parent)" \
            --slurpfile changed "$custody/$arm.changed.json" '
            .arm==$arm and .finite==false and .parent_sha256==$parent and .checkpoint_sha256==$model
            and .artifact_bytes==21734468 and .steps==768 and .supervised_ids==20928
            and .protected_bytes_and_moments_verified and .changed_key_value_query_diag_shear==$changed[0]
        ' "$dir/fit/summary.json" >/dev/null
        jq -es '. as $rows | length==768 and
            all(range(0;768); . as $i | $rows[$i].step==$i+1 and $rows[$i].supervised_ids>0)
            and ([.[].supervised_ids]|add)==20928' "$dir/fit/steps.jsonl" >/dev/null
    fi
    jq -e --arg model "$model_sha" --arg tok "$(pin tokenizer)" '
        .checkpoint_sha256==$model and .tokenizer_sha256==$tok
        and .schema=="uor-r4.butterfly-v4-chat/1" and .dialogue_protocol==2
    ' "$dir/ordinary/manifest.json" >/dev/null
    jq -e --arg model "$model_sha" --arg requests "$(pin probes)" \
        --arg trace "$(sha "$dir/recurrent-trace.jsonl")" '
        .checkpoint_sha256==$model and .requests_sha256==$requests and .physical_sha256==$trace
        and .rows==96 and .original_id_carry_shift_match
    ' "$dir/recurrent-parity.json" >/dev/null
    jq -e --arg model "$model_sha" --arg projection "$(pin projection)" --arg stock "$(pin stock)" \
        --arg capture "$(sha "$dir/ordinary/capture.jsonl")" '
        .checkpoint_sha256==$model and .projection_sha256==$projection and .stock_cubin_sha256==$stock
        and .ordinary_capture_sha256==$capture and .rows==96 and .stock_self_fed_cuda_matches
    ' "$dir/free-parity.json" >/dev/null
done
"$panel" grade "$tokenizer" train "$custody/train-rebuilt" \
    "$restored_run/frozen/ordinary" "$restored_run/write/ordinary" "$restored_run/query/ordinary" \
    "$restored_run/joint/ordinary" "$restored_run/exchanged/ordinary" "$custody/regraded.json"
cmp "$custody/regraded.json" "$restored_run/grade.json"

printf '%s  %s\n' "$(sha "$archive")" "$(basename "$archive")" > "$custody/archive.sha256"
jq -n --arg archive "$archive" --arg archive_sha "$(sha "$archive")" --argjson archive_bytes "$(stat -c %s "$archive")" \
    --arg manifest "$relative" --arg manifest_sha "$(sha "$manifest")" --argjson members "$members" \
    --arg extracted "$restore" --arg utc "$(date -u +%FT%TZ)" --arg go "$go_sha" --arg fit "$fit_sha" \
    --arg parent "$(pin parent)" --arg raw "$(sha "$raw")" --arg grade "$(sha "$custody/regraded.json")" '
    {schema:"uor-r4.4411-train-restore/1",cohort:"train",go_sha256:$go,fit_sha256:$fit,
      parent_sha256:$parent,run_manifest_sha256:$raw,grade_sha256:$grade,
      wick:{path:$archive,sha256:$archive_sha,bytes:$archive_bytes,manifest:$manifest,
          manifest_sha256:$manifest_sha,members_excluding_manifest:$members,fresh_extraction:$extracted,
          verified_at_utc:$utc,verified_every_member:true,verified_release_and_build_manifests:true},
      restored_checkpoint_allowlists:true,train_packet_rebuild_byte_identical:true,
      ordinary_regrade_byte_identical:true,restored_physical_receipt_links:true,replayed_gpu:false}
' > "$custody/verification.json"
# This file contains only aggregate counts and identity pins. Publication happens separately.
jq '{schema,cohort,article_groups,cap,parent_sha256,train_transfer_gate,
      joint_vs_frozen,joint_vs_exchanged,
      arms:[.arms[]|{arm,summary,checkpoint_sha256:.receipt.checkpoint_sha256}]}' \
    "$custody/regraded.json" > "$custody/aggregate.json"
chmod a-w "$archive" "$custody"/{archive.sha256,members.sha256,verification.json,aggregate.json}
cat "$custody/verification.json"
