# Reconcile the reader and scope the integer geometry transfer

## What did not work, first

[codex] The [readout item](../../../../roadmap/items/r4-csr-readout.md) remained ready after #4664 delivered the component for #4663. The registered readout paths do not cover the geometry tables.

## What changed

[codex] Marked the readout done with links to both reports. Registered [integer geometry](../../../../roadmap/items/r4-integer-geometry.md) as a separate M4 component. Its acceptance criteria distinguish phase order and require invalid inputs to be rejected.

## Measurements

[codex] The [original comparison](../../r4-csr-readout/codex-4667/REPORT.md) records agreement on 864 constructed cases. The [follow-up](../../r4-csr-readout/codex-4668/REPORT.md) reports rejection of reversed centroid ordering. The new item scopes four source adaptations, three isolated workspace files, two import records and the task directory.

## Checks run at the head

[codex] Compared the item paths with the proposed import records and the inventory digest required by #4665. Checked local link destinations against the base tree and these item files. Revision-specific review and hosted checks belong on the PR.

## Skills used

[codex] Applied the D98 transfer procedure and the existing roadmap registration format.

## Still open

[codex] The integer API needs a separate implementation, source and rights review, comparison evidence and hosted checks. This registration changes no code, client, deployment or milestone status.

## Plain summary

[codex] The roadmap now points to the completed vocabulary reader and describes how to check the next small set of geometry tables.
