#!/usr/bin/env python3
"""Independent AR027t saved-only 1024D original native TRAIN lexical credit audit.

No inference or BPTT replay, source-oracle loss, model changes or sealed TEST.
Recomputes actual native 1024D readout dot products, exact signed Q15 shifts,
physical 64D native score geometry and full cross-factorial invariants.
"""
from collections import Counter,defaultdict
from pathlib import Path
from itertools import product
from statistics import mean,median
import hashlib,json,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ROSTER='c9e1909b1865877c0c3c535334fefa2e6f0343861e8ef5d71247fb77725155cc'
DIMS=('actor_pair_article','value_pair_article','actor_flip','value_flip','reverse','swap','side','wrong_target')
def need(ok,msg):
    if not ok: raise AssertionError(msg)
def dot(a,b):return sum(int(x)*int(y) for x,y in zip(a,b))
def roundshift(x,k):return (x+(1<<(k-1)))>>k
def score(q,k):
    return max(-(1<<31),min((1<<31)-1,roundshift(dot(q,k),18)))
def validate(path,topology):
    raw=Path(path).read_bytes()
    rows=[json.loads(b) for b in raw.splitlines()]
    counts=Counter(row['stage'] for row in rows)
    need(counts=={'seal':1,'identity_parity':1,
         'AR027T_FULL_NATIVE_BPE_CREDIT':576,'AR027T_FULL_COMPLETE':1},
         'original native complete 579 stage census')
    seal=rows[0];exitseal=rows[-1]
    need(seal['original_checkpoint_sha256']==MODEL and
         seal['original_tokenizer_sha256']==TOK and
         seal['cross_plane_variant']==topology and
         seal['train_articles']==[0,2,3] and
         seal['strict_articles']==[1,4,5] and seal['no_S21_TEST_access']
         and seal['no_artifact_promotion'], 'original frozen inputs and partitions')
    need(exitseal['inputs']==288 and exitseal['original_native_BPE_gradients']==576
         and exitseal['roster_sha256']==ROSTER and
         exitseal['checkpoint_frozen_sha256']==MODEL and
         exitseal['original_model_unchanged'] and
         exitseal['no_source_address_gradient'] and
         exitseal['S21_TEST_unopened'] and exitseal['no_model_promotion'],
         'frozen final roster and model seal')
    cells={}
    for r in rows:
        if r['stage']!='AR027T_FULL_NATIVE_BPE_CREDIT':continue
        key=tuple(r[d] for d in DIMS)
        need(key not in cells,'unique full 576 factorial cell')
        need(r['topology']==topology and
           r['actor_pair_article'] in (0,2,3) and
           r['value_pair_article'] in (0,2,3) and
           r['posthoc_source_address_grade_only'] and
           r['no_native_forward_or_BPTT_changes'], 'original TRAIN-only native observer')
        need(r['true_target_BPE']!=r['wrong_actor_BPE'] and
           r['actual_target_BPE']==(r['wrong_actor_BPE'] if r['wrong_target']
             else r['true_target_BPE']), 'real correct versus wrong original BPE')
        need(r['source_writer_steps']==[v-1 for v in r['source_value_steps']]
           and r['source_value_steps'][0]!=r['source_value_steps'][1]
           and all(v>=4 and v<r['original_prefix_token_count']
             for v in r['source_value_steps']) and
           all(v<r['original_supervised_step']
             for v in r['source_value_steps']), 'physical source writer causal positions')
        need(32<=r['original_prefix_token_count']<=35
           and len(r['prompt_sha256'])==len(r['prefix_sha256'])==64,
           'canonical original TRAIN lexical prompt lengths and seals')
        q=r['original_query64']
        k0,k1=r['original_actor0_key64'],r['original_actor1_key64']
        u0,u1=r['original_physical_actor0_value'],r['original_physical_actor1_value']
        dr=r['original_dr1024']
        need(len(q)==len(k0)==len(k1)==64 and
           len(dr)==len(u0)==len(u1)==1024,'original 64D QK and distinct 1024D value spaces')
        scored=[score(q,k) for k in (k0,k1)]
        need(scored==r['original_actor_QK_scores'],'native exact 64D QK dot and Q18 shift')
        rawdot=[dot(dr,u) for u in (u0,u1)]
        need(rawdot==r['original_readout_dot_raw'] and
            [roundshift(v,15) for v in rawdot]==r['original_readout_dot_rounded'],
            'native full 1024D raw dr-U dot and exact original Q15 shift')
        need(all(-(1<<63)<=v<1<<63 for v in rawdot),'native i64 accumulator')
        writers=r['native_selected_writer_steps'];weights=r['native_selected_weights_q15']
        support=r['native_positive_support']
        need(1<=support<=len(writers)<=8 and len(writers)==len(weights)
            and all(v<r['original_supervised_step'] for v in writers)
            and all(v>0 for v in weights[:support])
            and all(v==0 for v in weights[support:]),
            'original physically causal selected source and positive support')
        need(r['native_nonzero_centered_dz']==0 if support==1 else True,
            'singleton centered score gradient must be zero')
        sign=1 if r['side']==0 else -1
        margin=(r['original_readout_dot_rounded'][0]-
                r['original_readout_dot_rounded'][1])*sign
        score_margin=(scored[0]-scored[1])*sign
        obs={
           'actor_pair_article':r['actor_pair_article'],
           'value_pair_article':r['value_pair_article'],
           'actor_flip':r['actor_flip'],'value_flip':r['value_flip'],
           'reverse':r['reverse'],'swap':r['swap'],'side':r['side'],
           'wrong_target':r['wrong_target'],
           'prefix_sha256':r['prefix_sha256'],
           'prefix_tokens':r['original_prefix_token_count'],
           'true_BPE':r['true_target_BPE'],'wrong_BPE':r['wrong_actor_BPE'],
           'readout_actor_margin':margin,
           'raw_actor_margin':(rawdot[0]-rawdot[1])*sign,
           'original_actor_QK_margin':score_margin,
           'actor_readout_aligned':int(margin>0),
           'actor_readout_opposed':int(margin<0),
           'actor_QK_aligned':int(score_margin>0),
           'original_next_BPE_loss':r['original_native_masked_BPE_loss'],
           'support':support,'nonzero_dz':r['native_nonzero_centered_dz'],
           'queried_actor_positive_support':int(r['source_writer_steps'][r['side']]
                  in writers[:support]),
           'other_actor_positive_support':int(r['source_writer_steps'][1-r['side']]
                  in writers[:support]),
           'protocol_prefix_positive':int(3 in writers[:support]),
           'source_writer_steps':r['source_writer_steps'],
           'selected_writer_steps':writers,
           'selected_weights_q15':weights,
        }
        cells[key]=(r,obs)
    expected={(a,v,af,vf,reverse,sw,side,wrong)
       for a,v in product((0,2,3),repeat=2)
       for af,vf,reverse,sw,side,wrong in product((False,True),repeat=6)}
    need(set(cells)==expected,'complete 3x3x2x2x2x2x2x2 source supervision factorial')
    for a,v,af,vf,rev,sw,side in product((0,2,3),(0,2,3),
       (False,True),(False,True),(False,True),(False,True),(0,1)):
        c,co=cells[(a,v,af,vf,rev,sw,side,False)]
        w,wo=cells[(a,v,af,vf,rev,sw,side,True)]
        for key in ('prefix_sha256','original_query64','original_actor0_key64',
          'original_actor1_key64','original_physical_actor0_value',
          'original_physical_actor1_value','native_selected_writer_steps',
          'native_selected_weights_q15','native_positive_support','source_value_steps'):
            need(c[key]==w[key],f'no target-dependent native forward model geometry: {key}')
    for a,v,af,vf,rev,sw,wrong in product((0,2,3),(0,2,3),
       (False,True),(False,True),(False,True),(False,True),(False,True)):
        c,_=cells[(a,v,af,vf,rev,sw,0,wrong)]
        w,_=cells[(a,v,af,vf,rev,sw,1,wrong)]
        for key in ('original_actor0_key64','original_actor1_key64',
           'original_physical_actor0_value','original_physical_actor1_value',
           'source_value_steps'):
            need(c[key]==w[key],f'immutable same passage physical source across actor queries {key}')
    def summarize(items):
        need(items,'nonempty balanced group')
        return {
         'n':len(items),
         'positive_original_loss_derivative_actor_minus_other':sum(
             x['actor_readout_aligned'] for x in items),
         'negative_original_loss_derivative_actor_minus_other':sum(
             x['actor_readout_opposed'] for x in items),
         'counterfactual_downhill_relative_actor_weight_direction':sum(
             x['readout_actor_margin']<0 for x in items),
         'counterfactual_downhill_relative_other_weight_direction':sum(
             x['readout_actor_margin']>0 for x in items),
         'correct_actor_readout_direction':sum(x['actor_readout_aligned'] for x in items),
         'opposite_actor_readout_direction':sum(x['actor_readout_opposed'] for x in items),
         'readout_margin_mean':mean(x['readout_actor_margin'] for x in items),
         'readout_margin_median':median(x['readout_actor_margin'] for x in items),
         'forward_QK_correct_actor_direction':sum(x['actor_QK_aligned'] for x in items),
         'source_positive_support':sum(x['queried_actor_positive_support'] for x in items),
         'protocol_prefix_positive':sum(x['protocol_prefix_positive'] for x in items),
         'singleton_support':sum(x['support']==1 for x in items),
         'nonzero_dz_cases':sum(x['nonzero_dz']>0 for x in items),
         'masked_next_BPE_loss':sum(x['original_next_BPE_loss'] for x in items)
        }
    # Exact physical U1024 identity controls: for a fixed original value pair,
    # value identity flip and actor assignment swap, different actor names and
    # fact orders must not silently change the original physical value tensor.
    # K64 may be context-dependent and is recorded independently.
    value_group=defaultdict(lambda:{'u0':set(),'u1':set(),'k0':set(),'k1':set(),'count':0})
    for key,(r,o) in cells.items():
        if key[-1]:continue
        group=(r['value_pair_article'],r['value_flip'],r['swap'])
        entry=value_group[group]
        for j in (0,1):
            value=r[f'original_physical_actor{j}_value']
            key64=r[f'original_actor{j}_key64']
            uv_hash=hashlib.sha256(json.dumps(value,separators=(',',':')).encode()).hexdigest()
            key_hash=hashlib.sha256(json.dumps(key64,separators=(',',':')).encode()).hexdigest()
            entry[f'u{j}'].add(uv_hash)
            entry[f'k{j}'].add(key_hash)
        entry['count']+=1
    value_identity={}
    for (vp,vf,sw),entry in sorted(value_group.items()):
        need(entry['count']==24,'fixed lexical value pair must appear in 24 true-target queries')
        need(len(entry['u0'])==len(entry['u1'])==1,
           'native original physical U value embedding changed with actor name/question/fact order')
        value_identity[f'vp{vp}_flip{int(vf)}_swap{int(sw)}']={
            'observations':entry['count'],'actor0_U1024_distinct':len(entry['u0']),
            'actor1_U1024_distinct':len(entry['u1']),
            'actor0_K64_distinct':len(entry['k0']),
            'actor1_K64_distinct':len(entry['k1'])
        }
    by_article={}
    by_pair={}
    for a,v in product((0,2,3),repeat=2):
       sub=[o for k,(r,o) in cells.items()
            if k[0]==a and k[1]==v and not k[-1]]
       by_pair[f'{a}-{v}']=summarize(sub)
    for a in (0,2,3):
       by_article[str(a)]=summarize([o for k,(r,o) in cells.items()
          if k[0]==a and not k[-1]])
    factor_stats={}
    for factor in ('actor_flip','value_flip','reverse','swap','side','wrong_target'):
       for level in (False,True):
         factor_stats[f'{factor}={int(level)}']=summarize([
            o for r,o in cells.values() if bool(o[factor])==level])
    flips={'target':0,'actor_name':0,'value_name':0,'passage_order':0,'value_assignment':0}
    sampled=[]
    for a,v,af,vf,rev,sw,side in product((0,2,3),(0,2,3),
       (False,True),(False,True),(False,True),(False,True),(0,1)):
        o=cells[(a,v,af,vf,rev,sw,side,False)][1]
        w=cells[(a,v,af,vf,rev,sw,side,True)][1]
        flips['target']+=int(o['readout_actor_margin']*w['readout_actor_margin']<0)
        flips['actor_name']+=int(o['readout_actor_margin']*
            cells[(a,v,not af,vf,rev,sw,side,False)][1]['readout_actor_margin']<0)
        flips['value_name']+=int(o['readout_actor_margin']*
            cells[(a,v,af,not vf,rev,sw,side,False)][1]['readout_actor_margin']<0)
        flips['passage_order']+=int(o['readout_actor_margin']*
            cells[(a,v,af,vf,not rev,sw,side,False)][1]['readout_actor_margin']<0)
        flips['value_assignment']+=int(o['readout_actor_margin']*
            cells[(a,v,af,vf,rev,not sw,side,False)][1]['readout_actor_margin']<0)
    paired_reciprocal=0
    paired_reciprocal_downhill=0
    for a,v,af,vf,rev,sw in product((0,2,3),(0,2,3),
         (False,True),(False,True),(False,True),(False,True)):
         x=cells[(a,v,af,vf,rev,sw,0,False)][1]
         y=cells[(a,v,af,vf,rev,sw,1,False)][1]
         paired_reciprocal+=int(x['readout_actor_margin']>0
           and y['readout_actor_margin']>0)
         paired_reciprocal_downhill+=int(x['readout_actor_margin']<0
           and y['readout_actor_margin']<0)
    return {
      'topology':topology,
      'raw_sha256':hashlib.sha256(raw).hexdigest(),
      'records':len(rows),'factorial_input_prompts':288,
      'original_native_correct_wrong_gradients':576,
      'roster_sha256':ROSTER,
      'correct_target':summarize([o for k,(r,o) in cells.items() if not k[-1]]),
      'wrong_target':summarize([o for k,(r,o) in cells.items() if k[-1]]),
      'source_readout_reciprocal_pairs':paired_reciprocal,
      'counterfactual_downhill_source_readout_reciprocal_pairs':paired_reciprocal_downhill,
      'factor_level_statistics':factor_stats,'actor_value_lexical_grid':by_pair,
      'by_actor_pair_article':by_article,
      'source_value_embedding_identity_controls':value_identity,
      'stable_value_U1024_independent_actor_names_fact_order':True,
      'sign_flip_counts':flips,
      'sign_flip_comparison_population':288,
      'train_only_factorial_cells':sorted([o for r,o in cells.values()],
         key=lambda x:(x['actor_pair_article'],x['value_pair_article'],
           x['actor_flip'],x['value_flip'],x['reverse'],x['swap'],
           x['side'],x['wrong_target'])),
      'no_model_promotion':True,
    }
def verify_original_full_roster(canonical_path,ring1,ring7):
    raw=Path(canonical_path).read_bytes()
    rows=[json.loads(x) for x in raw.splitlines()]
    need(Counter(row['stage'] for row in rows)=={
      'seal':1,'identity_parity':1,'AR027S_TRAIN_PERMUTATION_VALIDATE':288,
      'AR027S_VALIDATE_COMPLETE':1},
      'AR027s canonical validated original native roster 291-row census')
    need(rows[0]['original_checkpoint_sha256']==MODEL and
      rows[0]['original_tokenizer_sha256']==TOK,
      'canonical native frozen inputs')
    need(rows[-1]['roster_sha256']==ROSTER and
      rows[-1]['checkpoint_unchanged'] and
      rows[-1]['no_model_promotion'] and
      rows[-1]['S21_TEST_unopened'],'canonical roster source seal')
    keynames=('actor_pair_article','value_pair_article','actor_flip',
      'value_flip','reverse','swap','side')
    known={}
    for row in rows:
      if row['stage']!='AR027S_TRAIN_PERMUTATION_VALIDATE':continue
      key=tuple(row[d] for d in keynames)
      need(key not in known,'canonical native single prompt per factor')
      known[key]=row
    need(len(known)==288,'all original lexical roster rows')
    for run in (ring1,ring7):
      # Each prefix has two original target-control records, but match exact
      # prompt only once using original correct-target row.
      observed=[r for r in run['train_only_factorial_cells']
        if not r['wrong_target']]
      need(len(observed)==288,'288 original BPTT prefixes')
      for x in observed:
        key=tuple(x[d] for d in keynames)
        need(key in known,'same training-only lexical identity')
        o=known[key]
        need(x['prefix_sha256']==o['prefix_sha256'] and
          x['true_BPE']==o['actual_target_original_BPE'] and
          x['wrong_BPE']==o['wrong_target_original_BPE'] and
          x['prefix_tokens']==o['original_prefix_token_count'] and
          x['source_writer_steps']==o['source_writer_steps'],
          'AR027t must exactly reproduce independently frozen AR027s original native input')
        if run['topology']=='ring1':
          # The AR027s true native physical scores were recorded only for
          # ring1; these must be reproduced for the matching original prefix.
          score_delta=o['native_actor_QK_source_scores'][0]-o['native_actor_QK_source_scores'][1]
          if x['side']==1:score_delta=-score_delta
          need(x['original_actor_QK_margin']==score_delta,
            'original ring1 native Q/K source scores unchanged')
    return {'original_native_roster_sha256':hashlib.sha256(raw).hexdigest(),
      'validated_original_roster_count':288,'source_input_identical_cases_per_topology':288,
      'ring1_original_native_QK_source_margin_reproduced':True}

def main(paths):
    out={}
    for topo,path in zip(('ring1','ring7'),paths):
       out[topo]=validate(path,topo)
    original_roster=verify_original_full_roster(paths[2],out['ring1'],out['ring7'])
    c1=out['ring1']['train_only_factorial_cells']
    c7=out['ring7']['train_only_factorial_cells']
    cross=Counter()
    for a,b in zip(c1,c7):
      for key in DIMS:
        need(a[key]==b[key],'factor inventory order must match topology')
      cross['same_rounded_readout_actor_margin']+=int(
        a['readout_actor_margin']==b['readout_actor_margin'])
      cross['same_raw_readout_actor_margin']+=int(
        a['raw_actor_margin']==b['raw_actor_margin'])
      cross['same_readout_actor_sign']+=int(
        a['actor_readout_aligned']==b['actor_readout_aligned'])
      cross['same_forward_QK_margin']+=int(
        a['original_actor_QK_margin']==b['original_actor_QK_margin'])
    print(json.dumps({
       'schema':'ar027t/original-native-lexical-factorial/1',
       'status':'PASS',
       'scope':'independent saved native 1024D readout/physical value dot and 64D QK score; NOT model forward or original BPTT replay',
       'cross_topology':dict(cross),
       'original_frozen_roster_reconciliation':original_roster,
       'runs':out},sort_keys=True,indent=2))
if __name__=='__main__':
    need(len(sys.argv)==4,'usage: audit.py ring1-full.jsonl ring7-full.jsonl ar027s-original-roster.jsonl')
    main(sys.argv[1:])
