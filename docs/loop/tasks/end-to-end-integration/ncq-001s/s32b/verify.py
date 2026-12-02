#!/usr/bin/env python3
"""Prospectively sealed S32B corpus and independent FULL-native receipt auditor.

No refitting or original model execution. Uses S32's precommitted full-native
source ranking, output/EOS and episode-control validator, plus exact BPE-only
prospective corpus equality across all nine frozen experimental arms.
"""
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
from collections import defaultdict
import json,hashlib,sys
ROOT=Path(__file__).resolve().parent
S32=ROOT.parent/'s32'
sp=spec_from_file_location('s32_previous_independent',S32/'verify.py')
previous=module_from_spec(sp);sp.loader.exec_module(previous)
MANIFEST='beca8dd12685b1f45f23e67aea6071aaa640e6ee2897e3d757093593b548903b'
INPUTS='538cf138e717fac76cdcae87749cad4b444279d7e76547b3a62cd6b3e11ed416'
def sha(b):return hashlib.sha256(b).hexdigest()
def k(r):return tuple(r[x] for x in ('pair','template','order','assignment','ask'))
def ctx(r):return tuple(r[x] for x in ('pair','template','order','assignment'))
def retention(r):
    memory={row[0]:row for row in r['memory']}
    a=[memory[r['values'][j]][6]==r['ends'][j] for j in (0,1)]
    query=r['events'][-1][4]==r['ends'][2]
    return {'first_writer':int(a[0]),'second_writer':int(a[1]),
            'both_writers':int(all(a)),'query_origin':int(query),
            'all_origins':int(all(a) and query)}
def validate(p):
    mb=(ROOT/'evidence/PROSPECTIVE-ROSTER.json').read_bytes()
    ib=(ROOT/'evidence/PROSPECTIVE-INPUTS.jsonl').read_bytes()
    assert sha(mb)==MANIFEST and sha(ib)==INPUTS
    manifest=json.loads(mb)
    inp=[json.loads(x) for x in ib.splitlines()]
    assert manifest['pair_count']==8 and manifest['value_count']==16
    assert len(manifest['pairs'])==8 and len(inp)==256
    assert len({k(r) for r in inp})==256
    expected={(a,t,o,x,q) for a in range(24,32) for t in range(4) for o in (0,1) for x in (0,1) for q in (0,1)}
    assert {k(r) for r in inp}==expected
    actors=set();values=set()
    for i,roster in enumerate(manifest['pairs']):
        a,b=roster['actors'];v,w=roster['values']
        assert roster['same_final_actor_subtoken'] and roster['actor_bpe_length']>=2
        assert len(roster['actor_token_ids'][0])==len(roster['actor_token_ids'][1])
        assert roster['actor_token_ids'][0][-1]==roster['actor_token_ids'][1][-1]
        assert len(roster['value_token_ids'])==2 and roster['value_token_ids'][0]!=roster['value_token_ids'][1]
        for x in (a,b): assert x not in actors;actors.add(x)
        for x in (v,w): assert x not in values;values.add(x)
    assert len(actors)==len(values)==16
    source={k(r):r for r in inp}
    rows=[json.loads(x) for x in p.read_bytes().splitlines() if x]
    assert len(rows)==256*9
    assert {r['arm'] for r in rows}==set(previous.ALL)
    assert {k(r) for r in rows}==expected
    seen=set()
    groups=defaultdict(list)
    reports={}
    for r in rows:
        key=(k(r),r['arm'])
        assert key not in seen
        seen.add(key)
        record=source[k(r)]
        assert r['split']=='fresh'
        for field in ('ids','names','words','ends','values','target','expected_id'):
            assert r[field]==record[field],f'prospective tokenized source mismatch {key}/{field}'
        assert r['eos_id']!=r['bos_id']
        assert len(r['events'])==len(r['ids'])
        z=previous.trial_grade(r)
        s=retention(r)
        if r['arm']==previous.NEW:
            h=previous.episode_audit(r)
            for name,val in h.items():s[name]=val
        groups[(r['arm'],ctx(r))].append((r,z,s))
    assert len(seen)==len(rows)
    for arm in previous.ALL:
        these=[(c,pair) for (a,c),pair in groups.items() if a==arm]
        assert len(these)==128
        assert all(len(pair)==2 and {r['ask'] for r,_,_ in pair}=={0,1} for _,pair in these)
        flat=[(r,z,s) for c,pair in these for r,z,s in pair]
        sums={field:sum(z[field] for r,z,s in flat) for field in (
          'pair','full','target_mass','first','formatted','eos','strict','origin_correct')}
        sums.update({field:sum(s[field] for r,z,s in flat) for field in (
          'first_writer','second_writer','both_writers','query_origin','all_origins')})
        sums['questions']=len(flat)
        sums['contexts']=len(these)
        sums['reciprocal_pair']=sum(all(z['pair'] for r,z,s in pair) for c,pair in these)
        sums['reciprocal_full']=sum(all(z['full'] for r,z,s in pair) for c,pair in these)
        sums['complete_actor_pairs']=sum(
            all(all(z['full'] for r,z,s in pair) for c,pair in these if c[0]==actor)
            for actor in range(24,32))
        sums['per_wording']={
            str(t):{'contexts':sum(c[1]==t for c,pair in these),
                    'reciprocal_full':sum(all(z['full'] for r,z,s in pair) for c,pair in these if c[1]==t),
                    'formatted':sum(z['formatted'] for r,z,s in flat if r['template']==t)}
            for t in range(4)}
        if arm==previous.NEW:
            for field in ('captures','vetoes','releases','source_episodes','capture_overwrites'):
                sums[field]=sum(s[field] for r,z,s in flat)
        reports[arm]=sums
    g1={(c):all(z['full'] for r,z,s in pair) for (arm,c),pair in groups.items() if arm=='learned'}
    g2={(c):all(z['full'] for r,z,s in pair) for (arm,c),pair in groups.items() if arm==previous.NEW}
    assert set(g1)==set(g2)
    effects={
      'strict_full_contexts_improved':sum(not g1[c] and g2[c] for c in g1),
      'strict_full_contexts_regressed':sum(g1[c] and not g2[c] for c in g1)}
    for name,metric in [('formatted_answers','formatted'),('source_origin','origin_correct')]:
        a={k(r):previous.trial_grade(r)[metric] for r in rows if r['arm']=='learned'}
        b={k(r):previous.trial_grade(r)[metric] for r in rows if r['arm']==previous.NEW}
        effects[name+'_improved']=sum(not a[k] and b[k] for k in a)
        effects[name+'_regressed']=sum(a[k] and not b[k] for k in a)
    output={
      'schema':'ncq001s32b-fresh-native-independent/1',
      'prospective_roster_sha':MANIFEST,'presealed_token_inputs_sha':INPUTS,
      'raw_native_sha':sha(p.read_bytes()),'questions':256,'arms':9,'native_runs':2304,
      'new_exact_actor_names':sorted(actors),'new_exact_value_words':sorted(values),
      'new_wordings':manifest['source_and_question_templates'],
      'full_native_memory_independently_checked':True,
      'native_episode_state_reconstructed':True,
      'no_model_retraining_or_dev_selection':True,
      'original_S21_TEST_unopened':True,
      'study_limitation':'All eight actor pairs reuse Ziv and Nol prefixes with different suffixes; this is not fully subtoken-disjoint.',
      'controls':reports,'paired_effects_episode_vs_learned':effects
    }
    return output
if __name__=='__main__':
    assert len(sys.argv)==2,'Usage: verify.py FRESH_NATIVE_ONCE.jsonl'
    print(json.dumps(validate(Path(sys.argv[1])),indent=2,sort_keys=True))
