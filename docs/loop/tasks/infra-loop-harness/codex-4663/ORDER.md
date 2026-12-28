# Register the item maintenance category on the review chain

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `5ff7189012902f2d7939b59e74e6d757dbc4cf3e`.
Setup row: 2 (item-file maintenance).

## Goal

[codex] References #2904 and #4659. Registration 6d75a4de1 followed 5cc3e38a0, criteria 51c5cbb36 followed b6cee2340 and scope 87d05a716 followed 3df405646. The review check identified the missing item maintenance category in this chain. Preserve the reviewed item and add the same category to each order.

## Scope

Only this order and report, and one category line in each of the three earlier orders of this PR. Keep existing commits unchanged.

## Cancel probe

Stop for a different category in any order, a different task, an overlapping claim or any protected change.

## Done when

Verify the registration at 87d05a716 is unchanged, every order identifies the same item and category, and the full review check counts a fresh approval on the new head before queueing.

## Stop and ask if

Stop for any change to delivery policy or authority.
