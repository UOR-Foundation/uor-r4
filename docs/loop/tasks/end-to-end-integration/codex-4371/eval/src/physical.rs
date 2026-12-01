use crate::{intake::Intake, pinned, require, sha, write_new, CAP, CUBIN, EOS};
use std::{cmp::Reverse, path::Path};

fn best(words: &[i32], enabled: impl Fn(usize) -> bool) -> Result<usize> {
    (0..words.len())
        .filter(|&i| enabled(i))
        .min_by_key(|&i| (Reverse(words[i]), i))
        .ok_or_else(|| "no eligible rival".into())
}
fn rank(words: &[i32], target: usize, eligible: impl Fn(usize) -> bool) -> Result<Value> {
    let rival = best(words, |i| i != target && eligible(i))?;
    let winner = best(words, &eligible)?;
    Ok(
        json!({"target":target,"score_q15":words[target],"winner":winner,
        "strongest_rival":rival,"strongest_rival_score_q15":words[rival],
        "margin_q15":i64::from(words[target])-i64::from(words[rival]),
        "tied_winners":(0..words.len()).filter(|&i|eligible(i)&&words[i]==words[winner]).collect::<Vec<_>>() }),
    )
}
fn capture(
    engine: &Engine,
    model: &ButterflyV3Model,
    row: &crate::intake::Example,
    mate: u16,
) -> Result<Value> {
    let start_row = Row {
        prefix: row.tape.prefix.clone(),
        expected: vec![EOS],
    };
    let state = prefill(engine, model, &start_row)?;
    let mut native = rust_prefill(model, &start_row)?;
    require(
        state == State::from(native.clone()),
        "prefill carry and shifts differ from native",
    )?;
    let blind = arm(
        engine,
        model,
        state.clone(),
        &start_row,
        &start_row,
        [EOS; 2],
        CAP,
    )?;
    let repeated = arm(
        engine,
        model,
        state.clone(),
        &start_row,
        &start_row,
        [EOS; 2],
        CAP,
    )?;
    require(blind == repeated, "blind rollout sham differs")?;
    let last = *row.tape.prefix.last().ok_or("missing final prefix ID")?;
    let native_first = verify_step(model, last, &mut native, &blind)?;
    require(
        blind.emitted.first() == Some(&native_first),
        "blind first step does not match emitted tape",
    )?;
    let mut native_emitted = vec![native_first];
    while native_emitted.len() < CAP
        && ![0, EOS].contains(native_emitted.last().ok_or("empty native tape")?)
    {
        let input = *native_emitted.last().ok_or("empty native tape")?;
        native_emitted.push(model.step(input, &mut native)?.greedy_token);
    }
    require(
        native_emitted == blind.emitted,
        "full CUDA/native greedy trajectory differs",
    )?;
    require(!blind.emitted.contains(&0), "ordinary BOS refusal")?;

    let gold = row.tape.expected[0];
    // Obtain target vectors only after label-independent physical rollout and native parity.
    let read = |targets: [u16; 2]| {
        engine.launch(
            model.cfg,
            &state,
            Request {
                inputs: &[last],
                rollout: true,
                steps: 1,
                eos: [EOS; 2],
                targets,
            },
        )
    };
    let ordinary = read([EOS; 2])?;
    let diagnostics = read([gold, native_first])?;
    let start = 2 + model.cfg.dim;
    let coarse_end = start + HIER_COARSE;
    let fine_end = coarse_end + 2 * HIER_FINE;
    require(
        ordinary.n_emitted == 1
            && diagnostics.n_emitted == 1
            && ordinary.state == blind.after
            && diagnostics.state == blind.after
            && ordinary.trace[..coarse_end] == diagnostics.trace[..coarse_end]
            && ordinary.trace[fine_end..] == diagnostics.trace[fine_end..]
            && ordinary.trace[0] as usize
                == usize::from(model.vocab_perm[usize::from(native_first)])
            && ordinary.trace[start..coarse_end] == blind.first.coarse_scores,
        "targets changed a physical opening transition",
    )?;
    let coarse = &ordinary.trace[start..coarse_end];
    let gold_fine = &diagnostics.trace[coarse_end..coarse_end + HIER_FINE];
    let emitted_fine = &diagnostics.trace[coarse_end + HIER_FINE..fine_end];
    let slot = |token| usize::from(model.vocab_perm[usize::from(token)]);
    let (g, p, w) = (slot(gold), slot(mate), slot(native_first));
    let (gc, pc, wc) = (g / HIER_FINE, p / HIER_FINE, w / HIER_FINE);
    for (group, vector) in [(gc, gold_fine), (wc, emitted_fine)] {
        require(
            vector.iter().enumerate().all(|(f, &word)| {
                word == rust_fine_score(model, &blind.first.hidden_q15, group * HIER_FINE + f)
            }),
            "CUDA/native raw fine score vectors differ",
        )?;
    }
    let fine_has = |group, f| admissible(model, model.vocab_inv[group * HIER_FINE + f]);
    let coarse_has = |group| (0..HIER_FINE).any(|f| fine_has(group, f));
    let coarse_rank = rank(coarse, gc, coarse_has)?;
    let gold_fine_rank = rank(gold_fine, g % HIER_FINE, |f| fine_has(gc, f))?;
    let chosen_fine = best(emitted_fine, |f| fine_has(wc, f))?;
    require(
        coarse_rank["winner"] == wc
            && chosen_fine == w % HIER_FINE
            && emitted_fine[chosen_fine] == blind.greedy_fine_score_q15,
        "stable raw score election differs",
    )?;
    let outside = best(coarse, |c| coarse_has(c) && c != gc && c != pc)?;
    let (pair_stage, pair_gap) = if gc == pc {
        (
            "fine",
            i64::from(gold_fine[g % HIER_FINE]) - i64::from(gold_fine[p % HIER_FINE]),
        )
    } else {
        ("coarse", i64::from(coarse[gc]) - i64::from(coarse[pc]))
    };
    let grade = crate::verify::classify(&blind.emitted, &row.tape.expected, blind.stop_reason);
    let prefix_bytes: Vec<_> = row
        .tape
        .prefix
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect();
    let trace_sha = sha(&serde_json::to_vec(&(&state, &blind.first, &blind.after))?);
    Ok(
        json!({"id":row.tape.id,"pair":row.tape.pair,"side":row.tape.side,
        "family_sha256":row.family,"top_family":row.top_family,
        "prefix_u16le_sha256":sha(&prefix_bytes),"prefix_ids":row.tape.prefix.len(),
        "gold_opening_id":gold,"partner_opening_id":mate,"actual_opening_id":native_first,
        "gold_group":gc,"partner_group":pc,"elected_group":wc,"elected_fine":chosen_fine,
        "gold_group_admitted":wc==gc,"raw_coarse_q15":coarse,"raw_gold_fine_q15":gold_fine,
        "raw_elected_fine_q15":emitted_fine,"coarse":coarse_rank,"gold_fine":gold_fine_rank,
        "strongest_external_group":{"index":outside,"score_q15":coarse[outside],
            "tied_maxima":(0..coarse.len()).filter(|&c|coarse_has(c)&&c!=gc&&c!=pc&&coarse[c]==coarse[outside]).collect::<Vec<_>>()},
        "pair_stage":pair_stage,"gold_minus_partner_q15":pair_gap,
        "emitted":blind.emitted,"stop":blind.stop_reason,"expected_len":row.tape.expected.len(),
        "grade":grade,"first_id_match":native_first==gold,
        "native_opening_sha256":trace_sha,"native_full_tokens_equal":true,"blind_sham_equal":true,
        "physical_diagnostics_invariant":true}),
    )
}
pub(crate) fn physical(
    input: Intake,
    cubin: &str,
    checkpoint: &str,
    pin: &str,
    arm_name: &str,
    out: &str,
) -> Result<()> {
    let step = match arm_name {
        "parent" => 3333,
        "zero" | "paired" => 3422,
        _ => return Err("invalid model arm".into()),
    };
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "require CUDA_DISABLE_PTX_JIT=1",
    )?;
    require(
        arm_name != "parent"
            || (input.split == "train"
                && pin == "20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589"),
        "parent reference must use original TRAIN-only checkpoint",
    )?;
    input.check_endpoint(arm_name, pin)?;
    let artifact = pinned(checkpoint, pin)?;
    let code = pinned(cubin, CUBIN)?;
    let model = ButterflyV3Model::from_bytes(&artifact)?;
    require(
        model.step == step && model.cfg.vocab == 4096,
        "unexpected inventory or endpoint update count",
    )?;
    let engine = Engine::new(&model, &artifact, code)?;
    require(
        engine.gpu_name == "NVIDIA GeForce RTX 4090" && engine.gpu_cc == (8, 9),
        "requires physical RTX 4090 sm_89",
    )?;
    let gpu_uuid = hex::encode(engine.stream.context().uuid()?.bytes.map(|part| part as u8));
    let output = Path::new(out);
    crate::private_dir(output)?;
    let mut stream = BufWriter::new(fs::File::create_new(output.join("rows.jsonl"))?);
    for pair in input.examples.chunks_exact(2) {
        for (index, example) in pair.iter().enumerate() {
            let row = capture(&engine, &model, example, pair[1 - index].tape.expected[0])
                .map_err(|e| format!("evaluation row {}: {e}", example.tape.id))?;
            serde_json::to_writer(&mut stream, &row)?;
            writeln!(stream)?;
            stream.flush()?;
        }
    }
    let rows = fs::read(output.join("rows.jsonl"))?;
    let report = json!({"schema":"uor-matched-human-physical/1","split":input.split,"arm":arm_name,"step":step,
        "artifact_sha256":pin,"cubin_sha256":CUBIN,"rows_sha256":sha(&rows),"count":input.examples.len(),
        "cap":CAP,"gpu_uuid":gpu_uuid,"gpu":engine.gpu_name,"gpu_cc":engine.gpu_cc,
        "held_release_sha256":input.release_sha256,
        "native_scope":"complete emitted trajectory, raw opening carry/shift/hidden/routes/read-slot IDs/coarse/fine; later internal CUDA state not exported"});
    write_new(
        &output.join("report.json"),
        &serde_json::to_vec_pretty(&report)?,
    )
}
