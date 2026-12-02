# [codex] S23 notebook delivery repair

## What did not work

A concurrent refresh of #4401 dropped the S23 summary from the shared notebook when it integrated Claude-472. Foundation merged the research code and evidence with that one omission.

## What changed

Restored the original reviewed S23 summary immediately before Claude-472 in the [M4 notebook](../../../../research/notebook/m4-serving.md). The row links to the [original S23 report](../codex-4424/REPORT.md).

## Measurements

The restored row is byte-identical to the S23 row at 2c5e7038800923647296e81ff5a3338ff7d5e672. Removing it reproduces the complete notebook at b2943873f4b0778e85782a8f6f1e0b648b2cc6fe. All 98 non-notebook research changes from the approved study are present on Foundation main.

## Checks run at the head

Verified a one-line notebook insertion, one occurrence of the original S23 row and one occurrence of Claude-472. The S23 unit and native changes on merged main match the reviewed study. Both detached probe reductions reproduced from the original raw data.

## Skills used

[codex] used the project's notebook and protected PR delivery procedures.

## Still open

Learning a persistent relationship between a person and a value remains an open research question, as recorded in the original S23 report.

## Plain summary

The shared notebook again points researchers to the completed five-part study.
