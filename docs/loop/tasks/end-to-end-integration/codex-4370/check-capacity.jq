def valid: type == "string" and test("^[a-f0-9]{64}$");
.protocol == "uor-paired-human-capacity/1" and .verdict == "PASS" and
.gpu == "NVIDIA GeForce RTX 4090" and .compute_capability == [8,9] and .kernel_exec_timeout == 0 and
.pair == 89 and .row_lengths == [1088,879] and .opening_indices == [1058,849] and
.causal_transitions == 1965 and .labels_per_launch == 60 and .writer_parity_labels == 60 and
.backward_launches == 2 and .optimizer_updates == 0 and .weights_and_moments_unchanged and
.pair_gain_q15 == 0 and .rival_gain_q15 == 32768 and .margin_q15 == 256 and
.equal_activation_words == (2*20*1087*512) and .equal_gradient_words == 15130880 and
.equal_carry_words == (2*6*512) and .equal_shift_words == (2*6*512*3) and
([.opening[].target_id] == [376,1155]) and ([.opening[].target_group] == [3,4]) and
([.opening[].label_index] == .opening_indices) and
all(.opening[]; .emitted_id == .physical_writer_id) and
(. as $r | all(range(2); . as $i | $r.pair_trace[$i][0:2] == [1,1] and
 $r.pair_trace[$i][2:4] == [$r.opening[$i].own_score_q15,$r.opening[$i].partner_score_q15] and
 $r.pair_trace[$i][5:8] == [0,0,$r.opening_indices[$i]])) and
(.gradient_i64le_sha256 | valid) and (.activation_i32le_sha256 | valid) and
(.memory | all(.[]; .free_bytes > 0 and .free_bytes <= .total_bytes)) and
(.milliseconds | .baseline_wall > 0 and .paired_wall > 0 and .total_wall >= .baseline_wall + .paired_wall)
