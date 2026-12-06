#!/usr/bin/env python3
"""Saved-only native top-k/sparsemax gradient-active score-gap audit.

This does NOT reimplement model forward, original BPTT, native source-value lookup,
or the integer optimizer. It independently checks cached exact score/support
constraints and observed backward-stage row totals.
"""
import collections, hashlib, json, statistics, sys
from pathlib import Path

EXPECTED = {'AR027F_ORIGINAL_NATIVE_CREDIT_TRACE':96, 'seal':1,
    'identity_parity':1,'angular_finite_difference_probe':1,'AR027F_TRACE_COMPLETE':1}
SOURCE='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'

def require(value,msg):
    if not value:raise AssertionError(msg)

def run(path,topology):
    raw=Path(path).read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    require(dict(collections.Counter(x['stage'] for x in rows))==EXPECTED,'native evidence stage census')
    seal=next(x for x in rows if x['stage']=='seal')
    require(seal['cross_plane_variant']==topology,'topology must be pinned')
    require(seal['original_checkpoint_sha256']==SOURCE and seal['original_tokenizer_sha256']==TOK,'original frozen input sha')
    require(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5],'original disjoint train/heldout')
    require(seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],'seal flags')
    require(rows[-1]['stage']=='AR027F_TRACE_COMPLETE' and rows[-1]['frozen_model_unchanged'] and
            rows[-1]['no_model_promotion'] and rows[-1]['no_S21_TEST_access'],'final seal')
    cases=[x for x in rows if x['stage']=='AR027F_ORIGINAL_NATIVE_CREDIT_TRACE' and
           x['arm']=='conditioned_upstream_original_BPE_train']
    require(len(cases)==24,'24 actual original true-target TRAIN cases')
    require(len({(x['article'],x['reverse'],x['swap'],x['side']) for x in cases})==24,'unique training configurations')
    statuses=collections.Counter()
    record=[]
    for row in cases:
        for step in row['trace_rows']:
            gs=step['i_active_score_gaps']
            require(len(gs)==step['h_active_groups'],'native h_active_groups equal exact score diagnostics')
            for g in gs:
                require(g['step']==step['step'],'backward step matches cached original forward')
                require(g['nonzero_dr']>0,'only active dr groups captured')
                require(g['topk_len']>=1 and 1<=g['positive_support']<=g['topk_len']<=8,'sparsemax support and fixed top8')
                require(g['topk_len']==min(8,g['total_visible']),'all native visible sources are eligible topk')
                require(g['first_entry_value_step'] is not None and
                        g['first_entry_key_writer_step']==g['first_entry_value_step']-1,
                        'first source physical writer one-step lag')
                require(g['first_entry_key_writer_step']<g['step'],'first source causal')
                if g['topk_len']>=2:
                    z0,z1=g['score_first'],g['score_second']
                    gap=z0-z1
                    require(z1 is not None and gap>=0 and g['gap_first_second']==gap,'exact integer descending top scores and gap')
                    eligible=gap<32768
                    require(g['second_eligible_by_exact_threshold']==eligible,'strict two-source integer sparsemax threshold')
                    require((g['positive_support']>=2)==eligible,'exact native second-support condition')
                    require((g['weight_second']>0)==eligible,'second sparsemax weight confirms support')
                    require(g['second_entry_value_step'] is not None and
                            g['second_entry_key_writer_step']==g['second_entry_value_step']-1 and
                            g['second_entry_key_writer_step']<g['step'],'second physical source lag')
                else:
                    gap=None
                    require(g['score_second'] is None and g['gap_first_second'] is None and
                            not g['second_eligible_by_exact_threshold'] and g['weight_second']==0 and
                            g['positive_support']==1,'only one visible source')
                require(g['weight_first']>0,'highest score is positive in sparsemax')
                require(g['nonzero_dp']<=g['positive_support'] and
                        g['nonzero_dz']<=g['positive_support'],'reported derivative counts bounded by support')
                require(g['positive_support']!=1 or g['nonzero_dz']==0,'singleton cannot produce centered dz')
                statuses['active_groups']+=1
                statuses['topk_len_1']+=int(g['topk_len']==1)
                statuses['topk_ge2']+=int(g['topk_len']>=2)
                statuses['support1']+=int(g['positive_support']==1)
                statuses['support_ge2']+=int(g['positive_support']>=2)
                statuses['score_gap_ge_32768']+=int(gap is not None and gap>=32768)
                statuses['score_gap_lt_32768']+=int(gap is not None and gap<32768)
                statuses['nonzero_dp_groups']+=int(g['nonzero_dp']>0)
                statuses['nonzero_dz_groups']+=int(g['nonzero_dz']>0)
                statuses['nonzero_dz_entries']+=g['nonzero_dz']
                record.append({'article':row['article'],'reverse':row['reverse'],
                               'swap':row['swap'],'side':row['side'],
                               **g})
    require(statuses['active_groups']==sum(t['h_active_groups'] for c in cases for t in c['trace_rows']),'per-token active counter reconciliation')
    require(statuses['support1']==sum(t['h_active_support_singleton'] for c in cases for t in c['trace_rows']),'native singleton support counter reconciliation')
    require(statuses['nonzero_dz_entries']==sum(t['dz_nonzero'] for c in cases for t in c['trace_rows']),'native dz row counter reconciliation')
    gaps=[x['gap_first_second'] for x in record if x['gap_first_second'] is not None]
    return {
        'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),
        'record_count':len(rows),'train_cases':len(cases),
        'metrics':dict(sorted(statuses.items())),
        'gap_min':min(gaps) if gaps else None,
        'gap_median':statistics.median(gaps) if gaps else None,
        'gap_max':max(gaps) if gaps else None,
        'active_groups':record}

if __name__=='__main__':
    require(len(sys.argv)==3,'usage audit.py <ring1-native.jsonl> <ring7-native.jsonl>')
    runs=[run(path,name) for path,name in zip(sys.argv[1:],('ring1','ring7'))]
    require(runs[0]['metrics']['support_ge2']>0,'ring1 active competing source baseline absent')
    require(runs[1]['metrics']['support_ge2']==0 and runs[1]['metrics']['nonzero_dz_entries']==0,
            'ring7 singleton native negative control absent')
    print(json.dumps({'schema':'ar027i/original-native-topk-sparsemax-scoregap/1',
                      'status':'PASS','scope':'saved-only exact cached score-gap/positive support parity, no model kernel replay',
                      'runs':runs},indent=2,sort_keys=True))
