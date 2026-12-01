# 4387 exact retention and cold rank verification

Use the qualified 4380 SM89 merger with the explicit 4387 mode.

```sh
merge 20395534 DEFAULT.bin SHARDS.list GLOBAL.cells --exact-4387 EXACT.bin
verify-pack GLOBAL.cells DEFAULT.bin EXACT.bin
```

All output paths must be new paths on the same filesystem. Use a private run
directory and accept outputs only after the command and independent checks pass.
The prior CLI still selects the default allocation. The opt-in command emits
the same default table and the exact table from one global GPU reduction,
one election per suffix, and one set of tier heaps. It checks the fixed budget,
the expected default row vector, the exact byte length derived from the exact row
vector, both uncensored winner counts, and the censored supply floor for each
remaining tier. It drops the weakest retained order-4 winner and adds the next
ranked order-8 winner. It preserves the encoded rows at every other tier.

The Rust verifier cold-loads both tables and independently elects each suffix
winner from the ordered global candidate stream. It rejects malformed ordering,
duplicate successors, zero support, wrong sizes or row vectors, any missing
winner above either kept boundary, and any kept row that fails to match an elected
winner. It compares retained rows across tables with the one allowed exchange
and reports both rank boundaries for every tier. Verify aggregate vote mass
separately against the admitted exposure inventory.

Build and finite qualification on Wick use the following commands. Place the
four named source files in a new private build directory before executing them.

```sh
/usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o merge merge.cu
bash audit-sass.sh merge merge
rustc --edition=2021 -O -D warnings verify.rs -o verify-pack
./merge --finite-pack finite
cmp finite/legacy.bin finite/default.bin
./verify-pack finite/global.cells finite/default.bin finite/exact.bin
./verify-pack --finite
```

The first finite command exercises the production host packer with full-size
synthetic inventory, support ties, tied successors, and deficient supply.
It does not initialize CUDA. The last command exercises independent refusal
checks for an omitted higher-ranked tied key, wrong ID, wrong support, wrong
exchanges, duplicate keys and unverified retained rows. The full-size finite
fixture preserves the 20,395,526-byte default and emits a 20,395,534-byte exact
table. The physical fit and cold replay require their own approved run.
