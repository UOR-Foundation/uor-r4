use super::*;
use serde::Serialize;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub weight: [String; 2],
    pub m: [String; 2],
    pub v: [String; 2],
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub step: usize,
    pub sweep: usize,
    pub block: String,
    pub rows: [usize; 4],
    pub plan: String,
    pub seed: u64,
    pub supervised_ids: u64,
    pub loss: u128,
    pub mask_sha256: String,
    pub stock_gradient_sha256: String,
    pub applied_gradient_sha256: String,
    pub sink_nonzero_k_v_by_lane: [[usize; 2]; 4],
    pub sink_sha256_by_lane: Option<[String; 4]>,
    pub applied_delta_k_v: [usize; 2],
    pub state: State,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub schema: String,
    pub go_sha256: String,
    pub fit_sha256: String,
    pub binary_sha256: String,
    pub parent_sha256: String,
    pub device_uuid: String,
    pub plan: String,
    pub optimizer: String,
    pub packet_members_sha256: String,
    pub steps: usize,
    pub supervised_ids: u64,
    pub backward_passes: usize,
    pub changed_key_value_query_diag_shear: Vec<usize>,
    pub protected_weights_sha256: String,
    pub protected_m_sha256: String,
    pub protected_v_sha256: String,
    pub init: State,
    pub final_state: State,
    pub checkpoint_sha256: String,
    pub step_ledger_sha256: String,
}

fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn state_valid(s: &State) -> bool {
    s.weight.iter().chain(&s.m).chain(&s.v).all(|x| digest(x))
}
fn protected(s: &Summary) -> (&str, &str, &str) {
    (
        &s.protected_weights_sha256,
        &s.protected_m_sha256,
        &s.protected_v_sha256,
    )
}
struct Arm {
    headline: Summary,
    steps: Vec<Step>,
}
fn arm(
    path: &str,
    summary: &str,
    plan: Plan,
    ready: &[Ready],
    go: &str,
    fit: &str,
    bin: &str,
) -> Result<Arm> {
    let dir = Path::new(path);
    let h: Summary = serde_json::from_slice(&pinned(dir.join("summary.json"), summary)?)?;
    let steps: Vec<Step> = lines(&pinned(dir.join("steps.jsonl"), &h.step_ledger_sha256)?)?;
    pinned(dir.join("checkpoint.bin"), &h.checkpoint_sha256)?;
    ensure(
        h.schema == "uor-r4.real-kv-fitter/2"
            && h.plan == plan.name()
            && digest(go)
            && digest(fit)
            && digest(bin)
            && h.go_sha256 == go
            && h.fit_sha256 == fit
            && h.binary_sha256 == bin
            && h.parent_sha256 == PARENT
            && h.device_uuid == DEVICE
            && h.optimizer == "write"
            && h.packet_members_sha256 == MANIFEST
            && h.steps == EPOCHS * ready.len()
            && h.steps == steps.len()
            && h.supervised_ids == 24 * h.steps as u64
            && h.backward_passes == h.steps * (if plan == Plan::Stock { 1 } else { 2 })
            && h.changed_key_value_query_diag_shear.len() == 6
            && h.changed_key_value_query_diag_shear[4..] == [0, 0]
            && state_valid(&h.init)
            && state_valid(&h.final_state)
            && [protected(&h).0, protected(&h).1, protected(&h).2]
                .iter()
                .all(|s| digest(s))
            && steps.last().is_some_and(|s| s.state == h.final_state),
        "run identity, protected state or ledger shape differs",
    )?;
    for (i, s) in steps.iter().enumerate() {
        let epoch = i / ready.len();
        let b = &ready[(i % ready.len() + epoch) % ready.len()];
        let bits = b.omission(plan)?;
        ensure(
            s.step == i + 1
                && s.sweep == epoch + 1
                && s.block == b.id
                && s.rows == b.rows
                && s.plan == plan.name()
                && s.seed == (0x4411_0000 ^ i as u64)
                && s.supervised_ids == 24
                && s.mask_sha256 == sha(&bits)
                && digest(&s.stock_gradient_sha256)
                && digest(&s.applied_gradient_sha256)
                && state_valid(&s.state)
                && s.sink_nonzero_k_v_by_lane
                    .iter()
                    .flatten()
                    .all(|&n| n <= 6144)
                && s.applied_delta_k_v.iter().all(|&n| n <= 6144)
                && (s.applied_delta_k_v == [0, 0])
                    == (s.applied_gradient_sha256 == s.stock_gradient_sha256)
                && if plan == Plan::Stock {
                    s.sink_sha256_by_lane.is_none()
                } else {
                    s.sink_sha256_by_lane
                        .as_ref()
                        .is_some_and(|hs| hs.iter().all(|h| digest(h)))
                },
            "ledger step does not join sealed schedule or hashes",
        )?;
        if plan == Plan::Stock || plan == Plan::Null {
            ensure(
                s.sink_nonzero_k_v_by_lane == [[0; 2]; 4] && s.applied_delta_k_v == [0; 2],
                "baseline logs a treatment delta",
            )?;
        }
    }
    Ok(Arm { headline: h, steps })
}

fn grade(arms: &[Arm; 4]) -> Result<Value> {
    let [stock, null, asked, rival] = arms;
    for a in [null, asked, rival] {
        ensure(
            a.headline.init == stock.headline.init
                && protected(&a.headline) == protected(&stock.headline)
                && a.steps.len() == stock.steps.len(),
            "starting K/V state, protected state or update schedule differs",
        )?;
    }
    ensure(
        stock.headline.checkpoint_sha256 == null.headline.checkpoint_sha256
            && stock.headline.final_state == null.headline.final_state
            && stock.steps.iter().zip(&null.steps).all(|(a, b)| {
                a.state == b.state
                    && a.loss == b.loss
                    && a.stock_gradient_sha256 == b.stock_gradient_sha256
                    && a.applied_gradient_sha256 == b.applied_gradient_sha256
            }),
        "stock/null effective training path differs",
    )?;
    let mut results = Vec::new();
    for a in arms {
        let mut nonzero_by_lane = [[0usize; 2]; 4];
        let mut lane_has_nonzero = [[false; 2]; 4];
        let mut effective_delta_steps = [0; 2];
        let mut updated_weight_steps = [0; 2];
        let mut updated_m_steps = [0; 2];
        let mut updated_v_steps = [0; 2];
        let mut prev = &a.headline.init;
        for step in &a.steps {
            for (lane, n) in step.sink_nonzero_k_v_by_lane.iter().enumerate() {
                for k in 0..2 {
                    nonzero_by_lane[lane][k] += n[k];
                    lane_has_nonzero[lane][k] |= n[k] > 0;
                }
            }
            for k in 0..2 {
                effective_delta_steps[k] += usize::from(step.applied_delta_k_v[k] > 0);
                updated_weight_steps[k] += usize::from(step.state.weight[k] != prev.weight[k]);
                updated_m_steps[k] += usize::from(step.state.m[k] != prev.m[k]);
                updated_v_steps[k] += usize::from(step.state.v[k] != prev.v[k]);
            }
            prev = &step.state;
        }
        let class = if matches!(
            a.headline.plan.as_str(),
            "stock-unmasked" | "zero-redirection"
        ) {
            "baseline"
        } else if !lane_has_nonzero.iter().flatten().any(|&v| v) {
            "zero_measured_source_credit"
        } else if effective_delta_steps == [0, 0] {
            "nonzero_lane_credit_cancels_in_group"
        } else if a.headline.checkpoint_sha256 == stock.headline.checkpoint_sha256 {
            "gradient_delta_without_final_weight_divergence"
        } else {
            "effective_checkpoint_treatment"
        };
        results.push(json!({"plan":a.headline.plan,"classification":class,"nonzero_sink_word_opportunities_k_v_by_lane":nonzero_by_lane,
            "any_nonzero_sink_k_v_by_lane":lane_has_nonzero,"effective_gradient_delta_steps_k_v":effective_delta_steps,
            "updated_weight_steps_k_v":updated_weight_steps,"updated_m_steps_k_v":updated_m_steps,"updated_v_steps_k_v":updated_v_steps,
            "final_k_v_weight_differs_from_stock":std::array::from_fn::<_,2,_>(|k| a.headline.final_state.weight[k]!=stock.headline.final_state.weight[k]),
            "final_k_v_m_differs_from_stock":std::array::from_fn::<_,2,_>(|k| a.headline.final_state.m[k]!=stock.headline.final_state.m[k]),
            "final_k_v_v_differs_from_stock":std::array::from_fn::<_,2,_>(|k| a.headline.final_state.v[k]!=stock.headline.final_state.v[k]),
            "final_changed_key_value_query_diag_shear":a.headline.changed_key_value_query_diag_shear}));
    }
    let effective_both = results[2..]
        .iter()
        .all(|r| r["classification"] == "effective_checkpoint_treatment");
    let pair = asked.headline.checkpoint_sha256 != rival.headline.checkpoint_sha256;
    Ok(
        json!({"schema":"uor-r4.kv-cross-arm-verifier/1","stock_null_exact":true,
        "asked_vs_rival_final_checkpoint_differs":pair,"attributable_two_arm_weight_contrast":pair && effective_both,
        "paired_update_state_differs_steps":asked.steps.iter().zip(&rival.steps).filter(|(a,b)| a.state!=b.state).count(),
        "plans":results,"ordinary_outcomes_scored":false}),
    )
}
pub fn compare(args: &[String]) -> Result<Value> {
    let [packet, candidates, tokenizer, go, fit, binary, s, sp, n, np, a, ap, r, rp] = args else {
        return Err("expected compare PACKET CANDIDATES TOKENIZER GO_SHA FIT_SHA BIN_SHA STOCK_DIR STOCK_SUMMARY_SHA NULL_DIR NULL_SUMMARY_SHA OMIT_ASKED_DIR ASKED_SUMMARY_SHA OMIT_RIVAL_DIR RIVAL_SUMMARY_SHA".into());
    };
    let ready = load(packet, candidates, tokenizer)?;
    let read = |path, pin, plan| arm(path, pin, plan, &ready, go, fit, binary);
    grade(&[
        read(s, sp, Plan::Stock)?,
        read(n, np, Plan::Null)?,
        read(a, ap, Plan::Asked)?,
        read(r, rp, Plan::Rival)?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state(id: &str) -> State {
        State {
            weight: [id.into(), id.into()],
            m: [id.into(), id.into()],
            v: [id.into(), id.into()],
        }
    }
    fn arm(plan: Plan, finish: &str, nonzero: usize, delta: usize) -> Arm {
        let init = state("initial");
        let final_state = state(finish);
        Arm {
            headline: Summary {
                schema: "planted".into(),
                go_sha256: "planted".into(),
                fit_sha256: "planted".into(),
                binary_sha256: "planted".into(),
                parent_sha256: "planted".into(),
                device_uuid: "planted".into(),
                plan: plan.name().into(),
                optimizer: "write".into(),
                packet_members_sha256: "planted".into(),
                steps: 1,
                supervised_ids: 24,
                backward_passes: 0,
                changed_key_value_query_diag_shear: vec![0; 6],
                protected_weights_sha256: "protected".into(),
                protected_m_sha256: "m".into(),
                protected_v_sha256: "v".into(),
                init,
                final_state: final_state.clone(),
                checkpoint_sha256: finish.into(),
                step_ledger_sha256: "ledger".into(),
            },
            steps: vec![Step {
                step: 1,
                sweep: 1,
                block: "plant".into(),
                rows: [0, 1, 2, 3],
                plan: plan.name().into(),
                seed: 0,
                supervised_ids: 24,
                loss: 1,
                mask_sha256: "mask".into(),
                stock_gradient_sha256: "gradient".into(),
                applied_gradient_sha256: "gradient".into(),
                sink_nonzero_k_v_by_lane: [[nonzero, 0]; 4],
                sink_sha256_by_lane: None,
                applied_delta_k_v: [delta, 0],
                state: final_state,
            }],
        }
    }
    #[test]
    fn classifies_effective_inert_and_cancelled_treatment_and_rejects_null_divergence() {
        let mut a = [
            arm(Plan::Stock, "stock", 0, 0),
            arm(Plan::Null, "stock", 0, 0),
            arm(Plan::Asked, "asked", 1, 1),
            arm(Plan::Rival, "rival", 1, 1),
        ];
        assert_eq!(
            grade(&a).unwrap()["attributable_two_arm_weight_contrast"],
            true
        );
        a[3] = arm(Plan::Rival, "stock", 0, 0);
        let result = grade(&a).unwrap();
        assert_eq!(result["attributable_two_arm_weight_contrast"], false);
        assert_eq!(
            result["plans"][3]["classification"],
            "zero_measured_source_credit"
        );
        a[3] = arm(Plan::Rival, "stock", 1, 0);
        assert_eq!(
            grade(&a).unwrap()["plans"][3]["classification"],
            "nonzero_lane_credit_cancels_in_group"
        );
        a[3] = arm(Plan::Rival, "stock", 1, 1);
        assert_eq!(
            grade(&a).unwrap()["plans"][3]["classification"],
            "gradient_delta_without_final_weight_divergence"
        );
        a[1].steps[0].state.m[0] = "changed".into();
        assert!(grade(&a).is_err());
    }
}
