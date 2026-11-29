#!/usr/bin/env bash
# Shared checks for the 4411 count release tools.
runs=/mnt/plexpool/uor-r4-corpus/runs
gpu=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
base_sha=5ea5a3de2b1edc49edbc2a36c3b64db62ba210bba5e136bcb98405d1d1f7dca7
projection_sha=3755e47496c5eb59d092c19b4e2cba9950772adef53626673ccdc36a2f74e6d5
train_members_sha=e0981a016038053231a5818f27d6ac5c3b354c470d0435fe0e43041f30b6a9a1
tokenizer_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
replay_sha=accd156723b15fe600231a89035f151cf26126fb521ac82d00dc35d615770e4d
numeric_sha=b44546a442596b7c1473cc4769f9bc3cec63c8c49eaeaaca78be833a2cde8ef2
finite_tools=(shard merge replay numeric tool dispatch_members host_build host_members elf_seal elf_members
  shard_sass merge_sass replay_sass fixture expected host_exact_table host_exact_global)
train_inputs=(base tokenizer client adapter adapter_controls packet_members packet_seal
  projection truth aligned exchanged crossed_blind crossed_labels crossed_joins crossed_order
  previous_finite_receipt previous_finite_members previous_finite_seal)
promotion_files=(base.rows delta.rows wrong-delta.rows base.cells delta.cells wrong-delta.cells
  combined.cells base.bin combined.bin base.promote.tsv combined.promote.tsv base.tie.tsv
  combined.tie.tsv base.new.tsv combined.new.tsv)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
fail(){ printf '%s\n' "$*" >&2; exit 1; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
promotion_key(){ printf 'promotion_%s\n' "${1//[^[:alnum:]]/_}"; }
short_host(){ [[ $(hostname -s) == wick ]] || fail 'Wick is required'; }
owned_new(){
    local name
    name=$(realpath -m -- "$1")
    [[ $name =~ ^$runs/codex-4411-count-[a-zA-Z0-9._/-]+$ && ! -e $name && ! -L $name ]] ||
        fail 'Output must be a fresh 4411 count directory on Wick'
    [[ -d $(dirname "$name") && $(findmnt -rn -o FSTYPE --target "$(dirname "$name")") == zfs ]] ||
        fail 'Output parent must be a present ZFS directory'
    printf '%s\n' "$name"
}
seal_members(){
    local root=$1
    (
        cd "$root"
        find . -type f ! -path ./members.sha256 ! -path ./SEALED -print0 | LC_ALL=C sort -z |
            xargs -0 sha256sum > members.sha256
        sha256sum --strict --quiet -c members.sha256
        printf '%s  members.sha256\n' "$(sha members.sha256)" > SEALED
    )
}
verify_seal(){
    local stage=$1
    (
        cd "$stage"
        sha256sum --strict --quiet -c SEALED
        sha256sum --strict --quiet -c members.sha256
    )
}
verify_go_pins(){
    jq -er '.pins[]|.sha256+"  "+.path' "$go" | sha256sum --strict --quiet -c -
}
