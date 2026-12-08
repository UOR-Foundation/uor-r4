#!/usr/bin/env python3
"""AR019a descriptive scale, loss, and untrained controls. No new training."""
import sys,json,statistics as st,gzip,collections,math
from pathlib import Path
BOOKS=[11,84,98,345]
BLOCKS=[2,4,8,16,32,64]
def median(x):return st.median(x) if x else None
def main():
 assert len(sys.argv)==4,"compile_results.py MANIFEST METRICS_JSONL NATIVE_GZIP"
 manifest=json.loads(Path(sys.argv[1]).read_text())
 metrics=[json.loads(line) for line in Path(sys.argv[2]).read_text().splitlines()]
 met={(r["model_tag"],r["book"],r["condition"],r["representation"]):r
      for r in metrics if r["stage"]=="metric"}
 assert len(met)==46*5+4
 streams={}
 with gzip.open(sys.argv[3],"rt") as src:
  for line in src:
   r=json.loads(line)
   if r["stage"]=="stream":
    key=r["model_tag"],r["book"],r["condition"]
    assert key not in streams
    streams[key]=r
 assert len(streams)==46
 expected=["ordered","token_shuffled","block2_shuffled",
   "block4_shuffled","block8_shuffled","block16_shuffled",
   "block32_shuffled","block64_shuffled",
   "sentence_shuffled","paragraph_shuffled"]
 manifest_group={(d["book"],v["condition"]):(v["group_count"],v["evaluable"])
     for d in manifest["documents"] for v in d["variants"]}
 summary={"books":BOOKS,"conditions":expected,"representations":{},
    "loss_and_prediction":{},"untrained_control":{},
    "paragraph_invalid_books":[],"sentence_groups":{},
    "interpretive_boundary":"4 books, 256 BPE, interval 16 sampled true native loss per stream; TwoNN estimated on correlated 256 causal states; no demonstrated fractal law."}
 for book in BOOKS:
  summary["sentence_groups"][str(book)]=manifest_group[book,"sentence_shuffled"][0]
  if not manifest_group[book,"paragraph_shuffled"][1]:
   summary["paragraph_invalid_books"].append(book)
 for rep in ["writer_k64","q64","coarse_hidden","fine_hidden"]:
  table={}
  for condition in expected:
   vals=[met["frozen",book,condition,rep]["twonn_dimension"] for book in BOOKS]
   slopes=[met["frozen",book,condition,rep]["median_mst_slope"] for book in BOOKS]
   valid=[met["frozen",book,condition,rep]["median_mst_dimension_if_stable"] for book in BOOKS]
   table[condition]={"twonn_median":median([v for v in vals if v is not None]),
      "twonn_by_book":dict(zip(BOOKS,vals)),
      "median_mst_slope":median(slopes),
      "stable_mst_dimension_books":sum(v is not None for v in valid)}
  decrease=[]
  for book in BOOKS:
   orig=met["frozen",book,"ordered",rep]["twonn_dimension"]
   sequence=[abs(met["frozen",book,f"block{b}_shuffled",rep]["twonn_dimension"]-orig)
       for b in BLOCKS]
   # Directional consistency of a presumed hierarchy: larger intact blocks
   # should generally bring the proxy closer to natural-order geometry.
   decrease.append({"book":book,"abs_dist_to_order_by_block":sequence,
      "adjacent_progress_count":sum(sequence[i+1]<=sequence[i] for i in range(5))})
  table["block_ladder"]={"blocks":BLOCKS,"per_book":decrease,
     "total_monotone_improving_transitions":sum(r["adjacent_progress_count"] for r in decrease),
     "maximum_transitions":len(BOOKS)*5}
  table["original_less_than_full_shuffle_books"]=sum(
       met["frozen",book,"ordered",rep]["twonn_dimension"]<
       met["frozen",book,"token_shuffled",rep]["twonn_dimension"] for book in BOOKS)
  summary["representations"][rep]=table
 for condition in expected:
  source=[streams["frozen",book,condition] for book in BOOKS]
  summary["loss_and_prediction"][condition]={
      "book_count":4,"observed_next_BPE_comparisons":4*255,
      "correct_next_BPE":sum(r["native_next_token_correct_count"] for r in source),
      "total_original_native_loss_samples":4*16,
      "sampled_original_native_next_BPE_loss_sum":sum(r["native_next_token_loss_sample_sum"] for r in source),
      "per_book_loss":{str(book):streams["frozen",book,condition]["native_next_token_loss_sample_sum"]
        for book in BOOKS},
      "condition_evaluable_books":sum(manifest_group[b,condition][1] for b in BOOKS)}
 for book in [11,84]:
  for condition in ["ordered","token_shuffled","block16_shuffled"]:
   summary["untrained_control"][f"{book}/{condition}"]={
     "frozen_loss":streams["frozen",book,condition]["native_next_token_loss_sample_sum"],
     "untrained_loss":streams["untrained",book,condition]["native_next_token_loss_sample_sum"],
     "frozen_correct":streams["frozen",book,condition]["native_next_token_correct_count"],
     "untrained_correct":streams["untrained",book,condition]["native_next_token_correct_count"],
     "frozen_writer_twonn":met["frozen",book,condition,"writer_k64"]["twonn_dimension"],
     "untrained_writer_twonn":met["untrained",book,condition,"writer_k64"]["twonn_dimension"],
     "frozen_q_twonn":met["frozen",book,condition,"q64"]["twonn_dimension"],
     "untrained_q_twonn":met["untrained",book,condition,"q64"]["twonn_dimension"],
    }
 print(json.dumps(summary,sort_keys=True,indent=2))
if __name__=="__main__":main()
