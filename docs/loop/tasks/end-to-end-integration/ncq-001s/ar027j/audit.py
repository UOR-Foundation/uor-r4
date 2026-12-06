#!/usr/bin/env python3
"""AR027j original native source-rank saved-only audit.
An identity/rank/shift re-evaluation; original native forward is NOT rerun here.
"""
import collections,hashlib,json,statistics,sys
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKEN="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"

def require(c,msg):
    if not c:raise AssertionError(msg)

def original_sparsemax(z):
    # Independent exact integer reproduction of native sparsemax from saved scores.
    support=1
    running=0
    support_sum=z[0]
    for i,value in enumerate(z):
        running+=value
        if 32768+(i+1)*value>running:
            support=i+1
            support_sum=running
    tau=(support_sum-32768)//support
    return [max(value-tau,0) for value in z],support

def recompute_variant(original,shift):
    ordered=sorted(original,key=lambda x:(-(x['score']>>shift),x['absolute_index']))[:8]
    z=[row['score']>>shift for row in ordered]
    weights,support=original_sparsemax(z)
    top=[{'writer_step':row['writer_step'],
          'value_step':row['value_step'],
          'scaled_score':row['score']>>shift,
          'weight_q15':weights[i]} for i,row in enumerate(ordered)]
    return top,support

def audit(path,topology):
    raw=Path(path).read_bytes()
    lines=[json.loads(x) for x in raw.splitlines()]
    require(dict(collections.Counter(x['stage'] for x in lines))==
            {'seal':1,'identity_parity':1,'AR027J_FROZEN_ACTOR_RANK':24,
             'AR027J_RANK_COMPLETE':1},"stage census")
    seal=lines[0]
    require(seal['original_checkpoint_sha256']==MODEL and
            seal['original_tokenizer_sha256']==TOKEN and
            seal['cross_plane_variant']==topology,"frozen checkpoint and topology")
    require(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5],"split")
    end=lines[-1]
    require(end['topology']==topology and end['frozen_original_checkpoint_unchanged'] and
            end['source_labels_only_posthoc_grading'] and end['no_model_promotion'] and
            end['S21_TEST_unopened'],"frozen complete seal")
    cases=[x for x in lines if x['stage']=='AR027J_FROZEN_ACTOR_RANK']
    require(len({(x['article'],x['reverse'],x['swap'],x['side']) for x in cases})==24,"24 configurations")
    runs=[]
    original_ranks=[]
    for c in cases:
        require(c['source_addresses_posthoc_grading_only'] and c['native_model_forward_unchanged'],"source only graded")
        require(c['target_source_step']==c['actor_source_steps'][c['side']],"intended actor source")
        rank=c['actor_source_raw_rank']
        require(len(rank)==2 and all(1<=r<=c['visible_count'] for r in rank),"raw physical ranks")
        original=c['physical_all_visible_scores']
        require(len(original)==c['visible_count'],"full native score row count")
        require(len({x['absolute_index'] for x in original})==len(original),"unique physical indices")
        require(all(x['writer_step']==x['value_step']-1 for x in original),"all original physically lagged writers")
        sorted_original=sorted(original,key=lambda x:(-x['score'],x['absolute_index']))
        recomputed_rank=[next(i+1 for i,x in enumerate(sorted_original) if x['value_step']==step)
                         for step in c['actor_source_steps']]
        require(recomputed_rank==rank,"independent full visible-score actor rank")
        original_ranks.extend(rank)
        require(len(c['score_variants'])==3,"freeze {0,1,2}")
        for shift,v in enumerate(c['score_variants']):
            require(v['shift']==shift,"shift order")
            top=v['top8_writer_steps']
            replay_top,replay_support=recompute_variant(original,shift)
            require(top==replay_top,"full visible native top8 selection and weights independently reproduced")
            require(v['positive_support']==replay_support,"integer original sparsemax support independently reproduced")
            require(len(top)==8 and v['positive_support']>=1 and
                    v['positive_support']<=8,"top8 and native support")
            require(all(top[i]['scaled_score']>=top[i+1]['scaled_score'] for i in range(7)),"native top8 descending")
            require(all(top[i]['weight_q15']>0 for i in range(v['positive_support'])) and
                    all(top[i]['weight_q15']==0 for i in range(v['positive_support'],8)),"positive support exactly native")
            require(v['winner_writer_step']==top[0]['writer_step']==c['native_original_top_writer_step'],"winner invariant")
            require(all(e['writer_step']==e['value_step']-1 for e in top),"one-step lag")
            require(v['original_scale_source_ranks']==rank,"ranking seal")
            for side in (0,1):
                pos=v['actor_source_top8_zero_based'][side]
                # Rank among visible unscaled scores can't be changed by monotone
                # arithmetic shift except tie behavior; rely on actual top8 cache.
                if pos is None:
                    require(not v['actor_source_positive_support'][side],"absent source cannot be positive")
                else:
                    require(0<=pos<8 and top[pos]['value_step']==c['actor_source_steps'][side],"actor membership physical value step")
                    require(v['actor_source_positive_support'][side]==(top[pos]['weight_q15']>0),"actual support membership")
            require(v['target_source_in_positive_support']==v['actor_source_positive_support'][c['side']],"target support")
            require(v['non_target_source_in_positive_support']==v['actor_source_positive_support'][1-c['side']],"wrong source support")
            runs.append({'shift':shift,'positive_support':v['positive_support'],
                         'target_in_support':v['target_source_in_positive_support'],
                         'other_in_support':v['non_target_source_in_positive_support'],
                         'target_top8':v['actor_source_top8_zero_based'][c['side']] is not None,
                         'other_top8':v['actor_source_top8_zero_based'][1-c['side']] is not None})
    summaries=[]
    for shift in (0,1,2):
        items=[r for r in runs if r['shift']==shift]
        summaries.append({'shift':shift,'mean_positive_support':statistics.mean(r['positive_support'] for r in items),
          'target_in_positive_support':sum(r['target_in_support'] for r in items),
          'other_in_positive_support':sum(r['other_in_support'] for r in items),
          'target_in_top8':sum(r['target_top8'] for r in items),
          'other_in_top8':sum(r['other_top8'] for r in items)})
    return {'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),'record_count':len(lines),
      'cases':len(cases),'winner_writer_steps':dict(collections.Counter(c['native_original_top_writer_step'] for c in cases)),
      'actor_source_rank_median':statistics.median(original_ranks),
      'actor_source_rank_max':max(original_ranks),'variants':summaries}
if __name__=='__main__':
    require(len(sys.argv)==3,"usage audit.py ring1.jsonl ring7.jsonl")
    runs=[audit(sys.argv[1],'ring1'),audit(sys.argv[2],'ring7')]
    require(all(r['winner_writer_steps']=={3:24} for r in runs),"protocol prefix winner")
    require(runs[0]['variants'][0]['target_in_positive_support']==2,"ring1 baseline grading")
    require(runs[1]['variants'][0]['target_in_positive_support']==0,"ring7 baseline grading")
    print(json.dumps({'schema':'ar027j/native-physical-source-rank-counterfactual/1','status':'PASS',
                      'audit_scope':'saved-only native full source rankings and exact selected positive weights; not original forward replay',
                      'runs':runs},sort_keys=True,indent=2))
