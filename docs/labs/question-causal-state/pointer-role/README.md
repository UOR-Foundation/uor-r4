# Terminal question pointer eligibility

The Wick-only `role-writer ARTIFACT nothing|home native|block|assistant INPUT`
reuses the sealed form-order writer and its D11, frozen rows, verified retry,
third-period states, home handoff, source-period release, and job carry. Build
against the sealed form-order source with `native.patch` applied from its root
and `form_order.rs` copied to `crates/uor-r4-discrete/src/form_order.rs`.

The only eligible lookup is the form-1223-only carry immediately following the
authenticated source-period release and repeated job onset. The block arm
makes pointer slots ineligible when their actual resolved address is inside the
current user's terminal question clause. The clause uses the final assistant
marker, current user marker, final question mark, and last preceding period
inside the current user turn. Ineligible entries cannot supply either a
winning token or same-token provenance, including the explaining and agreement
paths. The held rows are copied for this lookup, leaving the artifact untouched.
Literals, other entries, evidence counts, and the ranker are preserved.

The assistant arm supplies a diagnostic relation for the same stock pointer
entry when it resolves into that question clause. Its reference position is
one token after the matched onset at the beginning of the current emitted
reply, bounded within the completed first sentence. The binding reuses the
direct pointer resolver with a private `Place` copy whose anchor is the
current end of the prefix. All other entries retain their ordinary prompt-end
anchor. The resolver reads the actual token at that absolute address. This
entry keeps its slot, class, rank, and evidence and competes in the normal
writer. The normal winner and output metadata carry the selected absolute
source. The writer receives no reference answer or labels for the control.

A stock form pointer is prompt-anchored and cannot read an address in the
current generated reply. The diagnostic binding is reply-relative even when
its offset fits the trained family. The trace also says whether the relative
offset fits that family's back range of 0–15. Offsets beyond that range fit the
direct runtime resolver's byte field and occur only through the diagnostic
binding. No new serialized entry or trained capability is claimed.

`calibrate-wick.sh` checks native parity against the sealed predecessor outputs
after removing only newly introduced trace fields. Its historical controls
compare the three arms under both states, require identical pre-boundary
steps, check wrong-role source exclusion, and verify the real assistant source
in the selected row and emitted integer step. Finite Rust tests additionally
vary the token at the assistant source, exercise same-ID provenance exclusion,
and keep a same-ID pointer into the current user's earlier fact eligible.

`calibrate-off-boundary.sh` keeps the same historical prompt and verified
ordinary output, selects the home-only route, and clears the two supplied job
and home source addresses. With no armed target, complete writer outputs
agree under both fixed states and all three arms after removal of the arm
label. The runtime suite also passes all 72 tests.
