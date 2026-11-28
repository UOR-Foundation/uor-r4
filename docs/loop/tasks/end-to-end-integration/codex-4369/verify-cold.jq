# Inputs in order: original finite, exported finite, fresh GPU process, ordinary client.
.[0] as $first | .[1] as $export | .[2] as $disk | .[3] as $client |
($disk.protocol == "uor-guarded-paired-opening-export-readback/1" and
 $client.schema == "uor-guarded-paired-opening-ordinary-cold/1" and
 all(.[]; .verdict == "PASS") and
 ($export | del(.gpu_uuid,.ordinary_role_readback)) == ($first | del(.gpu_uuid,.ordinary_role_readback)) and
 $export.ordinary_role_readback == $disk.ordinary_role_readback and
 $disk.choices_zero == $first.opening_reloaded_zero and
 $disk.choices_active == $first.opening_reloaded_active and
 $disk.delta_zero == $first.delta_reloaded_zero and
 $disk.delta_active == $first.delta_reloaded_active and
 $client.checked == 2 and $client.max_new_tokens == 1 and
 ($client.arms | map(.arm) | sort) == ["active","zero"] and
 all($client.arms[]; . as $arm |
   .prefix_ids_equal and .emitted_id_equal and .stop_equal and .stdout_equal and
   any($disk.ordinary_role_readback[];
     .file == ($arm.arm + ".uorbfy03") and .checkpoint_sha256 == $arm.checkpoint_sha256 and
     .prefix_ids == $client.prefix_ids and .prefix_u16le_sha256 == $client.prefix_u16le_sha256 and
     .gpu_emitted_id == $arm.emitted_id and .emitted_id == $arm.emitted_id and
     $arm.stop == (if .gpu_emitted_id == 1 then "eos" else "cap" end))))
