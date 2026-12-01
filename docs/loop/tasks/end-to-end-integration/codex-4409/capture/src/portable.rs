use super::*;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Prepared, PkmV4Observation};

struct Trace {
    routes: Vec<i32>,
    tail: Vec<i32>,
}

impl Trace {
    fn new() -> Self {
        Self {
            routes: vec![i32::MIN; LAYERS * HEADS * 12],
            tail: vec![i32::MIN; DIM * TAIL_VECTORS],
        }
    }

    fn observe(&mut self, event: PkmV4Observation<'_>) {
        let mut assign = |n: usize, slice| {
            self.tail[n * DIM..(n + 1) * DIM].copy_from_slice(slice);
        };
        match event {
            PkmV4Observation::Route(layer, head, slots, raw, weights) => {
                let at = (layer * HEADS + head) * 12;
                self.routes[at..at + 4].copy_from_slice(&slots.map(|slot| slot as i32));
                self.routes[at + 4..at + 8].copy_from_slice(&raw);
                self.routes[at + 8..at + 12].copy_from_slice(&weights);
            }
            PkmV4Observation::Tail(query, rotor, ffn, read) => {
                assign(0, query);
                assign(1, rotor);
                assign(2, ffn);
                assign(3, read);
            }
            PkmV4Observation::BeforeNorm(before_norm) => assign(4, before_norm),
            PkmV4Observation::Heads(coarse, fine) => {
                assign(5, coarse);
                assign(6, fine);
            }
        }
    }
}

fn difference(expected: &Row, actual: &Row, name: &str) -> Result<()> {
    if expected == actual {
        return Ok(());
    }
    let route = expected
        .routes
        .iter()
        .flatten()
        .zip(actual.routes.iter().flatten())
        .position(|(a, b)| a != b)
        .map(|at| (at / HEADS, at % HEADS));
    Err(format!(
        "{name} mismatch for row {} (id/block/carry/shift match: {}/{}/{}/{}, first differing route (layer, head): {route:?}, final query/rotor/ffn/read/before-norm/coarse/fine match: {}/{}/{}/{}/{}/{}/{})",
        expected.id,
        expected.id == actual.id && expected.prefix_u16le_sha256 == actual.prefix_u16le_sha256,
        expected.winner == actual.winner,
        expected.carry_i32le_sha256 == actual.carry_i32le_sha256,
        expected.shift_hist_i32le_sha256 == actual.shift_hist_i32le_sha256,
        expected.tail.query == actual.tail.query,
        expected.tail.rotor == actual.tail.rotor,
        expected.tail.ffn == actual.tail.ffn,
        expected.tail.read == actual.tail.read,
        expected.tail.before_norm == actual.tail.before_norm,
        expected.tail.h_coarse == actual.tail.h_coarse,
        expected.tail.h_fine == actual.tail.h_fine,
    ).into())
}

pub fn parity(
    checkpoint: &str,
    pin: &str,
    input: &str,
    input_pin: &str,
    device: &str,
    device_pin: &str,
) -> Result<()> {
    let (reference, _) = model(checkpoint, pin)?;
    let prepared = ButterflyV4Prepared::from_model(&reference)?;
    let requests = requests(input, input_pin)?;
    let device: Vec<Row> = read_jsonl(&pinned_bytes(device, device_pin)?)?;
    require(
        requests.len() == device.len(),
        "device and portable requests length mismatch",
    )?;
    for (request, physical) in requests.iter().zip(&device) {
        let mut prepared_state = prepared.new_session();
        let mut reference_state = reference.new_session();
        let (&last, head) = request
            .prefix
            .split_last()
            .ok_or("empty original-ID history")?;
        for &id in head {
            prepared.step_greedy(id, &mut prepared_state)?;
            reference.step(id, &mut reference_state)?;
        }
        let mut fast_trace = Trace::new();
        let mut reference_trace = Trace::new();
        let fast_id =
            prepared.step_greedy_with_pkm_observer(last, &mut prepared_state, |event| {
                fast_trace.observe(event)
            })?;
        let reference_id = reference
            .step_with_pkm_observer(
                last,
                &mut reference_state,
                Some(|event: PkmV4Observation<'_>| reference_trace.observe(event)),
            )?
            .greedy_token;
        require(
            prepared_state.carry == reference_state.carry
                && prepared_state.shift_hist == reference_state.shift_hist
                && prepared_state.tokens_seen == reference_state.tokens_seen
                && usize::try_from(prepared_state.tokens_seen)? == request.prefix.len(),
            &format!(
                "portable/reference raw carried words mismatch for row {}",
                request.id
            ),
        )?;
        let carry: Vec<_> = prepared_state.carry.into_iter().flatten().collect();
        let shift: Vec<_> = prepared_state.shift_hist.into_iter().flatten().collect();
        let fast = row(
            request,
            fast_id,
            &carry,
            &shift,
            &fast_trace.routes,
            &fast_trace.tail,
        )?;
        let training_ref = row(
            request,
            reference_id,
            &carry,
            &shift,
            &reference_trace.routes,
            &reference_trace.tail,
        )?;
        difference(&fast, &training_ref, "portable serving/training reference")?;
        difference(&fast, physical, "portable/physical")?;
    }
    println!(
        "{}",
        serde_json::json!({
            "schema": "uor-r4.4409-tail-pkm-parity/1",
            "checkpoint_sha256": pin,
            "requests_sha256": input_pin,
            "physical_sha256": device_pin,
            "rows": requests.len(),
            "route_slot_score_weight_comparisons": requests.len() * LAYERS * HEADS * 12,
            "tail_word_comparisons": requests.len() * DIM * TAIL_VECTORS,
            "original_id_carry_shift_match": true,
        })
    );
    Ok(())
}
