# Readback of recurrent fact credit

The grader reads the signed CUDA trace and the stock optimizer omission receipt without running a model or optimizer. Check the sealed raw packet before reading it. The finite mode expects the observer's adjacent, delayed, and zero-mask trace and the corresponding optimizer fixture receipt. The TRAIN and fixed modes require independently recorded optimizer and observer receipts to agree on row identity, parameter tape digest, layer and cohort.

For every coordinate, the grader recomputes the saturated sum of incoming carry and local read credit, then both integer branches after the write and complementary keep gates. It checks the write-gate range and equality across each quaternion, exact outgoing-to-incoming alignment between adjacent positions, the terminal zero, and the BOS reset against the captured pre-reset output. It checks that a zero bound produces zero key and value pullbacks and that a zero rotation produces zero pre-reset carry. It checks the zero key/query scalar required by the tangent and the zero-projection-to-zero-parameter implication. The trace omits the primal rotor, key, value, and query quaternion operands and the forward gate input. The grader verifies the observed gate multiplication and reset exactly and uses the uninstrumented CUDA comparison and the finite independent native implementation for the full projection and rotation equations.

For each annotated source span, the grader reconstructs the signed sum of the exact per-token key, value, and query parameter vectors. It binds their support to the optimizer's receipt and records sign, L1, and support alongside the isolated and full-minus-span update counts. The fixed-target comparisons hold target ID, rival metadata and teacher prefix fixed. Question text differs by one input ID in the canonical date pair and six in the canonical rank pair. A preference by gradient magnitude does not establish fact selection.

```sh
v4-fact-credit-reading finite DEVICE_FINITE FINITE_OMISSION finite.jsonl > finite.json
v4-fact-credit-reading train RAW/train RAW/train/omission.json train.jsonl > train.json
v4-fact-credit-reading fixed RAW/fixed RAW/fixed/omission.json fixed.jsonl > fixed.json
jq -n --slurpfile finite finite.json --slurpfile train train.json \
  --slurpfile fixed fixed.json --slurpfile trows train.jsonl \
  --slurpfile frows fixed.jsonl -f dashboard.jq > dashboard.json
```

The unit test exercises a saturated sum, a nonzero gate that rounds small write credit to zero, BOS discard and rejection of a one-word gate-output mutation. The finite physical controls exercise adjacent and delayed source credit and zero-mask exclusion. The dashboard lists axes in raw order and optimizer slices as key, value and query, each with Q12 diagonal followed by Q15 shears. In the batch receipt, A denotes requested and B denotes rival across the cohort.
