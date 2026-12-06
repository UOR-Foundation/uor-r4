#!/bin/bash
cd /workspace/c521
( NOCTX=1 ./podrun.sh Z0 20261128 200000000 2 50000000 > Z0.nohup 2>&1; echo "Z0 rc=$? $(date -u +%T)" >> full.status
  ./podrun.sh Z18 20261128 200000000 2 50000000 > Z18.nohup 2>&1; echo "Z18 rc=$? $(date -u +%T)" >> full.status ) &
( CUDA_GPU=1 C521_BIN=/workspace/c521/bin22/butterfly-v4 ./podrun.sh Z22 20261128 200000000 2 50000000 > Z22.nohup 2>&1; echo "Z22 rc=$? $(date -u +%T)" >> full.status ) &
wait; echo ALL_DONE >> full.status
