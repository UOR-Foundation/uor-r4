#!/usr/bin/env python3
"""Saved-only AR027k paired native Q/K source-score audit.

Exact UORBFY04 physical scores were produced by the original native model in
AR027j. This independently computes query-specific margins, common/differential
decomposition, and changes on shared native key-writer positions. No model forward
replay; no actor source-address training or oracle.
"""
import collections, hashlib, json, statistics, sys
from pathlib import Path
SOURCE='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def require(ok,msg):
    if not ok:raise AssertionError(msg)
def read(path,topology):
    raw=Path(path).read_bytes()
    rows=[json.loads(s) for s in raw.splitlines()]
    stages=collections.Counter(x['stage'] for x in rows)
    require(dict(stages)=={'seal':1,'identity_parity':1,'AR027J_FROZEN_ACTOR_RANK':24,
                           'AR027J_RANK_COMPLETE':1},'source stage census')
    seal=rows[0]
    require(seal['cross_plane_variant']==topology and seal['original_checkpoint_sha256']==SOURCE
            and seal['original_tokenizer_sha256']==TOKEN,'original pinned input')
    require(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5],
            'original split')
    require(rows[-1]['frozen_original_checkpoint_unchanged'] and
            rows[-1]['source_labels_only_posthoc_grading'] and rows[-1]['no_model_promotion'],
            'frozen model complete')
    cases=[r for r in rows if r['stage']=='AR027J_FROZEN_ACTOR_RANK']
    grouped=collections.defaultdict(dict)
    for x in cases:
        require(x['source_addresses_posthoc_grading_only'] and
                x['native_model_forward_unchanged'],'source oracle veto')
        key=(x['article'],x['reverse'],x['swap'])
        require(x['side'] not in grouped[key],'unique side')
        grouped[key][x['side']]=x
    require(len(grouped)==12 and all(set(v)=={0,1} for v in grouped.values()),'12 complete paired actor questions')
    result=[]
    for key,group in sorted(grouped.items()):
        a,b=group[0],group[1]
        require(a['actor_source_steps']==b['actor_source_steps'],'same frozen two actor values')
        s0,s1=a['actor_source_steps']
        scores=[]
        for x in (a,b):
            mapping={e['value_step']:e['score'] for e in x['physical_all_visible_scores']}
            require(len(mapping)==x['visible_count'],'original visible score identities')
            require(s0 in mapping and s1 in mapping,'both original actor key scores present')
            require(x['native_original_top_writer_step']==3,'observed protocol winner')
            for step in (s0,s1):
                require(x['actor_source_raw_rank'][int(step==s1)]==
                        1+sum((e['score']>mapping[step]) or
                              (e['score']==mapping[step] and e['absolute_index']<
                                next(z['absolute_index'] for z in x['physical_all_visible_scores'] if z['value_step']==step))
                              for e in x['physical_all_visible_scores']),
                        'saved all-source raw rank verification')
            scores.append(mapping)
        m0=scores[0][s0]-scores[0][s1]
        m1=scores[1][s0]-scores[1][s1]
        # Multiply by 2 to preserve all integer half-score components exactly.
        common2=m0+m1
        diff2=m0-m1
        shared=scores[0].keys() & scores[1].keys()
        changes=[scores[1][step]-scores[0][step] for step in shared]
        r={'article':key[0],'reverse':key[1],'swap':key[2],
           'actor_source_value_steps':[s0,s1],
           'side0_visible_count':len(scores[0]),'side1_visible_count':len(scores[1]),
           'shared_native_physical_value_steps':len(shared),
           'shared_scores_changed':sum(delta!=0 for delta in changes),
           'actor0_source_margin_question0':m0,'actor0_source_margin_question1':m1,
           'actor0_source_margin_common_x2':common2,'actor_discrimination_x2':diff2,
           'desired_reciprocal':m0>0 and m1<0,
           'correct_relative_actor_difference':diff2>0,
           'same_source_preference_both_questions':(m0>0 and m1>0) or (m0<0 and m1<0),
           'actor0_source_score_change':scores[1][s0]-scores[0][s0],
           'actor1_source_score_change':scores[1][s1]-scores[0][s1],
           'protocol_value_step4_score_change':scores[1][4]-scores[0][4],
           'source0_ranks_across_questions':[a['actor_source_raw_rank'][0],b['actor_source_raw_rank'][0]],
           'source1_ranks_across_questions':[a['actor_source_raw_rank'][1],b['actor_source_raw_rank'][1]],
           'protocol_key_writer_step0':a['native_original_top_writer_step'],
           'protocol_key_writer_step1':b['native_original_top_writer_step']}
        # Invariants: criterion and raw margins preserve exact independent integer scores.
        require((m0>0 and m1<0)==(diff2>abs(common2) and diff2>0),'reciprocal decomposition')
        result.append(r)
    summary={'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),
      'source_records':len(rows),'pairs':len(result),
      'shared_source_preference':sum(r['same_source_preference_both_questions'] for r in result),
      'reciprocal_source_pairs':sum(r['desired_reciprocal'] for r in result),
      'correct_relative_discrimination':sum(r['correct_relative_actor_difference'] for r in result),
      'every_common_key_score_changes':all(r['shared_scores_changed']==r['shared_native_physical_value_steps'] for r in result),
      'median_abs_common_margin':statistics.median(abs(r['actor0_source_margin_common_x2'])/2 for r in result),
      'median_abs_discrimination':statistics.median(abs(r['actor_discrimination_x2'])/2 for r in result),
      'mean_abs_actor0_source_score_change':statistics.mean(abs(r['actor0_source_score_change']) for r in result),
      'mean_abs_actor1_source_score_change':statistics.mean(abs(r['actor1_source_score_change']) for r in result),
      'pairs_detail':result}
    return summary
if __name__=='__main__':
    require(len(sys.argv)==3,'usage: audit.py original_ring1.jsonl original_ring7.jsonl')
    runs=[read(sys.argv[1],'ring1'),read(sys.argv[2],'ring7')]
    require(all(r['pairs']==12 and r['reciprocal_source_pairs']==0 for r in runs),'original negative semantic binding')
    print(json.dumps({'schema':'ar027k/native-physical-actor-query-margins/1','status':'PASS',
        'scope':'independent paired Q/K score decomposition from native saved input; Q-vector angle/norm not reconstructed',
        'runs':runs},indent=2,sort_keys=True))
