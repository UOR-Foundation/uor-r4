# Flock / rank-table reads (softmax-free attention) (moved)

![flock read: what happens, and the math](../figures/mechanisms/flock-read.svg)

**Where this sits now (2 December 2026).** The status above is the 31 October review; it is not a
statement about the backend line. That line trains a dense ternary core on the 941 M-token reasoning
corpus and reads it out with an int8 dot product. The measured state of every line, including this
one, is in the [research journal](../research/JOURNAL.md).

This brief is now **[Flock read (starling / murmuration neighbour read)](flock-read.md)**. The original brief is archived byte-identical at [archive/mechanisms/flock-rank-reads-2026-10-20.md](../../archive/mechanisms/flock-rank-reads-2026-10-20.md).
