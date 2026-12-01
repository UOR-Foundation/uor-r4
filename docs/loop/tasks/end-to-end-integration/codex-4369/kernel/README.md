# Paired native opening derivative

Apply `paired.patch` after the pinned #4364 strongest-rival patch. The existing coarse and fine terms execute first. The paired branch subsequently touches two coarse derivative words on the positively supervised opening and leaves the existing loss counters as legacy loss counters. The new branch launches through `bfy_v3_pair_batch_fwd_bwd_kernel`. The existing #4364 entry point remains available in the separately built legacy cubin.

The parameters appended after `out_opening_trace` are the pair rows pointer, row count, epoch, margin, gain, and pair trace pointer. Row count zero disables the branch. Row count two requires one CUDA block per record. An enabled launch uses two rows of eight signed 64-bit words.

| Input word | Value |
|---|---|
| 0–3 | Physical row (0 or 1), positive launch epoch, supervised opening label index, original target token ID |
| 4–7 | Own group, partner group, expected own score, expected partner score |

The caller supplies the expected words from a same-checkpoint opening prepass. The device binds the row and epoch, checks the supervised label and permuted own group and compares the live own and partner score words. Both groups must be distinct, reciprocal across the two rows, and eligible. The reciprocal gap uses the two verified own-minus-partner differences in widened signed arithmetic. Strictly below the margin, subtract gain from the own coarse derivative and add it to the partner derivative after the legacy terms, clipping each result to ±2²². Gain zero still checks the opening and leaves the gradient words untouched.

The trace has eight signed 64-bit words per row, initially zero. The words are visits, status, actual own score, actual partner score, reciprocal gap, derivative gain applied, number of clipped derivative words, and observed supervised label index. Status 1 accepts, −1 refuses the shape, −2 refuses identity/configuration, −3 refuses live score words, and −4 refuses a second visit. An absent supervised opening leaves visits and status zero. Device blocks may finish independently, so both accepted one-visit traces are required before any optimizer invocation. Refuse and discard gradient buffers on any mismatch.

```sh
c++ -std=c++17 -O2 -Wall -Wextra -Werror -fsanitize=undefined host_finite.cc -o /private/path/host-finite
/private/path/host-finite
NVCC=/usr/local/cuda-13.1/bin/nvcc CUOBJDUMP=/usr/local/cuda-13.1/bin/cuobjdump bash build.sh /private/path/new-build
```

The host finite check exercises both row signs, zero gain, inactive equality, wrong score, wrong row/index/epoch/token/group, mask refusal, saturating sums and a duplicate visit. The AOT build compiles both source variants for sm_89, disassembles the cubins and checks the opcode inventories against an integer allowlist. It also compares disassembly for the unchanged writer and optimizer entry points byte for byte. These checks do not execute a CUDA kernel.
