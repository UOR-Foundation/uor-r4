# Usage: jq -n -e --slurpfile train TRAIN --slurpfile fixed FIXED
#   --slurpfile annotations ANNOTATIONS -f verify.jq
def demand(test; message):
  if test then . else error(message) end;
def sources: .source_indices_a + .source_indices_b;
def slot_index: if .requested_slot == "a" then 0 else 1 end;

def valid_annotation:
  . as $record
  | .device_row as $row
  | ($row.loss_index + 1) as $target
  | $row.input_ids == $record.ordinary_document_ids[:$target]
    and $row.input_ids == ($record.ordinary_prefix_ids
      + $record.ordinary_document_ids[
        ($record.ordinary_prefix_ids | length):$target])
    and $target - ($record.ordinary_prefix_ids | length)
        == $record.first_discriminating_answer_offset
    and $target == ($row.input_ids | length)
    and $row.target_id == $record.ordinary_document_ids[$target]
    and $row.rival_id == $record.other_fact_id
    and ($record.ordinary_document_ids | last) == 1
    and $record.ordinary_response_mask == [
      range(0; $record.ordinary_document_ids|length)
      | if . < ($record.ordinary_prefix_ids | length) then 0 else 1 end
    ]
    and $record.single_target_mask == [
      range(0; $record.ordinary_document_ids|length)
      | if . == $target then 1 else 0 end
    ]
    and ($row.source_indices_a | length) > 0
    and ($row.source_indices_b | length) > 0
    and ($row.source_indices_a|last) < ($row.source_indices_b|first)
    and ($row | sources) == ($row | sources | unique)
    and all($row | sources[]; . > 0 and . < $row.loss_index
      and $record.ordinary_response_mask[.] == 0
      and $record.single_target_mask[.] == 0);

def label_edit:
  . as $group
  | ($group | map(select(.condition == "original")) | first) as $base
  | all($group[];
    . as $row
    | (if .condition == "edit_a" then 0 elif .condition == "edit_b" then 1 else -1 end) as $edit
    | ([$row.input_ids | to_entries[] |
        select(.value != $base.input_ids[.key]) | .key]) as $changed
    | .loss_index == $base.loss_index
      and .source_indices_a == $base.source_indices_a
      and .source_indices_b == $base.source_indices_b
      and (.input_ids | length) == ($base.input_ids | length)
      and ((.target_id != $base.target_id) == ($edit == ($row | slot_index)))
      and ((.rival_id != $base.rival_id) == ($edit == (1 - ($row | slot_index))))
      and (if $edit < 0 then ($changed | length) == 0
        else ($changed | length) > 0 and
          (($changed - [ $row.source_indices_a, $row.source_indices_b ][$edit]) | length) == 0
        end));

null
| demand(($train|length) == 36 and ($fixed|length) == 12 and ($annotations|length) == 36; "wrong cardinality")
| demand($train == [$annotations[].device_row]
    and $fixed == [$annotations[] | .fixed_target_device_row // empty]; "device projection mismatch")
| demand(all($annotations[]; valid_annotation); "answer mask, source exclusion or boundary mismatch")
| demand(
    ($train|group_by([.pair_id,.requested_slot]) | length) == 12
    and all($train|group_by([.pair_id,.requested_slot])[];
      (map(.condition) | sort) == ["edit_a","edit_b","original"] and label_edit);
    "single-edit token or label isolation failed")
| demand(
    ($fixed|group_by(.pair_id)|length) == 2
    and all($fixed|group_by(.pair_id)[];
      (length == 6) and (map([.target_id,.rival_id]) | unique | length) == 1
      and all(group_by(.condition)[]; (map(.requested_slot) | sort) == ["a","b"]))
    and all($annotations[] | select(.fixed_target_device_row != null);
      .fixed_target_device_row.input_ids == .device_row.input_ids
      and .fixed_target_device_row.loss_index == .device_row.loss_index
      and .fixed_target_device_row.source_indices_a == .device_row.source_indices_a
      and .fixed_target_device_row.source_indices_b == .device_row.source_indices_b);
    "fixed target, rival, input or geometry mismatch")
| true
