($truth|map(.target_ids[])|unique) as $ids |
($audit.rows|map(.elected_id)|unique) as $winners |
($fit.collision_inventory|map(.occupied_slots)|add) as $occupied |
{distinct_supervised_ids:$ids,distinct_count_first_openings:$winners,
 unseen_opening_ids:($winners-$ids),
 opening_instances_with_no_training_vote:([$audit.rows[]|.elected_id as $v | select(($ids|index($v))==null)]|length),
 occupied_count_words:$occupied,
 hypothetical_sparse_payload_bytes:(4 + 3*$occupied + 2*($ids|length)),
 hypothetical_layout:"Two u16 lengths; sorted (u8 slot,u16 count) entries; sorted u16 target IDs. Excludes the existing 72-byte binding/format/checksum envelope. Byte accounting only."}
