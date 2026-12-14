//! WebAssembly serving surface for the D11 stack runtime (#1172).
//!
//! This module is the load/session/step/save/restore export set the Studio
//! worker drives. It exists only with `serving-wasm` on `wasm32`, and it owns
//! no model logic: every call forwards to the preserved engine
//! ([`crate::stack::IntegerStackModel::parse`], [`IntegerStackSession::serve_step`],
//! [`IntegerStackSession::save_state`]). Greedy selection is the engine's own: a
//! dense stack's integer argmax (first on ties), or a SpiralCore/FBS model's
//! native head (claude-231), so save → terminate →
//! restore reproduces a greedy stream byte-for-byte as long as the artifact
//! bytes are the same sealed ones.
//!
//! **The turn memory (`uor-r4.lut-stack/7`).** Units 2-3 of `turn-memory-integer` serve the
//! trunk's turn memory: the session takes where the reply begins from its caller
//! (`mark_reply_start`), keys the opening and reply tables as the item states, and moves the
//! readout point. `memory_info` reports the record, and a memory session refuses a restore until
//! its turn state is saved (it is not saved yet).
//!
//! **Session pairing without `unsafe`.** This crate is
//! `#![forbid(unsafe_code)]`, so a session (which borrows its model) cannot
//! be paired with its model in one owning struct. The serving surface
//! therefore keeps one slot per loaded model: the model is `Box::leak`'d to
//! `'static` (one allocation per loaded model, counted in
//! [`wasm_leaked_models`]) and its session lives beside it in a
//! `thread_local!` table. A module generation loads models; it does not
//! unload them (the Studio worker is itself the lifetime boundary —
//! terminate the worker, free the world).
//!
//! R2 discipline (their audit `scripts/audit_zero_matmul_wasm.py`): nothing
//! here multiplies except through the engine's own table paths. The margin
//! arithmetic is subtraction of adjacent maxima. The slot table avoids
//! `Mutex` (its lock path carries an `i32.mul`) in favor of `thread_local!`
//! interior mutability, valid in the single-threaded module. The counters
//! are plain `AtomicU64`s; the global allocator is not replaced.

#![cfg(all(target_arch = "wasm32", feature = "serving-wasm"))]

use crate::discrete_d11::IntegerDiscreteModel;
use crate::stack::{IntegerStackModel, StackError};
use core::sync::atomic::{AtomicU64, Ordering};
use std::cell::RefCell;

/// One loaded model (leaked, `'static`) plus its live session.
struct Slot {
    model: &'static IntegerStackModel,
    session: crate::stack::IntegerStackSession<'static>,
}

/// Handle-space capacity. 8 simultaneous loaded models is past any Studio
/// use (one artifact per worker today).
const MAX_SLOTS: usize = 8;

thread_local! {
    static SLOTS: RefCell<Vec<Option<Box<Slot>>>> = const { RefCell::new(Vec::new()) };
}

static LEAKED_MODELS: AtomicU64 = AtomicU64::new(0);
static ALLOC_EVENTS: AtomicU64 = AtomicU64::new(0);

fn take_error(e: StackError) -> String {
    format!("{e:?}")
}

/// One opaque call into the slot table. Every public export goes through
/// this so the `thread_local`/`RefCell` access lives in one out-of-line
/// function, and each table entry is `Option<Box<Slot>>` (pointer-sized, a
/// power of two) so indexing scales by shift rather than `i32.mul`.
#[inline(never)]
fn with_slot_mut<R>(handle: u32, f: impl FnOnce(&mut Slot) -> Result<R, String>) -> Result<R, String> {
    SLOTS.with(|t| {
        let handle = core::hint::black_box(handle);
        let mut table = t.borrow_mut();
        let i = handle as usize;
        if i >= table.len() {
            return Err(slot_lookup_miss(handle));
        }
        match &mut table[i] {
            Some(slot) => f(slot.as_mut()),
            None => Err(slot_lookup_miss(handle)),
        }
    })
}

/// Read-only variant of [`with_slot_mut`].
#[inline(never)]
fn with_slot<R>(handle: u32, f: impl FnOnce(&Slot) -> Result<R, String>) -> Result<R, String> {
    SLOTS.with(|t| {
        let handle = core::hint::black_box(handle);
        let table = t.borrow();
        let i = handle as usize;
        if i >= table.len() {
            return Err(slot_lookup_miss(handle));
        }
        match &table[i] {
            Some(slot) => f(slot.as_ref()),
            None => Err(slot_lookup_miss(handle)),
        }
    })
}

/// Load a `UORLUT01` stack artifact from bytes (the host fetches it).
/// Returns the model/session handle, or an error string.
#[inline(never)]
pub fn wasm_load_stack(artifact: &[u8]) -> Result<u32, String> {
    let model = IntegerStackModel::parse(artifact).map_err(take_error)?;
    SLOTS.with(|t| {
        let mut table = t.borrow_mut();
        if table.len() < MAX_SLOTS && table.iter().all(|s| s.is_some()) {
            table.push(None);
        }
        let Some((i, slot)) = table.iter_mut().enumerate().find(|(_, s)| s.is_none()) else {
            return Err("no free session slots".to_string());
        };
        let model_ref: &'static IntegerStackModel = Box::leak(Box::new(model));
        LEAKED_MODELS.fetch_add(1, Ordering::Relaxed);
        let session = model_ref.session();
        ALLOC_EVENTS.fetch_add(1, Ordering::Relaxed);
        *slot = Some(Box::new(Slot {
            model: model_ref,
            session,
        }));
        Ok(i as u32)
    })
}

/// The result of one step.
pub struct StepOut {
    /// The greedy next token: a dense stack's integer argmax (first on ties), or a SpiralCore/FBS
    /// model's native token, the writer's or the whole table's nearest (claude-231).
    pub next: u32,
    /// top1 − top2 of a dense stack's logits, Q16 units, adjacent-maxima subtraction only; 0 for
    /// an FBS model, whose step has no logits.
    pub margin_q16: i32,
    /// Context position after the step.
    pub position: u32,
}

/// Feed one token at the session's next position.
#[inline(never)]
pub fn wasm_step(handle: u32, token: u32) -> Result<StepOut, String> {
    with_slot_mut(handle, |slot| {
        // The session's served choice (claude-231): a dense stack's argmax, or an FBS model's
        // native token, the writer's or the whole table's nearest by its head.
        let (next, margin_q16) = slot.session.serve_step(token).map_err(take_error)?;
        Ok(StepOut {
            next,
            margin_q16,
            position: slot.session.position() as u32,
        })
    })
}

/// Feed a slice of prompt tokens in a single call, optionally marking the reply start
/// right before feeding the final token; returns the final token's `StepOut`.
#[inline(never)]
pub fn wasm_prefill_stack(
    handle: u32,
    tokens: &[u32],
    mark_reply_start_on_last: bool,
) -> Result<StepOut, String> {
    let (&last, head) = tokens
        .split_last()
        .ok_or_else(|| "cannot prefill an empty token sequence".to_string())?;
    with_slot_mut(handle, |slot| {
        for &tok in head {
            slot.session.serve_step(tok).map_err(take_error)?;
        }
        if mark_reply_start_on_last {
            slot.session.mark_reply_start();
        }
        let (next, margin_q16) = slot.session.serve_step(last).map_err(take_error)?;
        Ok(StepOut {
            next,
            margin_q16,
            position: slot.session.position() as u32,
        })
    })
}

/// Serialize the session state (position + recurrence + read caches) as an
/// integer-safe little-endian stream ([`crate::session_codec`]) — no serde,
/// no float, no division, R2-clean.
#[inline(never)]
pub fn wasm_save(handle: u32) -> Result<Vec<u8>, String> {
    with_slot_mut(handle, |slot| {
        let state = slot.session.save_state();
        Ok(crate::session_codec::encode(&state))
    })
}

/// Restore a serialized session into the same loaded model (the
/// reload-identical test: save → fresh worker → restore → byte-identical
/// greedy stream). Accepts the integer-safe codec stream only.
#[inline(never)]
pub fn wasm_restore(handle: u32, state: &[u8]) -> Result<(), String> {
    with_slot_mut(handle, |slot| {
        let parsed = crate::session_codec::decode(state)?;
        slot.session.restore_state(&parsed).map_err(take_error)
    })
}

/// The turn memory the loaded model serves (units 2-3 of `turn-memory-integer`), as a JSON
/// object: its key sizes and table counts, or `null` for a stack without one. The Studio worker
/// reports this in its capabilities and uses `present` to skip session restores, which a
/// memory session refuses.
pub fn wasm_memory_info(handle: u32) -> Result<String, String> {
    with_slot(handle, |slot| {
        let Some(record) = slot.session.turn_memory_record() else {
            return Ok("null".to_string());
        };
        let (opening, reply) = slot
            .session
            .turn_memory_table_lengths()
            .unwrap_or((0, None));
        let reply_turn = record
            .reply_turn
            .map_or_else(|| "null".to_string(), |turn| turn.to_string());
        let reply_entries = reply.map_or_else(|| "null".to_string(), |n| n.to_string());
        Ok(format!(
            "{{\"present\":true,\"k\":{},\"key_window\":{},\"reply_turn\":{},\"opening_entries\":{},\"reply_entries\":{},\"reply_key_len\":{},\"weight_exp\":{}}}",
            record.k, record.key_window, reply_turn, opening, reply_entries,
            record.reply_key_len, record.weight_exp,
        ))
    })
}

/// Mark that the turn memory's reply begins at the next token the session predicts: the token
/// stepped next is the prompt's last (its row is the opening table's row), and every later row is
/// a reply row. A model without a memory ignores it.
pub fn wasm_mark_reply_start(handle: u32) -> Result<(), String> {
    with_slot_mut(handle, |slot| {
        slot.session.mark_reply_start();
        Ok(())
    })
}

/// Clear the reply start: no row is keyed or moved.
pub fn wasm_clear_reply_start(handle: u32) -> Result<(), String> {
    with_slot_mut(handle, |slot| {
        slot.session.clear_reply_start();
        Ok(())
    })
}

/// Weights touched per token (their R3 per-token parameter-reads number).
#[inline(never)]
pub fn wasm_weights_per_token(handle: u32) -> Result<u64, String> {
    with_slot(handle, |slot| Ok(slot.model.weights_per_token()))
}

/// The cold path for a bad handle, kept out of the hot read so no format
/// machinery is inlined into it.
#[cold]
#[inline(never)]
fn slot_lookup_miss(handle: u32) -> String {
    format!("unknown session handle {handle}")
}

/// Allocation events since module init (loads only; the step loop performs
/// none — every buffer a step uses was allocated at `session()` creation).
/// Two consecutive `step` calls with an unchanged counter prove it.
pub fn wasm_alloc_events() -> u64 {
    ALLOC_EVENTS.load(Ordering::Relaxed)
}

/// Models leaked for the module lifetime (one per `wasm_load_stack`).
pub fn wasm_leaked_models() -> u64 {
    LEAKED_MODELS.load(Ordering::Relaxed)
}

// The M1 discrete artifact (`uor-r4.lut-discrete/1`) is a different runtime:
// it has no incremental session, so it is served as stateless prefix
// evaluation. It keeps its own handle space; one loaded model per worker.
//
// With no session borrowing it, a discrete model needs no `'static` lifetime:
// its slot owns it, and [`wasm_unload_discrete`] drops it so the next load
// reuses that memory (#4372). Leaking it kept ~69 MiB of linear memory per
// reload of the public M1 trunk for the life of the worker.

/// One loaded discrete model, owned by its slot.
struct DiscreteSlot {
    model: IntegerDiscreteModel,
}

thread_local! {
    static DISCRETE_SLOTS: RefCell<Vec<Option<Box<DiscreteSlot>>>> = const { RefCell::new(Vec::new()) };
}

/// One opaque call into the discrete slot table.
#[inline(never)]
fn with_discrete<R>(
    handle: u32,
    f: impl FnOnce(&DiscreteSlot) -> Result<R, String>,
) -> Result<R, String> {
    DISCRETE_SLOTS.with(|t| {
        let handle = core::hint::black_box(handle);
        let table = t.borrow();
        let i = handle as usize;
        if i >= table.len() {
            return Err(format!("unknown discrete handle {handle}"));
        }
        match &table[i] {
            Some(slot) => f(slot.as_ref()),
            None => Err(format!("unknown discrete handle {handle}")),
        }
    })
}

/// Load a `uor-r4.lut-discrete/1` M1 artifact from bytes. Returns its handle.
#[inline(never)]
pub fn wasm_load_discrete(artifact: &[u8]) -> Result<u32, String> {
    let model =
        IntegerDiscreteModel::from_bytes(artifact).map_err(|e| format!("{e:?}"))?;
    DISCRETE_SLOTS.with(|t| {
        let mut table = t.borrow_mut();
        let slot = Some(Box::new(DiscreteSlot { model }));
        if let Some((i, free)) = table.iter_mut().enumerate().find(|(_, s)| s.is_none()) {
            *free = slot;
            return Ok(i as u32);
        }
        table.push(slot);
        Ok((table.len() - 1) as u32)
    })
}

/// Drop a loaded discrete model and free its handle for reuse. The handle is
/// unknown to every discrete export afterwards; an unknown handle is an error.
#[inline(never)]
pub fn wasm_unload_discrete(handle: u32) -> Result<(), String> {
    DISCRETE_SLOTS.with(|t| {
        let handle = core::hint::black_box(handle);
        let mut table = t.borrow_mut();
        let i = handle as usize;
        match table.get_mut(i).and_then(Option::take) {
            Some(slot) => {
                drop(slot);
                Ok(())
            }
            None => Err(format!("unknown discrete handle {handle}")),
        }
    })
}

/// Evaluate a causal token prefix with a loaded discrete model. Returns JSON
/// with the top-1 and top-8 predicted next tokens (the M1 model is a
/// next-token predictor; it has no incremental session).
#[inline(never)]
pub fn wasm_discrete_predict(handle: u32, ids: &[u32]) -> Result<String, String> {
    with_discrete(handle, |slot| {
        let evaluation = slot
            .model
            .evaluate_prefix(ids)
            .map_err(|e| format!("{e:?}"))?;
        let shape = slot.model.shape();
        let out = serde_json::json!({
            "schema": "uor-r4.wasm-discrete-prediction/1",
            "artifact_sha256": slot.model.artifact_sha256(),
            "prediction": evaluation.prediction,
            "top8": evaluation.top8,
            "admitted_cells": evaluation.admitted_cells,
            "prompt_tokens": ids.len(),
            "vocabulary": shape.vocabulary,
            "context": shape.context,
            "blocks": shape.blocks,
        });
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

/// Static facts about a loaded discrete model.
#[inline(never)]
pub fn wasm_discrete_info(handle: u32) -> Result<String, String> {
    with_discrete(handle, |slot| {
        let shape = slot.model.shape();
        #[cfg_attr(not(feature = "reader-serving"), allow(unused_mut))]
        let mut out = serde_json::json!({
            "schema": "uor-r4.wasm-discrete-info/1",
            "artifact_sha256": slot.model.artifact_sha256(),
            "vocabulary": shape.vocabulary,
            "blocks": shape.blocks,
            "context": shape.context,
            "kept_cells": shape.kept_cells,
            "stages": shape.stages,
            "read_mode": shape.read_mode,
            "read_kept": shape.read_kept,
            "read_sweeps": shape.read_sweeps,
            "seed": shape.seed,
            "epoch": shape.epoch,
        });
        // SHA-256 of the carried question reader file, or null when the
        // artifact carries none.
        #[cfg(feature = "reader-serving")]
        {
            out["question_reader_sha256"] = serde_json::json!(slot.model.question_reader_sha256());
        }
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

/// Answer a prompt with the question reader a discrete artifact carries
/// (`uor-r4.lut-discrete-question-reader/1`): at most `limit` reply token
/// ids. The ids come from `IntegerDiscreteModel::question_reply`, the call
/// the `question-reader-d11` command answers through; nothing is decided
/// here. An artifact with no reader and a prompt id past the vocabulary are
/// refused.
///
/// `form_held` is the reader's own second return value
/// (`Asked::reply`): whether it read a question form in the prompt. With no
/// form held the ids are its ladder's continuation, not an answer, and a chat
/// page uses the flag to leave that continuation out. The flag does not tell a
/// statement from a question: the reader holds a form after a second told
/// turn too.
#[cfg(feature = "reader-serving")]
#[inline(never)]
pub fn wasm_discrete_reply(handle: u32, ids: &[u32], limit: u32) -> Result<String, String> {
    with_discrete(handle, |slot| {
        let (reply, form_held) = slot
            .model
            .question_reply_with_form(ids, limit as usize)
            .map_err(|e| e.to_string())?;
        let out = serde_json::json!({
            "schema": "uor-r4.wasm-discrete-reply/1",
            "artifact_sha256": slot.model.artifact_sha256(),
            "question_reader_sha256": slot.model.question_reader_sha256(),
            "prompt_tokens": ids.len(),
            "limit": limit,
            "form_held": form_held,
            "reply": reply,
        });
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

// ---------------------------------------------------------------------------
// The plain `UORBFY04` chat reply (claude-460, feature `butterfly-v4-serving`).
// One bound model per handle; `wasm_bfy4_release` frees it (the Studio swaps models).
// ---------------------------------------------------------------------------

#[cfg(feature = "butterfly-v4-serving")]
thread_local! {
    static BFY4_SLOTS: RefCell<Vec<Option<Box<crate::butterfly_v4_chat::ChatModel>>>> =
        const { RefCell::new(Vec::new()) };
}

/// Bind a `UORBFY04` checkpoint and its tokenizer, each to its SHA-256 pin.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_load(
    checkpoint: &[u8],
    checkpoint_sha256: &str,
    tokenizer: &[u8],
    tokenizer_sha256: &str,
) -> Result<u32, String> {
    let model = crate::butterfly_v4_chat::ChatModel::load(
        checkpoint,
        checkpoint_sha256,
        tokenizer,
        tokenizer_sha256,
    )?;
    BFY4_SLOTS.with(|slots| {
        let mut slots = slots.borrow_mut();
        slots.push(Some(Box::new(model)));
        Ok((slots.len() - 1) as u32)
    })
}

/// Free a bound model.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_release(handle: u32) -> Result<(), String> {
    BFY4_SLOTS.with(|slots| {
        let mut slots = slots.borrow_mut();
        match slots.get_mut(handle as usize) {
            Some(slot @ Some(_)) => {
                *slot = None;
                Ok(())
            }
            _ => Err(format!("no Butterfly V4 model at handle {handle}")),
        }
    })
}

#[cfg(feature = "butterfly-v4-serving")]
fn with_bfy4<T>(
    handle: u32,
    f: impl FnOnce(&crate::butterfly_v4_chat::ChatModel) -> Result<T, String>,
) -> Result<T, String> {
    BFY4_SLOTS.with(|slots| {
        let slots = slots.borrow();
        let chat = slots
            .get(handle as usize)
            .and_then(|slot| slot.as_deref())
            .ok_or_else(|| format!("no Butterfly V4 model at handle {handle}"))?;
        f(chat)
    })
}

/// Reply to a JSON array of alternating user/assistant turns ending in a user turn, greedy, at
/// most `cap` content tokens. Returns JSON: the prompt ids, the content ids, the stop name and
/// the reply bytes as the command line writes them.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_reply(handle: u32, messages: &[u8], cap: u32) -> Result<String, String> {
    with_bfy4(handle, |chat| {
        let prefix = chat.encode(messages)?;
        let reply = chat.reply(&prefix, cap as usize)?;
        let out = serde_json::json!({
            "schema": "uor-r4.wasm-butterfly-v4-reply/1",
            "prompt_ids": prefix,
            "ids": reply.ids,
            "stop": reply.stop.name(),
            "bytes": chat.decode(&reply.ids),
            "cap": cap,
            "checkpoint_sha256": chat.checkpoint_sha256(),
            "tokenizer_sha256": chat.tokenizer_sha256(),
        });
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

/// Encode `messages` on a Butterfly V4 handle; the batches that follow feed the prompt, then reply.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_start(handle: u32, messages: &[u8], cap: u32) -> Result<String, String> {
    with_bfy4(handle, |chat| {
        let prompt_ids = chat.start_reply(messages, cap as usize)?;
        let out = serde_json::json!({
            "schema": "uor-r4.wasm-butterfly-v4-start/1",
            "prompt_ids": prompt_ids,
            "cap": cap,
            "checkpoint_sha256": chat.checkpoint_sha256(),
            "tokenizer_sha256": chat.tokenizer_sha256(),
        });
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

/// Advance the active Butterfly V4 streamed reply by up to `max_steps` tokens.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_step_batch(handle: u32, max_steps: u32) -> Result<String, String> {
    with_bfy4(handle, |chat| {
        let batch = chat.step_reply_batch(max_steps as usize)?;
        let out = serde_json::json!({
            "ids": batch.ids,
            "bytes": batch.bytes,
            "done": batch.done,
            "stop": batch.stop.map(|s| s.name()),
        });
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })
}

/// Cancel any active Butterfly V4 streamed reply on `handle`.
#[cfg(feature = "butterfly-v4-serving")]
#[inline(never)]
pub fn wasm_bfy4_cancel(handle: u32) -> Result<(), String> {
    with_bfy4(handle, |chat| {
        chat.cancel_reply();
        Ok(())
    })
}
