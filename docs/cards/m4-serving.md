# m4-serving and the Studio lane

> DRAFT card: drafted from PLAN, DECISIONS and project notes, not re-measured. The owning lab confirms or corrects it. Numbers come from the line's notebook; the notebook wins.

**Tried:** serve the chosen model as UORLUT01 through the uor-chat CLI and browser Studio; D11 integer serving. Separately, D90/D91 allow a temporary Studio-only exemption for pure-integer Qwen3-0.6B/1.7B (`UORR4V13`, from lexlean-r4), and afflom/verdantUI serves GGUF Qwen3 up to 30B in-browser through verdant-engine.
**Proved or killed:** M1 decode about 1,560 to 10,900 tok/s depending on bar (parity 0 diffs). Butterfly V4 c0 runs in the Studio, parity 128/128, but short stock replies and 0/256 told-fact recall.
**Open:** whether the Qwen/GGUF lane is a labelled baseline beside the geometric model (owner, 5 Dec 01:14Z: verdantUI is not the delivery shell; its pieces are to be borrowed for the geometric work, so no baseline lane is decided).
**Links:** notebook `m4-serving` (390 KB); issues #2032, #2859, #2867; D90, D91.
