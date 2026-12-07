# claude-535 recall ladder on Wick: K=64 shifted read finished

Written by publish.sh at 2026-12-07T23:23:41Z. Arms: A = trunk, B = trunk + read, C = trunk + read with shifted key.
d128, 2 layers, batch 64, eval every 100 steps on 2000 samples; UOR_READ_GAIN=0.01 on B and C. Synthetic test, one binary: commit f31774dcf.
status is the exit code from chain.log, or 'running'. Raw logs: wick:/mnt/plexpool/uor-r4-archive/c535/runs/<run>.jsonl

| run | status | last step | acc | loss | first step acc>0.5 | first step acc>0.99 |
|---|---|---|---|---|---|---|
| B-recall-k4-a512-lr1e-4-s1 | rc=124 | 28800 | 0.9815 | 0.05958962440490723 | 8000 | none |
| B-recall-k4-a512-lr1e-4-s2 | rc=124 | 27900 | 0.4385 | 0.680700957775116 | none | none |
| B-recall-k4-a512-lr1e-4-s3 | rc=124 | 27600 | 0.2315 | 0.7479161024093628 | none | none |
| C-recall-k16-a512-lr4.6e-4-s1 | rc=124 | 20500 | 1.0 | 4.76837158203125E-7 | 300 | 600 |
| C-recall-k16-a512-lr4.6e-4-s2 | rc=124 | 20700 | 1.0 | 0.0 | 400 | 700 |
| C-recall-k16-a512-lr4.6e-4-s3 | rc=124 | 21400 | 1.0 | 4.76837158203125E-7 | 300 | 600 |
| C-recall-k32-a512-lr4.6e-4-s1 | rc=124 | 23000 | 1.0 | 4.76837158203125E-7 | 400 | 600 |
| C-recall-k32-a512-lr4.6e-4-s2 | rc=124 | 22800 | 1.0 | 0.0 | 400 | 600 |
| C-recall-k32-a512-lr4.6e-4-s3 | rc=0 | 30000 | 1.0 | 0.0 | 400 | 600 |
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
| C-recall-k64-a512-lr4.6e-4-s1 | rc=1 | 9100 | 1.0 | 8.742063073441386E-7 | 600 | 900 |
| C-recall-k64-a512-lr4.6e-4-s2 | rc=1 | 8900 | 1.0 | 0.000001430511474609375 | 500 | 700 |
| C-recall-k64-a512-lr4.6e-4-s3 | rc=1 | 9100 | 0.9995 | 0.0 | 500 | 700 |

## Last 30 lines of chain.log

```
2026-12-07T22:18:46Z RUN_DONE B-recall-k4-a512-lr1e-4-s2 rc=124 sec=1800 last_step=27900 acc=0.4385 loss=0.680700957775116 first50=none
2026-12-07T22:18:46Z RUN_ERR B-recall-k4-a512-lr1e-4-s2: 
2026-12-07T22:19:01Z RUN_DONE B-recall-k4-a512-lr1e-4-s3 rc=124 sec=1800 last_step=27600 acc=0.2315 loss=0.7479161024093628 first50=none
2026-12-07T22:19:01Z RUN_ERR B-recall-k4-a512-lr1e-4-s3: 
2026-12-07T22:21:17Z RUN_DONE C-recall-k16-a512-lr4.6e-4-s1 rc=124 sec=1800 last_step=20500 acc=1.0 loss=4.76837158203125E-7 first50=300
2026-12-07T22:21:18Z RUN_ERR C-recall-k16-a512-lr4.6e-4-s1: 
2026-12-07T22:21:33Z RUN_DONE C-recall-k16-a512-lr4.6e-4-s2 rc=124 sec=1801 last_step=20700 acc=1.0 loss=0.0 first50=400
2026-12-07T22:21:33Z RUN_ERR C-recall-k16-a512-lr4.6e-4-s2: 
2026-12-07T22:21:48Z RUN_DONE C-recall-k16-a512-lr4.6e-4-s3 rc=124 sec=1801 last_step=21400 acc=1.0 loss=4.76837158203125E-7 first50=300
2026-12-07T22:21:48Z RUN_ERR C-recall-k16-a512-lr4.6e-4-s3: 
2026-12-07T22:21:48Z STAGE_DONE priority-k16
2026-12-07T22:21:51Z RUN_START C-recall-k32-a512-lr4.6e-4-s1
2026-12-07T22:22:06Z RUN_START C-recall-k32-a512-lr4.6e-4-s2
2026-12-07T22:51:51Z RUN_DONE C-recall-k32-a512-lr4.6e-4-s1 rc=124 sec=1800 last_step=23000 acc=1.0 loss=4.76837158203125E-7 first50=400
2026-12-07T22:51:51Z RUN_ERR C-recall-k32-a512-lr4.6e-4-s1: 
2026-12-07T22:51:51Z WAIT before priority k=32 s=3: other_gpu_pids=[1853880 ] free_mib=18609
2026-12-07T22:52:06Z RUN_DONE C-recall-k32-a512-lr4.6e-4-s2 rc=124 sec=1800 last_step=22800 acc=1.0 loss=0.0 first50=400
2026-12-07T22:52:06Z RUN_ERR C-recall-k32-a512-lr4.6e-4-s2: 
2026-12-07T22:55:51Z RUN_START C-recall-k32-a512-lr4.6e-4-s3
2026-12-07T23:07:30Z RUN_DONE C-recall-k32-a512-lr4.6e-4-s3 rc=0 sec=699 last_step=30000 acc=1.0 loss=0.0 first50=400
2026-12-07T23:07:30Z STAGE_DONE priority-k32
2026-12-07T23:07:35Z RUN_START C-recall-k64-a512-lr4.6e-4-s1
2026-12-07T23:12:58Z RUN_DONE C-recall-k64-a512-lr4.6e-4-s1 rc=1 sec=323 last_step=9100 acc=1.0 loss=8.742063073441386E-7 first50=600
2026-12-07T23:12:58Z RUN_ERR C-recall-k64-a512-lr4.6e-4-s1: Error: DriverError(CUDA_ERROR_OUT_OF_MEMORY, "out of memory") 
2026-12-07T23:12:58Z RUN_START C-recall-k64-a512-lr4.6e-4-s2
2026-12-07T23:18:09Z RUN_DONE C-recall-k64-a512-lr4.6e-4-s2 rc=1 sec=311 last_step=8900 acc=1.0 loss=0.000001430511474609375 first50=500
2026-12-07T23:18:09Z RUN_ERR C-recall-k64-a512-lr4.6e-4-s2: Error: DriverError(CUDA_ERROR_OUT_OF_MEMORY, "out of memory") 
2026-12-07T23:18:09Z RUN_START C-recall-k64-a512-lr4.6e-4-s3
2026-12-07T23:23:27Z RUN_DONE C-recall-k64-a512-lr4.6e-4-s3 rc=1 sec=318 last_step=9100 acc=0.9995 loss=0.0 first50=500
2026-12-07T23:23:27Z RUN_ERR C-recall-k64-a512-lr4.6e-4-s3: Error: DriverError(CUDA_ERROR_OUT_OF_MEMORY, "out of memory") 
```
