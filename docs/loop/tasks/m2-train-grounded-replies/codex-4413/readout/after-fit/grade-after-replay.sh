#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
source "$stage/common.sh"
[[ $# == 6 && $(hostname -s) == wick ]] || {
    echo 'usage: grade-after-replay.sh REPLAY_RUN SEALED_MEMBERS_SHA READOUT_GO GO_SHA READOUT_FIT FIT_SHA' >&2
    exit 2
}
run=$1; run_sha=$2; go=$3; gs=$4; fit=$5; fs=$6
direct_child "$run"
pin "$run/members.sha256" "$run_sha"
[[ $(cat "$run/exit-code") == 0 ]]
pin "$go" "$gs"; pin "$fit" "$fs"
pin "$run/authorization.go.json" "$gs"; pin "$run/authorization.fit.json" "$fs"
[[ $(jq -er .out "$go") == "$run" ]]
verify_stage "$READOUT" "$READOUT_MEMBERS"
verify_stage "$GRADER_STAGE" "$GRADER_MEMBERS"
pin "$TOKENIZER" "$TOKENIZER_SHA"
grader="$GRADER_STAGE/target/release/v4-natural-credit-ordinary-reader"
pin "$grader" dcd5bff0217fae19905d8948e644348368bfafafb6eafff50156e89a4199f2d9
exec "$grader" linear-grade "$TOKENIZER" "$run" "$run_sha" "$go" "$gs" "$fit" "$fs" "$READOUT" "$READOUT_MEMBERS"
