#!/usr/bin/env python3
"""AR027w independent saved-only EXACT original HuiBelkin 64-way loss replay.

Given actual AR027v frozen native projected output-score arrays, recalculate
their original copy gate-mixed scores and actual native original loss formula.
Then check against AR027w original Rust kernel's no-output-copy-score ablation.
No model inference, learned weights, BPTT, oracle labels or new runtime.
"""
from collections import Counter,defaultdict
from pathlib import Path
import hashlib,json,sys,statistics
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def require(x,msg):
    if not x:raise AssertionError(msg)
def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def shift(x,k):return (int(x)+(1<<(k-1)))>>k
def clamp32(x):return max(-(1<<31),min((1<<31)-1,int(x)))
def mix(s,contributions,gates):
    require(len(contributions)==len(gates),'original head gate count')
    return clamp32(shift((32768-sum(gates))*int(s)+
        sum(int(g)*int(v) for g,v in zip(gates,contributions)),15))
def hui64(scores,target,weight=64):
    require(len(scores)==64 and 0<=target<64,'original 64-way score/target')
    require(weight==64,'frozen original loss positive weight')
    accum=0
    for i,z in enumerate(scores):
        if i==target:
            delta=int(z)-32768
            accum+=weight*((delta*delta)>>15)
        else:
            accum+=(int(z)*int(z))>>15
    return min(accum>>1,(1<<64)-1)
def cases_from(path,kind,topology):
    data=Path(path).read_bytes()
    rows=[json.loads(line) for line in data.splitlines()]
    if kind=='original':
        require(Counter(x['stage'] for x in rows)=={
           'seal':1,'identity_parity':1,'AR027V_ORIGINAL_PROJECTED':24,
           'AR027V_COMPLETE':1},'original AR027v 27 native records')
        seal=rows[0]
        require(seal['original_checkpoint_sha256']==MODEL and
          seal['original_tokenizer_sha256']==TOKEN and
          seal['cross_plane_variant']==topology and
          seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5] and
          seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
          'original frozen model and original TRAIN-only partition')
        exit=rows[-1]
        require(exit['topology']==topology and exit['no_model_promotion']
         and exit['S21_TEST_unopened'] and exit['frozen_checkpoint_unchanged'],
         'original AR027v frozen exit')
        stage='AR027V_ORIGINAL_PROJECTED'
    else:
        require(Counter(x['stage'] for x in rows)=={
          'seal':1,'AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION':24,
          'AR027W_ABLATION_COMPLETE':1},'AR027w original Rust native 26-row ablation')
        seal=rows[0]
        require(seal['original_checkpoint_sha256']==MODEL and
          seal['original_tokenizer_sha256']==TOKEN and
          seal['cross_plane_variant']==topology and
          seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
          'AR027w original frozen model and sealed test')
        exit=rows[-1]
        require(exit['topology']==topology and exit['loss_kind']==
           'HuiBelkinRescaledSquare { pos_weight_k: 64 }' and
           exit['native_original_loss_kernel']=='butterfly_rotor::loss_and_grad_64' and
           exit['original_native_cases']==24 and exit['S21_TEST_unopened'] and
           exit['no_model_promotion'] and exit['no_native_inference_or_BPTT_modification'],
           'AR027w frozen original loss kind and kernel integrity')
        stage='AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION'
    keys=['article','reverse','swap','side']
    cases={}
    for x in rows:
        if x['stage']!=stage:continue
        key=tuple(x[k] for k in keys)
        require(key not in cases and x['article'] in (0,2,3),
            'unique original TRAIN factorial key')
        require(x['topology']==topology,'correct original topology')
        cases[key]=x
    require(set(cases)=={(a,rev,sw,side)
        for a in (0,2,3) for rev in (False,True)
        for sw in (False,True) for side in (0,1)},
        'complete 24 original TRAIN actor questions')
    if kind=='ablation':
        require(exit['original_input_sha256']==digest(original_path[topology]),
            'frozen original source receipt matches actual native Rust input')
    return cases
original_path={}
def audit(original,ablation,topology):
    original_path[topology]=str(original)
    orig=cases_from(original,'original',topology)
    out=cases_from(ablation,'ablation',topology)
    counts=Counter()
    details=[]
    for key,x in sorted(orig.items()):
        y=out[key]
        require(x['true_target']==y['true_target'] and
            x['wrong_target']==y['wrong_target'] and
            x['true_coarse_cell']==y['true_coarse_cell'] and
            x['wrong_coarse_cell']==y['wrong_coarse_cell'] and
            x['true_fine_slot']==y['true_fine_slot'] and
            x['wrong_fine_slot']==y['wrong_fine_slot'],
            'original native actual true/wrong token and hierarchical slots unchanged')
        require(x['source_labels_posthoc_only'] and
            x['original_forward_and_BPTT_unchanged'] and
            y['source_labels_grade_only'] and
            y['original_native_mixed_loss_exact_parity'] and
            y['counterfactual_score_only_not_no_copy_inference'],
            'source address never became oracle and offline intervention only')
        require(x['source_writer_steps']==[i-1 for i in x['source_value_steps']],
            'physical native causal writer lag')
        require(x['same_coarse_cell']==False,'different 64-way coarse output head cells')
        coarse_raw=x['native_original_full_coarse_raw']
        coarse_mix=x['native_original_full_coarse_mixed']
        tr=x['native_original_true_cell_fine_raw']
        tm=x['native_original_true_cell_fine_mixed']
        wr=x['native_original_wrong_cell_fine_raw']
        wm=x['native_original_wrong_cell_fine_mixed']
        for scores in (coarse_raw,coarse_mix,tr,tm,wr,wm):
            require(len(scores)==64,'complete original 64-way recorded scores')
        cg=x['native_copy_coarse_gates_q15']
        fg=x['native_copy_fine_gates_q15']
        votes=x['native_copy_slots_by_head']
        hc=x['native_copy_coarse_by_head']
        ht=x['native_copy_true_cell_fine_by_head']
        hw=x['native_copy_wrong_cell_fine_by_head']
        require(len(votes)==len(cg)==len(fg)==len(hc)==len(ht)==len(hw)>0,
           'real original copy heads and coarse/fine gates')
        require(all(0<=int(g)<=32768 for g in cg+fg),
           'Q15 gate bounds')
        tc,wc=x['true_coarse_cell'],x['wrong_coarse_cell']
        tf,wf=x['true_fine_slot'],x['wrong_fine_slot']
        for h,slots in enumerate(votes):
            c=[0]*64
            t=[0]*64
            w=[0]*64
            for slot,weight in slots:
                require(0<=slot<4096 and 0<=weight<=32768,
                     'original copy candidate voting slot and Q15 weight')
                c[slot//64]+=weight
                if slot//64==tc:t[slot%64]+=weight
                if slot//64==wc:w[slot%64]+=weight
            require(c==hc[h] and t==ht[h] and w==hw[h],
                'independent copy votes from actual raw physical slots')
        cm=[mix(z,[hc[h][i] for h in range(len(votes))],cg)
            for i,z in enumerate(coarse_raw)]
        tcm=[mix(z,[ht[h][i] for h in range(len(votes))],fg)
            for i,z in enumerate(tr)]
        wcm=[mix(z,[hw[h][i] for h in range(len(votes))],fg)
            for i,z in enumerate(wr)]
        require(cm==coarse_mix and tcm==tm and wcm==wm,
            'all original native coarse/fine score copy mixing exact')
        expected={
          'original_mixed_true_coarse':hui64(cm,tc),
          'original_mixed_wrong_coarse':hui64(cm,wc),
          'original_mixed_true_fine':hui64(tcm,tf),
          'original_mixed_wrong_fine':hui64(wcm,wf),
          'counterfactual_raw_true_coarse':hui64(coarse_raw,tc),
          'counterfactual_raw_wrong_coarse':hui64(coarse_raw,wc),
          'counterfactual_raw_true_fine':hui64(tr,tf),
          'counterfactual_raw_wrong_fine':hui64(wr,wf)}
        for field,answer in expected.items():
            require(y[field]==answer,f'independent exact original HuiBelkin 64-way {field}')
        require(expected['original_mixed_true_coarse']==x['native_true_coarse_loss'] and
          expected['original_mixed_true_fine']==x['native_true_fine_loss'] and
          expected['original_mixed_wrong_coarse']==x['native_wrong_coarse_loss'] and
          expected['original_mixed_wrong_fine']==x['native_wrong_fine_loss'],
          'native original mixed loss FULL exact parity to independent Python')
        mtrue=expected['original_mixed_true_coarse']+expected['original_mixed_true_fine']
        mwrong=expected['original_mixed_wrong_coarse']+expected['original_mixed_wrong_fine']
        rtrue=expected['counterfactual_raw_true_coarse']+expected['counterfactual_raw_true_fine']
        rwrong=expected['counterfactual_raw_wrong_coarse']+expected['counterfactual_raw_wrong_fine']
        require(mtrue==x['native_original_true_NTP_loss']==
            y['original_mixed_true_loss'] and
            mwrong==x['native_original_wrong_NTP_loss']==
            y['original_mixed_wrong_loss'] and
            rtrue==y['counterfactual_raw_true_loss'] and
            rwrong==y['counterfactual_raw_wrong_loss'],
            'real original native mixed total and frozen raw ablation')
        adv_mix=mwrong-mtrue
        adv_raw=rwrong-rtrue
        effect=adv_mix-adv_raw
        require(adv_mix==int(y['original_wrong_minus_true_advantage']) and
            adv_raw==int(y['no_output_copy_wrong_minus_true_advantage']) and
            effect==int(y['copy_effect_on_advantage']) and
            mtrue-rtrue==int(y['copy_effect_on_true_loss']) and
            mwrong-rwrong==int(y['copy_effect_on_wrong_loss']),
            'original native Rust Q15 loss margin exactly matched by Python')
        votes_true=any(slot==x['true_slot'] and weight>0
           for head in votes for slot,weight in head)
        votes_wrong=any(slot==x['wrong_slot'] and weight>0
           for head in votes for slot,weight in head)
        require(votes_true==y['copy_votes_true_token'] and
            votes_wrong==y['copy_votes_wrong_token'],
           'copy vote same original token slot, not inferred from source label')
        require((x['native_original_greedy_BPE']==x['true_target'])==
           y['original_greedy_true_BPE'],'observed native greedy unchanged')
        for label,z in (('original_mixed_true_loss',mtrue),
          ('original_mixed_wrong_loss',mwrong),('raw_true_loss',rtrue),
          ('raw_wrong_loss',rwrong)):
            counts[label+'_sum']+=z
        counts['native_cases']+=1
        counts['orig_true_preferred']+=int(adv_mix>0)
        counts['orig_loss_ties']+=int(adv_mix==0)
        counts['raw_true_preferred']+=int(adv_raw>0)
        counts['raw_loss_ties']+=int(adv_raw==0)
        counts['copy_helps_relative_loss']+=int(effect>0)
        counts['copy_hurts_relative_loss']+=int(effect<0)
        counts['copy_neutral_relative_loss']+=int(effect==0)
        counts['copy_reduces_true_loss']+=int(mtrue-rtrue<0)
        counts['copy_increases_true_loss']+=int(mtrue-rtrue>0)
        counts['copy_reduces_wrong_loss']+=int(mwrong-rwrong<0)
        counts['copy_votes_true']+=int(votes_true)
        counts['copy_votes_wrong']+=int(votes_wrong)
        counts['original_greedy_true']+=int(x['native_original_greedy_BPE']==x['true_target'])
        counts['coarse_copy_improves_true_loss']+=int(
          expected['original_mixed_true_coarse']<
          expected['counterfactual_raw_true_coarse'])
        counts['fine_copy_improves_true_loss']+=int(
          expected['original_mixed_true_fine']<
          expected['counterfactual_raw_true_fine'])
        d={
           'article':key[0],'reverse':key[1],'swap':key[2],
           'side':key[3],
           'true_BPE':x['true_target'],'wrong_BPE':x['wrong_target'],
           'native_copy_coarse_gates':cg,'native_copy_fine_gates':fg,
           'original_mixed_true_coarse':expected['original_mixed_true_coarse'],
           'original_mixed_true_fine':expected['original_mixed_true_fine'],
           'original_mixed_wrong_coarse':expected['original_mixed_wrong_coarse'],
           'original_mixed_wrong_fine':expected['original_mixed_wrong_fine'],
           'counterfactual_raw_true_coarse':expected['counterfactual_raw_true_coarse'],
           'counterfactual_raw_true_fine':expected['counterfactual_raw_true_fine'],
           'counterfactual_raw_wrong_coarse':expected['counterfactual_raw_wrong_coarse'],
           'counterfactual_raw_wrong_fine':expected['counterfactual_raw_wrong_fine'],
           'original_true_minus_raw_true':mtrue-rtrue,
           'original_wrong_minus_raw_wrong':mwrong-rwrong,
           'original_true_loss':mtrue,'original_wrong_loss':mwrong,
           'counterfactual_raw_true_loss':rtrue,'counterfactual_raw_wrong_loss':rwrong,
           'original_true_advantage':adv_mix,'counterfactual_true_advantage':adv_raw,
           'copy_effect_on_true_advantage':effect,
           'original_greedy_true':x['native_original_greedy_BPE']==x['true_target'],
           'copy_votes_true':votes_true,'copy_votes_wrong':votes_wrong
        }
        details.append(d)
    def stats(items):
        return {
         'n':len(items),
         'original_true_better':sum(d['original_true_advantage']>0 for d in items),
         'raw_true_better':sum(d['counterfactual_true_advantage']>0 for d in items),
         'copy_helps_true_vs_wrong':sum(d['copy_effect_on_true_advantage']>0 for d in items),
         'copy_hurts_true_vs_wrong':sum(d['copy_effect_on_true_advantage']<0 for d in items),
         'sum_advantage_copy_effect':sum(d['copy_effect_on_true_advantage'] for d in items),
         'sum_true_loss_copy_effect':sum(d['original_true_minus_raw_true'] for d in items),
         'sum_wrong_loss_copy_effect':sum(d['original_wrong_minus_raw_wrong'] for d in items)
        }
    groupings={
      'by_article':{str(a):stats([d for d in details if d['article']==a])
         for a in (0,2,3)},
      'by_side':{str(s):stats([d for d in details if d['side']==s])
         for s in (0,1)},
      'by_fact_order':{str(r):stats([d for d in details if d['reverse']==r])
         for r in (False,True)},
      'by_value_swap':{str(s):stats([d for d in details if d['swap']==s])
         for s in (False,True)}
    }
    return {'topology':topology,
       'original_native_AR027v_sha256':digest(original),
       'original_native_AR027w_sha256':digest(ablation),
       'source_record_count':24,'metrics':dict(counts),
       'groupings':groupings,'cases':details,
       'limitations':'score-only counterfactual; original projected hidden states frozen; cannot determine counterfactual greedy BPE or no-copy full model'}
if __name__=='__main__':
    require(len(sys.argv)==5,
      'usage: audit.py original-ring1 original-ring7 ablation-ring1 ablation-ring7')
    reports={}
    for i,t in enumerate(('ring1','ring7')):
       reports[t]=audit(sys.argv[1+i],sys.argv[3+i],t)
    print(json.dumps({
      'schema':'ar027w/frozen-native-loss-kernel-posthoc-copy-score-ablation/1',
      'status':'PASS',
      'scope':'independent exact original HuiBelkinRescaledSquare pos_weight_k64 integer 64-way loss, copy mixing and original Rust score-only ablation; not model forward/BPTT',
      'runs':reports},indent=2,sort_keys=True))
