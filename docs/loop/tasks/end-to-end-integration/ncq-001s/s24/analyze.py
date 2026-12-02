#!/usr/bin/env python3
"""NCQ S24: exact original-key custody, deterministic paired cosine diagnostics."""
import json,math,statistics,hashlib,pathlib
from collections import Counter
root=pathlib.Path(__file__).resolve().parent
raw=(root/'evidence/native72.jsonl').read_bytes()
rows=[json.loads(s) for s in raw.splitlines()]
STAGES=('question_after_actor','question_after_mark','question_assistant_end')
MODES=('n_source_actor_n','n_writer_n','q_writer_q','k_writer_k','q_writer_k_cos','q_writer_k_native')
assert len(rows)==18*2*2==72
for i in range(18):
    for reversed in (False,True):
        x,y=rows[(i*2+int(reversed))*2:(i*2+int(reversed))*2+2]
        assert (x['article'],x['reversed'],x['side'])==(i,reversed,0)
        assert (y['article'],y['reversed'],y['side'])==(i,reversed,1)
        assert x['writers']==y['writers'] or all(
            x['writers'][side]['writer']==y['writers'][side]['writer'] and
            x['writers'][side]['source_actor_end']==y['writers'][side]['source_actor_end']
            for side in (0,1)
        ),'source state must not depend on later question'
        for r in (x,y):
            assert r['split']=='train_exposed'
            assert r['native_score_top8_sparsemax_parity'] and r['source_key_lag_parity']
            assert len(r['writers'])==2
            assert r['query_actor_bpe_len']==r['writers'][r['side']]['actor_bpe_len']
            assert r['query_actor_end_step']<r['question_mark_step']<r['assistant_end_step']
            assert r['native_gold_margin']==r['writers'][r['side']]['native_source_score']-r['writers'][1-r['side']]['native_source_score']
            assert r['native_gold_preferred']==(r['native_gold_margin']>0)
            assert r['native_full_memory_top8_gold']==(r['writers'][r['side']]['full_memory_rank']<=8)
            for w in r['writers']:
                assert w['source_actor_end_step']<w['writer_step']<w['source_value_step']==w['writer_step']+1
                assert w['full_memory_rank']>=1
                assert w['native_sparse_weight']>=0
                for field in ('source_actor_end','writer'):
                    assert all(len(w[field][p])==64 for p in ('n','q','k'))
            for stage in STAGES:
                assert all(len(r[stage][p])==64 for p in ('n','q','k'))
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def cos(a,b):
    sq=dot(a,a)*dot(b,b)
    if not sq:return 0.
    return dot(a,b)/math.sqrt(sq)
def kv_score(a,b):
    return (dot(a,b)+(1<<17))>>18
def score(r,stage,mode,writer_side):
    q=r[stage];w=r['writers'][writer_side]
    if mode=='n_source_actor_n':return cos(q['n'],w['source_actor_end']['n'])
    if mode=='n_writer_n':return cos(q['n'],w['writer']['n'])
    if mode=='q_writer_q':return cos(q['q'],w['writer']['q'])
    if mode=='k_writer_k':return cos(q['k'],w['writer']['k'])
    if mode=='q_writer_k_cos':return cos(q['q'],w['writer']['k'])
    if mode=='q_writer_k_native':return kv_score(q['q'],w['writer']['k'])
    raise AssertionError(mode)
for r in rows:
    assert score(r,'question_assistant_end','q_writer_k_native',r['side'])-score(r,'question_assistant_end','q_writer_k_native',1-r['side'])==r['native_gold_margin']
for stage in STAGES:
    for mode in MODES:
        margins=[]
        correct_cos=[]
        wrong_cos=[]
        for r in rows:
            g=score(r,stage,mode,r['side'])
            w=score(r,stage,mode,1-r['side'])
            if mode!='q_writer_k_native':
                assert -1.0000001<=g<=1.0000001 and -1.0000001<=w<=1.0000001
            correct_cos.append(g);wrong_cos.append(w)
            margins.append(g-w)
        pairs=[margins[i]>0 and margins[i+1]>0 for i in range(0,72,2)]
        paired_sums=[margins[i]+margins[i+1] for i in range(0,72,2)]
        paired_bias=[abs(margins[i]-margins[i+1]) for i in range(0,72,2)]
        summaries={
            'stage':stage,'mode':mode,'questions':72,'source_order_pairs':36,'articles':18,
            'single_correct_preference':sum(m>0 for m in margins),
            'reciprocal_correct_pairs':sum(pairs),
            'both_orders_reciprocal_articles':sum(pairs[i] and pairs[i+1] for i in range(0,36,2)),
            'positive_paired_discriminative_sum':sum(d>0 for d in paired_sums),
            'median_paired_discriminative_sum':statistics.median(paired_sums),
            'median_abs_paired_source_bias':statistics.median(paired_bias),
            'median_correct_score':statistics.median(correct_cos),
            'median_wrong_score':statistics.median(wrong_cos),
        }
        print(json.dumps(summaries,sort_keys=True))
print(json.dumps({
    'schema':'ncq001s24/1','original_train_articles':18,'original_native_prompts':72,
    'source_order_pairs':36,'actor_bpe_lengths':dict(sorted(Counter(r['query_actor_bpe_len'] for r in rows).items())),
    'original_model_changed':False,'training_or_optimizer':False,'original_S21_test_opened':False,
    'raw_sha256':hashlib.sha256(raw).hexdigest()},sort_keys=True))
