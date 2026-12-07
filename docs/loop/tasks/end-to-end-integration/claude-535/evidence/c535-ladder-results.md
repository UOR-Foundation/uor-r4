# claude-535 recall ladder on Wick: after stage a-C

Written by publish.sh at 2026-12-07T21:49:17Z. Arms: A = trunk, B = trunk + read, C = trunk + read with shifted key.
d128, 2 layers, batch 64, eval every 100 steps on 2000 samples; UOR_READ_GAIN=0.01 on B and C. Synthetic test, one binary: commit f31774dcf.
status is the exit code from chain.log, or 'running'. Raw logs: wick:/mnt/plexpool/uor-r4-archive/c535/runs/<run>.jsonl

| run | status | last step | acc | loss | first step acc>0.5 | first step acc>0.99 |
|---|---|---|---|---|---|---|
| B-recall-k4-a512-lr1e-4-s1 | running | 2200 | 0.2205 | 1.1509406566619873 | none | none |
| B-recall-k4-a512-lr1e-4-s2 | running | 1100 | 0.0895 | 1.2805709838867188 | none | none |
| B-recall-k4-a512-lr1e-4-s3 | running | 400 | 0.0055 | 1.2857087850570679 | none | none |
| C-recall-k4-a512-lr1e-2-s1 | rc=0 | 30000 | 1.0 | 0.0 | 300 | 2400 |
| C-recall-k4-a512-lr1e-2-s2 | rc=0 | 30000 | 1.0 | 0.0 | 300 | 2500 |
| C-recall-k4-a512-lr1e-2-s3 | rc=0 | 30000 | 1.0 | 0.0000019073486328125 | 300 | 3000 |
| C-recall-k4-a512-lr1e-4-s1 | rc=0 | 30000 | 1.0 | 0.0 | 500 | 600 |
| C-recall-k4-a512-lr1e-4-s2 | rc=0 | 30000 | 1.0 | -2.384185791015625E-7 | 400 | 600 |
| C-recall-k4-a512-lr1e-4-s3 | rc=0 | 30000 | 1.0 | 2.384185791015625E-7 | 500 | 600 |
| C-recall-k4-a512-lr2.2e-3-s1 | rc=0 | 30000 | 1.0 | 0.0 | 300 | 900 |
| C-recall-k4-a512-lr2.2e-3-s2 | rc=0 | 30000 | 1.0 | 9.5367431640625E-7 | 400 | 1300 |
| C-recall-k4-a512-lr2.2e-3-s3 | rc=0 | 30000 | 1.0 | 0.0 | 400 | 1100 |
| C-recall-k4-a512-lr4.6e-4-s1 | rc=0 | 30000 | 1.0 | 0.0 | 200 | 400 |
| C-recall-k4-a512-lr4.6e-4-s2 | rc=0 | 30000 | 1.0 | 0.0 | 200 | 400 |
| C-recall-k4-a512-lr4.6e-4-s3 | rc=0 | 30000 | 1.0 | 0.0 | 200 | 400 |

## Last 30 lines of chain.log

```
2026-12-07T20:10:06Z RUN_START C-recall-k4-a512-lr1e-4-s3
2026-12-07T20:28:44Z RUN_DONE C-recall-k4-a512-lr1e-4-s1 rc=0 sec=1148 last_step=30000 acc=1.0 loss=0.0 first50=500
2026-12-07T20:28:44Z WAIT before C recall 4 512 4.6e-4 1 30000: other_gpu_pids=[1382709 ] free_mib=17346
2026-12-07T20:29:13Z RUN_DONE C-recall-k4-a512-lr1e-4-s2 rc=0 sec=1162 last_step=30000 acc=1.0 loss=-2.384185791015625E-7 first50=400
2026-12-07T20:29:30Z RUN_DONE C-recall-k4-a512-lr1e-4-s3 rc=0 sec=1164 last_step=30000 acc=1.0 loss=2.384185791015625E-7 first50=500
2026-12-07T20:29:44Z RUN_START C-recall-k4-a512-lr4.6e-4-s1
2026-12-07T20:29:59Z WAIT before C recall 4 512 4.6e-4 2 30000: other_gpu_pids=[1399750 ] free_mib=22349
2026-12-07T20:33:59Z RUN_START C-recall-k4-a512-lr4.6e-4-s2
2026-12-07T20:34:14Z WAIT before C recall 4 512 4.6e-4 3 30000: other_gpu_pids=[1415225 ] free_mib=20272
2026-12-07T20:49:14Z RUN_DONE C-recall-k4-a512-lr4.6e-4-s1 rc=0 sec=1170 last_step=30000 acc=1.0 loss=0.0 first50=200
2026-12-07T20:53:16Z RUN_DONE C-recall-k4-a512-lr4.6e-4-s2 rc=0 sec=1157 last_step=30000 acc=1.0 loss=0.0 first50=200
2026-12-07T20:58:36Z RUN_START C-recall-k4-a512-lr4.6e-4-s3
2026-12-07T20:58:51Z RUN_START C-recall-k4-a512-lr2.2e-3-s1
2026-12-07T20:59:06Z WAIT before C recall 4 512 2.2e-3 2 30000: other_gpu_pids=[1497031 ] free_mib=20962
2026-12-07T21:09:06Z RUN_START C-recall-k4-a512-lr2.2e-3-s2
2026-12-07T21:20:57Z RUN_DONE C-recall-k4-a512-lr4.6e-4-s3 rc=0 sec=1341 last_step=30000 acc=1.0 loss=0.0 first50=200
2026-12-07T21:20:57Z RUN_START C-recall-k4-a512-lr2.2e-3-s3
2026-12-07T21:21:32Z RUN_DONE C-recall-k4-a512-lr2.2e-3-s1 rc=0 sec=1361 last_step=30000 acc=1.0 loss=0.0 first50=300
2026-12-07T21:21:32Z RUN_START C-recall-k4-a512-lr1e-2-s1
2026-12-07T21:31:39Z RUN_DONE C-recall-k4-a512-lr2.2e-3-s2 rc=0 sec=1353 last_step=30000 acc=1.0 loss=9.5367431640625E-7 first50=400
2026-12-07T21:31:39Z RUN_START C-recall-k4-a512-lr1e-2-s2
2026-12-07T21:38:17Z RUN_DONE C-recall-k4-a512-lr2.2e-3-s3 rc=0 sec=1040 last_step=30000 acc=1.0 loss=0.0 first50=400
2026-12-07T21:38:17Z RUN_START C-recall-k4-a512-lr1e-2-s3
2026-12-07T21:38:52Z RUN_DONE C-recall-k4-a512-lr1e-2-s1 rc=0 sec=1040 last_step=30000 acc=1.0 loss=0.0 first50=300
2026-12-07T21:45:37Z RUN_DONE C-recall-k4-a512-lr1e-2-s2 rc=0 sec=838 last_step=30000 acc=1.0 loss=0.0 first50=300
2026-12-07T21:48:31Z RUN_DONE C-recall-k4-a512-lr1e-2-s3 rc=0 sec=614 last_step=30000 acc=1.0 loss=0.0000019073486328125 first50=300
2026-12-07T21:48:31Z STAGE_DONE a-C
2026-12-07T21:48:31Z RUN_START B-recall-k4-a512-lr1e-4-s1
2026-12-07T21:48:46Z RUN_START B-recall-k4-a512-lr1e-4-s2
2026-12-07T21:49:01Z RUN_START B-recall-k4-a512-lr1e-4-s3
```
