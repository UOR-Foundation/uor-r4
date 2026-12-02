use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    error::Error,
    io::Write,
    process::{Command, Stdio},
};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::{
    CursorArm, DirectRetryEvidencePolicy, FactRole, OpeningProbe, ThirdPeriodPolicy, NO_WORD,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize, Serialize)]
pub struct Sources {
    pub job: Option<[usize; 2]>,
    pub home: Option<[usize; 2]>,
}

impl Sources {
    fn select(&self, role: FactRole) -> Option<[usize; 2]> {
        match role {
            FactRole::Job => self.job,
            FactRole::Home => self.home,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Reading {
    role: Option<FactRole>,
    #[serde(flatten)]
    sources: Sources,
    evidence: Value,
}

fn infer(prompt: &[u32]) -> Result<Reading> {
    let path = std::env::var_os("UOR_FACT_READER").ok_or("missing UOR_FACT_READER executable")?;
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().ok_or("reader stdin")?;
    serde_json::to_writer(&mut input, &json!({"prompt":prompt}))?;
    input.write_all(b"\n")?;
    drop(input);
    let result = child.wait_with_output()?;
    if !result.status.success() {
        return Err(format!(
            "fact reader {}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&result.stdout)?)
}

#[derive(Serialize)]
pub struct Binding {
    role: Option<FactRole>,
    span: Option<[usize; 2]>,
    status: &'static str,
    pub reply: Vec<u32>,
    pub terminal: &'static str,
    passes: Vec<Value>,
    reader: Option<Reading>,
    forms: Vec<u32>,
}

pub fn serve(
    model: &IntegerDiscreteModel,
    prompt: &[u32],
    limit: usize,
    supplied_role: Option<FactRole>,
    supplied_sources: Option<&Sources>,
) -> Result<Binding> {
    if model.artifact_sha256() != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || model.question_reader_sha256()
            != Some("9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b")
    {
        return Err("unexpected artifact or held rows".into());
    }
    if prompt.len() > model.shape().context as usize
        || prompt.iter().any(|&t| t >= model.shape().vocabulary)
    {
        return Err("prompt exceeds artifact context or vocabulary".into());
    }
    let inferred = if supplied_role.is_none() || supplied_sources.is_none() {
        Some(infer(prompt)?)
    } else {
        None
    };
    let role = supplied_role.or_else(|| inferred.as_ref()?.role);
    let sources = supplied_sources.or_else(|| inferred.as_ref().map(|r| &r.sources));
    let span = role.and_then(|r| sources?.select(r));
    let mut result = Binding {
        role,
        span,
        status: "no_role",
        reply: Vec::new(),
        terminal: "abstained",
        passes: Vec::new(),
        reader: inferred,
        forms: Vec::new(),
    };
    let Some(role) = role else { return Ok(result) };
    let Some(span) = span else {
        result.status = "missing_span";
        return Ok(result);
    };
    let held = model.question_reader().ok_or("missing D11 reader")?;
    let Some(fact) = held.asked.bind_fact(prompt, role, span) else {
        result.status = "invalid_user_span";
        return Ok(result);
    };
    result.status = "admitted";
    let form = role.form();
    result.forms.push(form);
    result.forms.extend(
        held.asked
            .form_ids(prompt)
            .into_iter()
            .filter(|&f| f != form),
    );
    // Single-role entry carries only its selected span. Compound instruction intake has no
    // second source here. Its underlying source-finish, copy, release and retry operators remain shared.
    let passes = held.asked.direct_retry_with_witness(
        &held.ladder,
        prompt,
        limit,
        &result.forms,
        CursorArm::Fact(fact),
        ThirdPeriodPolicy::SourceFinish,
        DirectRetryEvidencePolicy::Both,
        None,
        None,
        None,
        None,
        OpeningProbe::PreemitClean,
        None,
    );
    for p in passes {
        let mut steps = Vec::with_capacity(p.steps.len());
        if p.reply.len() != p.steps.len() {
            return Err("step/reply count mismatch".into());
        }
        for (i, (step, &emitted)) in p.steps.iter().zip(&p.reply).enumerate() {
            let source = (step.raw[21] != NO_WORD).then_some(step.raw[21] as usize);
            let actual = source.and_then(|addr| {
                if addr < prompt.len() {
                    prompt.get(addr)
                } else {
                    p.reply[..i].get(addr - prompt.len())
                }
            });
            if step.raw[22] != emitted
                || step.decision.index != i
                || source.is_some() && actual != Some(&emitted)
            {
                return Err("invalid physical step address or token".into());
            }
            steps.push(json!({
                "index":i,"emitted":emitted,"source":source,"form":(step.raw[2]!=NO_WORD).then_some(step.raw[2]),
                "action":step.action,"incoming_cursor":step.decision.incoming_cursor,"lookup_cursor":step.decision.lookup_cursor,
                "release_pending":step.decision.release_pending,"release_armed":step.release_armed,"raw":step.raw,
                "proposal_raw":step.proposal_raw,"stock_source":step.stock_source,"stock_token":(!step.native_exhausted).then_some(step.stock_token),
                "active_before":step.active_before,"active_after":step.active_after,"attempt_source":step.attempt_source,
            }));
        }
        result.terminal = p.terminal;
        result.reply.clone_from(&p.reply);
        result.passes.push(json!({
            "discarded":p.discarded,"empty_read":p.empty_read,"missed":p.missed,"unresolved_missed":p.unresolved_missed,
            "terminal":p.terminal,"reply":p.reply,"steps":steps,"exhaustion":p.exhaustion,
            "mismatch_retry":p.mismatch_retry,"exhaustion_retry":p.exhaustion_retry,"preemit":p.preemit,
            "miss_events":p.miss_events,"retry_policy":p.retry_policy,
        }));
    }
    Ok(result)
}
