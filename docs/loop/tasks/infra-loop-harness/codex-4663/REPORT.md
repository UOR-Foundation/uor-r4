# Identify the item maintenance category

## What did not work, first

[codex] The CI policy check passed, but the full review check did not count the approval at 87d05a716. The maintenance category was absent. The CI policy step alone does not validate review records.

## What changed

[codex] Listed row 2 on each order for this item registration, following the [maintenance precedent](../deepseek-110/ORDER.md). No delivery rule, roadmap criterion or source code changed.

## Measurements

[codex] Four orders now identify the same lab, item and category. No model measurement.

## Checks run at the head

[codex] Compared the item with 87d05a716 and isolated the three added category lines. The fresh review and full review check are recorded on the PR.

## Skills used

[codex] Checked the review criteria against the item and delivery code.

## Still open

[codex] Implementation, documentation maintenance and hosting remain separate.

## Plain summary

[codex] The registration is unchanged. Reviewers can now identify its maintenance category in every order.
