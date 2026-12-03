#!/usr/bin/env python3
"""Independent original-native S35/35D/35E receipt, loss-mask and source-rank audit.

Does NOT execute native model, train, or independently differentiate.
Validates causal pinning, exact frozen source labels and masks, oracle separation,
full original KV score statistics, original native model and optimizer hashes.
"""
from pathlib import Path
from collections import Counter,defaultdict
import json,hashlib,sys
ROOT=Path(__file__).resolve().parent
ORIGINAL_MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKENIZER='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
A_SHA='bdb403a0bae97d1536fc4ecb14532d6389bce57099a8edf008e57474ff1621b5'
D_SHA='f4da4c6841f11c4354ba028823d48a4ce80829e1d3b6dcdcc220a6c4d3eba77e'
E_SHA='35d5fa68bcd154915a82436298471d6632ffe272df40d3a5469498c60a69bc5e'
ACTORS=(('Adela','Annika'),('Aurelia','Cordelia'))
VALUES=(('arrow','balloon'),('barrel','baseball'))
def sha(x):return hashlib.sha256(x).hexdigest()
def read(name):return (ROOT/'evidence'/name).read_bytes()
def row_key(x):
    return tuple(x[k] for k in ('article','reverse','swap','side'))
def inspect():
    original=read('native-once.jsonl')
    dbytes=read('zero-gradient-native-once.jsonl')
    ebytes=read('dense-full-token-native-once.jsonl')
    assert sha(original)==A_SHA and sha(dbytes)==D_SHA and sha(ebytes)==E_SHA
    rows=[json.loads(s) for s in original.splitlines() if s]
    z=json.loads(dbytes)
    e=json.loads(ebytes)
    assert len(rows)==71
    assert Counter(r['stage'] for r in rows)=={
      'baseline':16,'source_hinge_oracle_comparison':1,'real_native_ntp_gradient':3,
      'one_native_full_adamw_step':3,'after_native_step':48}
    all_expected={(i,o,s,k) for i in range(2) for o in (False,True) for s in (False,True) for k in (0,1)}
    baselines=[r for r in rows if r['stage']=='baseline']
    assert {row_key(r['row']) for r in baselines}==all_expected
    prefix={row_key(r['row']):r['row'] for r in baselines}
    by_gold={}
    for i in range(2):
        a=next(r for r in baselines if row_key(r['row'])==(i,False,False,0))
        b=next(r for r in baselines if row_key(r['row'])==(i,False,False,1))
        assert a['row']['gold_id']!=b['row']['gold_id']
        by_gold[i]=(a['row']['gold_id'],b['row']['gold_id'])
    assert len(set(sum((list(x) for x in by_gold.values()),[])))==4
    for r in rows:
        if r['stage'] not in ('baseline','after_native_step'):continue
        row=r['row'];k=row_key(row)
        assert row==prefix[k],f'causal input changed across arms: {k}'
        assert row['gold_id']==by_gold[k[0]][k[3]^int(k[2])]
        assert row['exchanged_id']==by_gold[k[0]][1-k[3]^int(k[2])]
        assert row['gold_id']!=row['exchanged_id']
        assert row['gold_source_step']!=row['rival_source_step']
        assert row['gold_source_step']<row['source_end'] and row['rival_source_step']<row['source_end']
        assert row['source_end']<row['prefix_len']
        assert r['source_key_lag']
        assert r['gold_minus_rival']==r['gold_source_score']-r['other_source_score']
        assert r['full_first_head_gold_rank']>=1
        assert r['next_token_correct']==(r['predicted_next_token']==row['gold_id'])
        if r['gold_positive_head0_sparsemax']:
            assert r['gold_in_head0_top8']
    masks=[r for r in rows if r['stage']=='real_native_ntp_gradient']
    assert {r['arm'] for r in masks}=={'correct','exchanged','disabled'}
    def must_zero(x):
        assert x['nonzero']==0 and int(x['l2_sq'])==0
    for m in masks:
        arm=m['arm'];active=arm!='disabled'
        assert m['supervised_tokens']==(2 if active else 0)
        assert len(m['training_examples'])==2
        assert {row_key(x['row']) for x in m['training_examples']}=={(0,False,False,0),(0,False,False,1)}
        assert m['native_kv']['trunk_enabled']
        for zrow in m['training_examples']:
            assert zrow['mask_supervised_last_only']==active
            assert zrow['native_supervised_tokens']==int(active)
            assert zrow['target_token']==(zrow['row']['gold_id'] if arm!='exchanged' else zrow['row']['exchanged_id'])
            assert zrow['is_original_correct_answer']==(arm!='exchanged')
        assert m['loss_sum']==sum(x['native_ntp_loss'] for x in m['training_examples'])
        must_zero(m['native_kv']['wq']);must_zero(m['native_kv']['wk'])
        if active:
            assert m['loss_sum']>0
            for name in ('wv','copy'):assert m['native_kv'][name]['nonzero']>0
            assert m['head_coarse']['nonzero']>0 and m['head_fine']['nonzero']>0
            assert m['input_embeddings']['nonzero']>0
            assert not m['native_ntp_vs_correct_source_oracle']['cosine_defined']
            assert not m['native_ntp_vs_exchanged_source_oracle']['cosine_defined']
        else:
            assert m['loss_sum']==0
            for name in ('wv','copy','norm'):must_zero(m['native_kv'][name])
            must_zero(m['head_coarse']);must_zero(m['head_fine']);must_zero(m['input_embeddings'])
    oracle=next(r for r in rows if r['stage']=='source_hinge_oracle_comparison')
    assert oracle['correct']['source_oracle_only'] and oracle['exchanged']['source_oracle_only']
    assert oracle['correct']['hinge_loss']==0
    assert oracle['exchanged']['hinge_loss']>0
    assert oracle['exchanged']['geometric_grad']['wq']['nonzero']>0
    assert oracle['exchanged']['geometric_grad']['wk']['nonzero']>0
    native_steps=[r for r in rows if r['stage']=='one_native_full_adamw_step']
    assert {r['arm'] for r in native_steps}=={'correct','exchanged','disabled'}
    step={r['arm']:r for r in native_steps}
    frozen_geom=step['disabled']['after_wq_wk_sha256']
    assert all(s['initial_model_sha256']==ORIGINAL_MODEL for s in native_steps)
    assert all(s['initial_wq_wk_sha256']==frozen_geom for s in native_steps)
    for active in ('correct','exchanged'):
        s=step[active]
        assert s['exact_native_full_optimizer_applied'] and s['model_changed'] and s['geometric_wq_wk_changed']
        assert s['fixed_lr_q8']==512 and s['fixed_wd_shift']==20 and s['fixed_eps']==16 and s['fixed_seed']==35
    assert not step['disabled']['exact_native_full_optimizer_applied']
    assert not step['disabled']['model_changed']
    assert not step['disabled']['geometric_wq_wk_changed']
    assert step['correct']['after_wq_wk_sha256']==step['exchanged']['after_wq_wk_sha256']
    assert step['correct']['after_model_sha256']!=step['exchanged']['after_model_sha256']
    assert z['all_parameter_gradients_zero'] and z['optimizer_effects_equal_both_ntp_arm_geometries']
    assert z['original_checkpoint_sha256']==ORIGINAL_MODEL
    assert z['original_s35_evidence_sha256']==A_SHA
    assert z['geometry_before_sha256']==frozen_geom
    assert z['geometry_after_zero_gradient_sha256']==step['correct']['after_wq_wk_sha256']
    assert z['geometry_after_zero_gradient_sha256']==z['geometry_after_exchanged_ntp_sha256']
    assert z['geometry_after_zero_gradient_sha256']!=frozen_geom
    assert z['fixed_lr_q8']==512 and z['fixed_seed']==35
    assert e['schema']=='ncq001s35e/dense-next-token-native-gradient/1'
    assert e['original_model_sha256']==ORIGINAL_MODEL
    assert e['original_tokenizer_sha256']==TOKENIZER
    assert e['original_S21_TEST_opened']==False
    assert not e['native_model_updated'] and not e['source_oracle_credit_used']
    assert e['correct_exchanged_wq_wk_difference_coordinates']==0
    assert e['correct']['wq_wk_gradient_sha256']==e['exchanged']['wq_wk_gradient_sha256']
    for arm in ('correct','exchanged'):
        x=e[arm]
        assert x['trunk_gradient_enabled']
        assert len(x['details'])==2
        assert x['native_full_teacher_forced_supervised_tokens']==sum(t['supervised_tokens'] for t in x['details'])
        assert all(t['sequence_len']-1==t['supervised_tokens'] for t in x['details'])
        assert x['native_kv_wq']['nonzero']>0 and x['native_kv_wk']['nonzero']>0
        assert x['native_kv_wv']['nonzero']>0 and x['native_kv_copy']['nonzero']>0
        assert x['head_coarse']['nonzero']>0 and x['head_fine']['nonzero']>0
    assert e['cosine_defined'] and e['correct_geometry_l2_sq']==e['exchanged_geometry_l2_sq']
    assert e['joint_wq_wk_gradient_dot']==e['correct_geometry_l2_sq']
    final={}
    for arm in ('frozen','correct','exchanged','disabled'):
        samples=[r for r in rows if r['stage']==('baseline' if arm=='frozen' else 'after_native_step')
                 and r['arm']==arm]
        assert len(samples)==16 and {row_key(r['row']) for r in samples}==all_expected
        score={}
        for label,select in (
            ('train',lambda q:q['row']['article']==0 and not q['row']['reverse'] and not q['row']['swap']),
            ('same_actor_counterfactual',lambda q:q['row']['article']==0 and (q['row']['reverse'] or q['row']['swap'])),
            ('other_actor_article',lambda q:q['row']['article']==1),
            ('all',lambda q:True)):
            group=[q for q in samples if select(q)]
            conditions=defaultdict(list)
            for q in group:
                r=q['row'];conditions[(r['article'],r['reverse'],r['swap'])].append(q)
            assert all(len(p)==2 and {x['row']['side'] for x in p}=={0,1} for p in conditions.values())
            score[label]={'questions':len(group),'conditions':len(conditions),
                'gold_rank1':sum(q['full_first_head_gold_rank']==1 for q in group),
                'gold_top8':sum(q['gold_in_head0_top8'] for q in group),
                'gold_positive_sparse':sum(q['gold_positive_head0_sparsemax'] for q in group),
                'correct_first_predicted_token':sum(q['next_token_correct'] for q in group),
                'correct_source_pairwise':sum(q['gold_minus_rival']>0 for q in group),
                'reciprocal_full_rank1':sum(all(q['full_first_head_gold_rank']==1 for q in p) for p in conditions.values()),
                'reciprocal_pairwise':sum(all(q['gold_minus_rival']>0 for q in p) for p in conditions.values())}
        final[arm]=score
    assert final['frozen']==final['disabled'],"negative no-update source behavior drift"
    report={
      'schema':'ncq001s35-independent-archived-native-audit/1',
      'scientific_scope':'2 historically exposed original S25 actor pairs, 1 native AdamW update, no prospective TEST',
      'original_model_sha256':ORIGINAL_MODEL,'original_tokenizer_sha256':TOKENIZER,
      'source_only_2_token_ntp_nonzero_WQ_WK':False,
      'dense_all_token_ntp_nonzero_WQ_WK':True,
      'dense_WQ_WK_gradient_identical_under_correct_vs_exchanged_answer':True,
      'zero_gradient_native_optimizer_exactly_matches_supervised_WQ_WK_changes':True,
      'oracle_source_credit_separate_from_NTP':True,
      'answer_only_loss_sum':{m['arm']:m['loss_sum'] for m in masks},
      'dense_all_token_loss_sum':{arm:e[arm]['native_full_teacher_forced_loss_sum'] for arm in ('correct','exchanged')},
      'answer_only_wv_nonzero_coordinates':{m['arm']:m['native_kv']['wv']['nonzero'] for m in masks},
      'dense_WQ_nonzero_coordinates':e['correct']['native_kv_wq']['nonzero'],
      'dense_WK_nonzero_coordinates':e['correct']['native_kv_wk']['nonzero'],
      'oracle_exchanged_source_loss':oracle['exchanged']['hinge_loss'],
      'oracle_exchanged_WQ_nonzero':oracle['exchanged']['geometric_grad']['wq']['nonzero'],
      'oracle_exchanged_WK_nonzero':oracle['exchanged']['geometric_grad']['wk']['nonzero'],
      'model_after_correct_sha256':step['correct']['after_model_sha256'],
      'model_after_exchanged_sha256':step['exchanged']['after_model_sha256'],
      'model_after_disabled_sha256':step['disabled']['after_model_sha256'],
      'geometry_after_correct_and_exchanged_and_zero_optimizer_sha256':z['geometry_after_zero_gradient_sha256'],
      'raw_sha256':{'answer_only_ntp':A_SHA,'zero_gradient_adam':D_SHA,'dense_next_token':E_SHA},
      'per_arm':final,'original_S21_TEST_opened':False}
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=='__main__':
    inspect()
