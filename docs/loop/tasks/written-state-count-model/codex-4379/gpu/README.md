# Wick CUDA suffix events

Copy this directory to a fresh private build directory on Wick, then run
`bash build-wick.sh`. The build uses CUDA 13.1's `nvcc` and emits the RTX 4090's
`sm_89` machine code. The build manifest binds the executable and its source and
runner. Run a fixture with `bash run-wick.sh INPUT.tsv OUTPUT.tsv`. The runner
verifies the manifest, takes the shared Wick lease without waiting, and requires
successful queries for the RTX 4090's identity, zero compute processes, and at most
32 MiB of used memory. The observed idle baseline was 4 MiB. It prints the
preflight receipt to stderr and keeps the lease until the executable exits.

Input is a nonempty headerless TSV with at most 65,536 rows. Each row has
`reset<TAB>id<TAB>mask`. The reset and mask fields are 0 or 1, the ID is an
unsigned 16-bit decimal, and the first row starts a sequence. The kernel
calculates the number of preceding tokens available within each sequence and
writes the eligible order, zero-based input offset, and original target ID to a
fixed slot. Masked inputs contribute context. Masked targets and first tokens
emit zero events. The host writes valid GPU slots as
`position<TAB>order<TAB>id`, in ascending position and order, to a new file.

The event coordinate identifies the exact suffix in the original input TSV.
Event identity is independently checked by the unit's comparator. Input parsing
and output formatting run on the host, and the only emitter is the CUDA kernel.

## Cold packed replay

In the private Wick directory, run `bash build-replay-wick.sh` to build the
second `sm_89` executable and its separate manifest. To replay the packed
artifact, run:

```sh
bash run-replay-wick.sh TABLE.bin CAP EOS_ID PROMPT_IDS_CSV
```

Use an empty quoted string for an empty prompt. The harness accepts a table up
to 32 MiB and a cap up to 4096 steps. Each replay acquires the same exclusive
Wick lease with the same idle checks. Standard output is the Rust reader's
trace format and standard error contains the preflight receipt.

The device receives the original packed bytes. It validates the format before
looking up any suffix, including when the cap is zero. Its numeric ID search
runs from the longest available tier down. Each selected record supplies the
original ID and its winner count, and that ID is appended to the device's
history before the next step. The device determines the final EOS, cap, or
miss. The host parses the CLI and formats the device trace.
