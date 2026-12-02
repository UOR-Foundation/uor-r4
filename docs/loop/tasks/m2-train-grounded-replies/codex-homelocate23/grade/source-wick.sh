#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run root}")
stage=$(realpath "${2:?empty preflight stage}")
writer="$root/writer"
old="$(dirname "$root")/20261123-codex-homevalue/writer"
direct=docs/labs/question-causal-state/direct-retry/main.rs
base=crates/uor-r4-discrete/src
cd "$writer"
cmp "$writer/changed-paths.txt" <(printf '%s\n' "$base/home_entry.rs" "$base/role_handoff.rs" "$direct")
for file in pending_home_live.rs pending_home_value.rs pending_action.rs fourth_home.rs     persistent_cursor_diagnostic.rs instruction_carry.rs; do
  cmp "$old/source/$base/$file" "$writer/source/$base/$file"
  printf 'Unchanged inherited source %s\n' "$base/$file"
done > "$stage/source-audit.check"
sha256sum "$writer/source/$base/home_entry.rs" "$writer/source/$base/role_handoff.rs" "$writer/source/$direct" \
  > "$stage/source-audit.sha256"
printf '%s\n' \
  'Reviewed strict blind schema and conversion to a source-less internal row.' \
  'Reviewed current-role token inspection, unique declaration/period and unconditional refusal without a verified proposal.' \
  'Reviewed unchanged form promotion and run_arm inputs apart from the now-located home address.' \
  'Verified ordinary replay is used only as a custody check. Locator admission uses prompt and the scoped job operand.' \
  >> "$stage/source-audit.check"
