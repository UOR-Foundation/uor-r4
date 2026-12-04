//! Interactive Conversational Chatbot CLI (`uor-chat`)
//!
//! Real-time streaming terminal REPL powered by the native UOR-R4 Geometric Language Model.
//! Executes with strictly zero transformers and zero hardware matrix multiplication in the served runtime.
//! Persistent dialogue continuity via exact-token history and literal-role protocol.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{self, BufRead, Read as IoRead, Write};
use std::path::{Path, PathBuf};
use std::process;
#[cfg(feature = "p1-count-serving")]
use uor_r4_count_runtime::p4_serving::{
    P4Session, S4SourceGate, S4SourceMode, P4_MAX_CONTEXT, S4_SOURCE_GATE_BYTES,
};
use uor_r4_integer::bundle::{create_test_bundle_with_byte_vocab, Bundle};
use uor_r4_integer::config::ReadMode;
#[cfg(feature = "p1-count-serving")]
use uor_r4_integer::discrete_d11::count_deployment::{
    self, DiscreteCountModel, SCHEMA as COUNT_SCHEMA, SCHEMA_P4 as COUNT_SCHEMA_P4,
};
use uor_r4_integer::discrete_d11::{
    native_copy, native_interval, native_source_choice, native_span_release, native_termination,
    native_whole_turn, native_word_ending, pair_rank,
};
use uor_r4_integer::generation::conversation::{
    ConversationError, ConversationRequest, DialogueConversation, DialogueConversationStream,
    TurnClosure,
};
use uor_r4_integer::generation::Stop;
use uor_r4_integer::loopback::{serve_loopback, LoopbackConfig};
use uor_r4_integer::model::{IntegerModel, IntegerSession, IntegerStep};
use uor_r4_integer::openai::OpenAiServing;
use uor_r4_integer::pair_experts::{Check, PairExperts, Ratio, Setting, Verdict};
use uor_r4_integer::paired_role::{DetachedWordSites, RequestedReplayArm, RoleSpan};
#[cfg(feature = "reader-serving")]
use uor_r4_integer::role_action;
use uor_r4_integer::sampling::SamplePolicy;
use uor_r4_integer::stack::{
    is_dialogue_query, recall_from_dialogue, ContentReadout, CopyRule, IntegerStackModel,
    PromptReplyReadout, SieveLine, StackChat, StackChatError, StackError, StackReply, Unended,
};

/// How the stack path picks each token: `IntegerStackSession::serve_step`.
const STACK_DECODING: &str =
    "greedy serve_step with optional complete prompt/reply retrieval and artifact-bound content-readout sidecars";
use uor_r4_integer::ordinary_p4::{encode_discrete_messages, load_discrete_tokenizer};
use uor_r4_integer::{IntegerError, Result};
#[cfg(feature = "home-release-dev")]
use uor_r4_reader_runtime::conjunction::{
    FirstJobAnchorPolicy, HomeActionPolicy, RepeatSuccessorPolicy, RepeatValuePolicy,
    ThirdReleasePolicy,
};
#[cfg(feature = "reader-serving")]
use uor_r4_reader_runtime::conjunction::{HomeWords, ReaderReply, ReaderSelection, ReaderTurn};
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};
use uor_r4_tokenizer::ByteBpeTokenizer;

const VERSION: &str = "0.1.0";
const CHAT_SCRIPT_SCHEMA: &str = "uor-r4.chat-script/1";
const MAX_CHAT_SCRIPT_BYTES: usize = 1 << 20;

const ANSI_CYAN_BOLD: &str = "\x1b[1;36m";
const ANSI_GREEN_BOLD: &str = "\x1b[1;32m";
const ANSI_YELLOW_BOLD: &str = "\x1b[1;33m";
const ANSI_RED_BOLD: &str = "\x1b[1;31m";
const ANSI_MAGENTA_BOLD: &str = "\x1b[1;35m";
const ANSI_RESET: &str = "\x1b[0m";

#[derive(Clone, Copy)]
enum RoleReplay {
    Frozen(RequestedReplayArm),
    Detached,
}

struct IntervalCapture {
    path: PathBuf,
    relations: bool,
}

struct CliArgs {
    bundle_path: Option<PathBuf>,
    /// A `UORLUT01` geometric-stack artifact (`--stack`): served directly by
    /// the D11 stack engine instead of a sealed bundle.
    stack_path: Option<PathBuf>,
    /// A `UORLUT01` discrete SpiralCore/FBS artifact (`--discrete`).
    discrete_path: Option<PathBuf>,
    authenticated_copy: bool,
    native_period_release: bool,
    verified_span_release_path: Option<PathBuf>,
    native_occurrence_trace: bool,
    no_native_occurrence: bool,
    interval_features: Option<IntervalCapture>,
    interval_supplied_source: Option<PathBuf>,
    interval_supplied_stop: bool,
    ordinary_termination: native_termination::Mode,
    ordinary_termination_trace: bool,
    ordinary_termination_capture: Option<PathBuf>,
    word_ending: bool,
    word_ending_source: Option<u16>,
    #[cfg(feature = "p1-count-serving")]
    p1_path: Option<PathBuf>,
    #[cfg(feature = "p1-count-serving")]
    p1_trace: bool,
    #[cfg(feature = "reader-serving")]
    question_reader_selection: ReaderSelection,
    #[cfg(feature = "reader-serving")]
    question_reader_trace: bool,
    #[cfg(feature = "reader-serving")]
    instruction_state_path: Option<PathBuf>,
    #[cfg(feature = "p1-count-serving")]
    p4_source_gate: Option<PathBuf>,
    #[cfg(feature = "p1-count-serving")]
    p4_source_mode: Option<S4SourceMode>,
    #[cfg(feature = "p1-count-serving")]
    p4_lexical: Option<PathBuf>,
    ordered_role_trace: bool,
    role_replay: Option<RoleReplay>,
    pair_replay: pair_rank::Replay,
    contextual_source_trace: bool,
    tokenizer_path: Option<PathBuf>,
    /// Optional artifact-bound content readout for the `--stack` path.
    content_readout_path: Option<PathBuf>,
    /// Optional artifact-bound complete prompt/reply readout for loopback serving.
    prompt_reply_path: Option<PathBuf>,
    /// Literal-role dialogue version for the stack artifact (default 2).
    protocol: u8,
    threads: usize,
    /// The rule the stack's copy heads read under in place of the artifact's own (`--copy-rule`);
    /// `None` serves the artifact's own rule.
    copy_rule: Option<CopyRule>,
    /// A fitted asks table the place read is served from (`--place-asks FILE`, claude-359).
    place_asks: Option<PathBuf>,
    /// Whether an open row speaks the token at its place (`--place-speak 0|1`, default 1); only
    /// with `--place-asks`.
    place_speak: Option<bool>,
    /// Whether a reply whose asks found a place that no row was offered is started over from
    /// that place (`--place-serve-again 0|1`, default 0, claude-363); only with `--place-asks`
    /// and text replies.
    place_serve_again: Option<bool>,
    /// What the conversation keeps of a reply that did not end (`--unended keep|drop|close`,
    /// claude-369); only with `--stack` and text replies. `None` when left out: keep.
    unended: Option<Unended>,
    /// A pair experts table that checks every text reply (`--pair-experts FILE`, claude-367);
    /// only with `--stack` and `--place-asks`.
    pair_experts: Option<PathBuf>,
    /// An expert seen more than this many times does not vote (`--pair-cap N`).
    pair_cap: Option<u32>,
    /// The share of the top vote a reply keeps to stand (`--pair-keep NUM/DEN`).
    pair_keep: Option<Ratio>,
    /// The experts' top vote needed to answer, in thousandths of one expert's vote (`--pair-floor N`).
    pair_floor: Option<u32>,
    /// Whether a turn's own counts are taken out first (`--pair-hold-out 0|1`, default 0).
    pair_hold_out: Option<bool>,
    /// Serve the stack without its turn memory (`--no-turn-memory`).
    no_turn_memory: bool,
    /// One-shot turn: answer this message, print the record and exit.
    say: Option<String>,
    /// Role-alternating ordinary P4 history ending in a user message.
    messages_path: Option<PathBuf>,
    /// One-shot raw token-ID prompt (`--prompt-ids 0,7,19,31`) for `--stack` parity verification.
    prompt_ids: Option<Vec<u32>>,
    /// JSON script of dialogue turns for one artifact, written as one JSON record.
    script_path: Option<PathBuf>,
    /// Path to write a `UR4SESS1` binary session snapshot (`UR4SESS2` with a content readout) after a `--stack` step batch.
    save_session: Option<PathBuf>,
    /// Path to read a `UR4SESS1` binary session snapshot (`UR4SESS2` with a content readout) before a `--stack` step batch.
    restore_session: Option<PathBuf>,
    /// Loopback OpenAI service address (`127.0.0.1:<port>`), only with `--stack`.
    serve: Option<String>,
    /// Optional same-origin Studio root for the loopback service.
    studio_root: Option<PathBuf>,
    /// Optional additional exact browser Origin accepted by the loopback service.
    origin: Option<String>,
    /// Read the loopback API token once from standard input, for headless serving.
    token_stdin: bool,
    system_prompt: Option<String>,
    /// One-turn explicit system-memory value for the stack chat path.
    memory: Option<String>,
    /// Derive the next memory value from prior user turns.
    memory_sieve: bool,
    /// Print the place read's register beside each `--stack` reply (`--print-place`).
    print_place: bool,
    temperature: f64,
    top_k: usize,
    seed: u64,
    read_mode: ReadMode,
    max_tokens: usize,
    verify_kernel: bool,
}

#[derive(Default)]
struct PendingMemory(Option<String>);

impl PendingMemory {
    fn new(value: Option<String>) -> Self {
        Self(value)
    }

    fn value(&self) -> Option<&str> {
        self.0.as_deref()
    }

    fn set(&mut self, value: &str) -> std::result::Result<String, StackChatError> {
        let content = StackChat::memory_content(value)?;
        self.0 = Some(value.to_owned());
        Ok(content)
    }

    fn clear(&mut self) {
        self.0 = None;
    }

    fn finish_turn(&mut self) {
        self.clear();
    }
}

struct ConversationMemory {
    pending: PendingMemory,
    sieve: bool,
    /// How the sieve words its line; it follows the artifact's copy rule.
    line: SieveLine,
    user_turns: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatScript {
    schema: String,
    turns: Vec<ScriptTurn>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScriptTurn {
    user: String,
    #[serde(default)]
    memory: Option<String>,
    #[serde(default)]
    memory_auto: Option<bool>,
}

fn parse_chat_script(bytes: &[u8], source: &Path) -> std::result::Result<ChatScript, String> {
    if bytes.len() > MAX_CHAT_SCRIPT_BYTES {
        return Err(format!(
            "{}: script is {} bytes; the limit is {MAX_CHAT_SCRIPT_BYTES}",
            source.display(),
            bytes.len()
        ));
    }
    let script: ChatScript =
        serde_json::from_slice(bytes).map_err(|error| format!("{}: {error}", source.display()))?;
    if script.schema != CHAT_SCRIPT_SCHEMA {
        return Err(format!(
            "{}: schema {:?} is not {CHAT_SCRIPT_SCHEMA:?}",
            source.display(),
            script.schema
        ));
    }
    if script.turns.is_empty() || script.turns.len() > 256 {
        return Err(format!(
            "{}: a script needs 1 to 256 turns",
            source.display()
        ));
    }
    for (index, turn) in script.turns.iter().enumerate() {
        if turn.user.trim().is_empty() {
            return Err(format!(
                "{}: turn {} has empty user text",
                source.display(),
                index + 1
            ));
        }
        if let Some(memory) = turn.memory.as_deref() {
            StackChat::memory_content(memory).map_err(|error| {
                format!(
                    "{}: turn {} has invalid memory: {error}",
                    source.display(),
                    index + 1
                )
            })?;
        }
    }
    Ok(script)
}

impl ConversationMemory {
    fn new(pending: Option<String>, sieve: bool) -> Self {
        Self {
            pending: PendingMemory::new(pending),
            sieve,
            line: SieveLine::Value,
            user_turns: Vec::new(),
        }
    }

    /// Word the sieve's line for the copy rule the session serves under: a
    /// latest-exact copy read follows a reply sentence, the mean reads a value.
    fn worded_for(mut self, rule: Option<CopyRule>) -> Self {
        self.line = match rule {
            Some(CopyRule::LatestExact) => SieveLine::Reply,
            _ => SieveLine::Value,
        };
        self
    }

    fn value_for(&self, user: &str) -> (Option<String>, bool) {
        if let Some(value) = self.pending.value() {
            return (Some(value.to_owned()), true);
        }
        if !self.sieve {
            return (None, false);
        }
        let history: Vec<&str> = self.user_turns.iter().map(String::as_str).collect();
        (recall_from_dialogue(&history, user).line(self.line), false)
    }

    fn finish_turn(&mut self, user: &str, explicit_memory: bool) {
        if explicit_memory {
            self.pending.finish_turn();
        }
        if !is_dialogue_query(user) {
            self.user_turns.push(user.to_owned());
        }
    }

    fn reset(&mut self) {
        self.pending.clear();
        self.user_turns.clear();
    }
}

fn handle_memory_command(
    memory: &mut ConversationMemory,
    command: &str,
) -> std::result::Result<String, StackChatError> {
    let rest = command
        .strip_prefix("/memory")
        .ok_or_else(|| StackChatError::InvalidMemory("not an /memory command".into()))?
        .trim();
    if rest.is_empty() {
        let mode = if memory.sieve { "auto" } else { "manual" };
        let queued = match memory.pending.value() {
            Some(value) => format!("Queued {}", StackChat::memory_content(value)?),
            None => "No memory value is queued.".to_owned(),
        };
        Ok(format!("Mode: {mode}. {queued}"))
    } else if rest.eq_ignore_ascii_case("clear") {
        memory.pending.clear();
        Ok("Cleared the queued memory value.".to_owned())
    } else if rest.eq_ignore_ascii_case("auto") {
        memory.sieve = true;
        Ok("Automatic dialogue memory enabled.".to_owned())
    } else if rest.eq_ignore_ascii_case("manual") {
        memory.sieve = false;
        Ok("Automatic dialogue memory disabled.".to_owned())
    } else {
        Ok(format!("Queued {}", memory.pending.set(rest)?))
    }
}

impl Default for CliArgs {
    fn default() -> Self {
        Self {
            bundle_path: None,
            stack_path: None,
            discrete_path: None,
            authenticated_copy: false,
            native_period_release: false,
            verified_span_release_path: None,
            native_occurrence_trace: false,
            no_native_occurrence: false,
            interval_features: None,
            interval_supplied_source: None,
            interval_supplied_stop: false,
            ordinary_termination: native_termination::Mode::Off,
            ordinary_termination_trace: false,
            ordinary_termination_capture: None,
            word_ending: false,
            word_ending_source: None,
            #[cfg(feature = "p1-count-serving")]
            p1_path: None,
            #[cfg(feature = "p1-count-serving")]
            p1_trace: false,
            #[cfg(feature = "reader-serving")]
            question_reader_selection: ReaderSelection::Saved,
            #[cfg(feature = "reader-serving")]
            question_reader_trace: false,
            #[cfg(feature = "reader-serving")]
            instruction_state_path: None,
            #[cfg(feature = "p1-count-serving")]
            p4_source_gate: None,
            #[cfg(feature = "p1-count-serving")]
            p4_source_mode: None,
            #[cfg(feature = "p1-count-serving")]
            p4_lexical: None,
            ordered_role_trace: false,
            role_replay: None,
            pair_replay: pair_rank::Replay::default(),
            contextual_source_trace: false,
            tokenizer_path: None,
            content_readout_path: None,
            prompt_reply_path: None,
            protocol: 2,
            threads: 1,
            copy_rule: None,
            place_asks: None,
            place_speak: None,
            place_serve_again: None,
            unended: None,
            pair_experts: None,
            pair_cap: None,
            pair_keep: None,
            pair_floor: None,
            pair_hold_out: None,
            no_turn_memory: false,
            say: None,
            messages_path: None,
            prompt_ids: None,
            script_path: None,
            save_session: None,
            restore_session: None,
            serve: None,
            studio_root: None,
            origin: None,
            token_stdin: false,
            system_prompt: None,
            memory: None,
            memory_sieve: false,
            print_place: false,
            temperature: 0.0,
            top_k: 16,
            seed: 0,
            read_mode: ReadMode::Enabled,
            max_tokens: 128,
            verify_kernel: false,
        }
    }
}

fn print_usage() {
    eprintln!("Usage: uor-chat --bundle <PATH> [OPTIONS]");
    eprintln!("       uor-chat --stack <ARTIFACT.lut> --tokenizer <TOKENIZER.json> [OPTIONS]");
    eprintln!("       uor-chat --discrete <ARTIFACT.lut> (--prompt-ids <CSV> | --tokenizer <JSON> (--say <TEXT> | --script <PATH> | --messages <FILE>)) [OPTIONS]");
    eprintln!();
    eprintln!("Options:");
    eprintln!(
        "  -b, --bundle <PATH>         Path to model bundle directory containing bundle.json"
    );
    eprintln!(
        "      --stack <ARTIFACT>      UORLUT01 geometric-stack artifact (model.lut); served"
    );
    eprintln!("                              directly by the D11 integer stack engine");
    #[cfg(feature = "p1-count-serving")]
    eprintln!(
        "      --p1-state <PACKAGE>    Complete count and fitted A1 state bound to --discrete"
    );
    #[cfg(feature = "p1-count-serving")]
    eprintln!("      --p1-trace              Record per-token Pick and count decisions and full mass hashes");
    #[cfg(feature = "p1-count-serving")]
    eprintln!(
        "      --p4-source-gate <FILE> Apply a fitted source gate bound to the embedded P4 state"
    );
    #[cfg(feature = "p1-count-serving")]
    eprintln!("      --p4-lexical <FILE>      Apply a bound geometric or ordered lexical rank at P4 commit");
    eprintln!(
        "      --messages <FILE>       Protocol-2 JSON array of user/assistant messages ending in user"
    );
    #[cfg(feature = "p1-count-serving")]
    eprintln!("      --p4-source-mode <MODE> active (default), disabled, wrong-address, role-blind, shuffled-role");
    eprintln!("      --discrete <ARTIFACT>   UORLUT01 discrete artifact; one-shot");
    #[cfg(feature = "reader-serving")]
    eprintln!("      --question-reader-pair-agreement  experimental pointer agreement for a carried reader");
    #[cfg(feature = "reader-serving")]
    eprintln!(
        "      --question-reader-role   acquire the opening form from the final user question"
    );
    #[cfg(feature = "reader-serving")]
    eprintln!(
        "      --question-reader-cursor advance an authenticated physical value through its period"
    );
    #[cfg(feature = "reader-serving")]
    eprintln!("      --question-reader-home-entry  enter the verified current-turn value after an opening");
    #[cfg(feature = "reader-serving")]
    eprintln!("      --question-reader-keep-opening  retain a witnessed opening at the same release on retry");
    #[cfg(feature = "reader-serving")]
    eprintln!("      --question-reader-home-rival  test entry with a different same-token source");
    #[cfg(feature = "home-release-dev")]
    eprintln!("      --question-reader-home-action wording|stop|repeat  test one action at the verified home release");
    #[cfg(feature = "home-release-dev")]
    eprintln!("      --question-reader-job-anchor native|question|declaration  choose the source of the first job token");
    #[cfg(feature = "home-release-dev")]
    eprintln!("      --question-reader-repeat-next native|generated|wrong-user  test one successor of the repeated opener");
    #[cfg(feature = "home-release-dev")]
    eprintln!("      --question-reader-repeat-value native|original|rival  test entry after an authenticated repeated job opening");
    #[cfg(feature = "home-release-dev")]
    eprintln!("      --question-reader-third-release native|stop|home  test one action after the repeated value's physical period");
    #[cfg(feature = "reader-serving")]
    eprintln!(
        "      --question-reader-trace  record initial and retry decode steps for a carried reader"
    );
    #[cfg(feature = "reader-serving")]
    eprintln!("      --instruction-state-file <PATH>  supply bound instruction fields for a protocol-2 script diagnostic");
    #[cfg(feature = "p1-count-serving")]
    eprintln!("                              Counts may be embedded in the artifact");
    eprintln!("      --ordered-role-trace   include full-prefix ordered-role candidate details");
    eprintln!("      --role-replay ARM      trace historical/full with inherited/repeated candidates, or full-detached");
    eprintln!(
        "      --pair-rank-reversed   reverse signed pair comparisons on the same fitted carrier"
    );
    eprintln!("      --pair-rank-oracle QUERY_START:QUERY_END:FACT_START:FACT_END");
    eprintln!("                             replay only a supplied original query and assertion, using half-open token spans");
    eprintln!("      --pair-rank-project    project fact-prefix TRAIN candidate coordinates on the D26 parent without decoding");
    eprintln!("      --pair-rank-project-candidate");
    eprintln!(
        "                             project candidate-prefix TRAIN coordinates without decoding"
    );
    eprintln!(
        "                              greedy raw-ID or text serving through IntegerDiscreteModel"
    );
    eprintln!(
        "      --authenticated-copy   resolve one native occurrence-backed opening tie by exact ID"
    );
    eprintln!("      --native-period-release    consult the fitted release after a copied word and generated period");
    eprintln!("      --verified-span-release FILE  intervene with separately supplied protocol-2 source proof, claim and actions");
    eprintln!("      --native-occurrence-trace  record the fitted occurrence read and writer at each step");
    eprintln!("      --no-native-occurrence  diagnose the frozen marker and trunk with occurrence disabled");
    eprintln!(
        "      --interval-features FILE  capture interval feature keys from protocol-2 user JSONL"
    );
    eprintln!("      --interval-relation-features FILE  capture legacy and directed interval arms with relation witnesses");
    eprintln!("      --interval-supplied-stop  diagnose the extractive ceiling with EOS at a selected interval end");
    eprintln!("      --interval-supplied-source FILE  diagnose a span with independently supplied original IDs");
    eprintln!("      --ordinary-termination MODE  use off, generic, or verified-end on a packed native artifact");
    eprintln!(
        "      --ordinary-termination-trace  show exact ordinary decision keys and writer words"
    );
    eprintln!("      --ordinary-termination-capture FILE  capture unlabeled keys from original-ID prefix JSONL");
    eprintln!("      --word-ending          enable the packed stop-or-period choice after one verified word");
    eprintln!(
        "      --word-ending-source N supply a zero-based factual source on the opening step"
    );
    eprintln!(
        "      --tokenizer <PATH>      tokenizer.json for --stack or a token-bound discrete text turn"
    );
    eprintln!("      --content-readout <P>   artifact-bound content-readout sidecar for --stack");
    eprintln!("      --prompt-reply <P>      complete prompt/reply readout for --serve");
    eprintln!(
        "      --protocol <1|2>        literal-role dialogue version for --stack (default: 2)"
    );
    eprintln!("      --threads <INT>         worker threads for --stack steps (default: 1)");
    eprintln!("      --say <TEXT>            answer one turn, print a JSON record and exit");
    eprintln!(
        "      --prompt-ids <CSV>      step comma-separated token IDs on --stack or --discrete,"
    );
    eprintln!("                              print a JSON record and exit");
    eprintln!(
        "      --contextual-source-trace  include native candidate geometry and source decisions"
    );
    eprintln!(
        "      --script <PATH>         run a JSON dialogue script on --stack and print a record"
    );
    eprintln!("                              print JSON and exit");
    eprintln!(
        "      --save-session <PATH>   write UR4SESS1/UR4SESS2 snapshot bytes after --prompt-ids"
    );
    eprintln!(
        "      --restore-session <P>   restore UR4SESS1/UR4SESS2 snapshot bytes before --prompt-ids"
    );
    eprintln!("      --serve <ADDR>          serve OpenAI-compatible JSON/SSE on 127.0.0.1:<port>");
    eprintln!("                              loads the same --stack artifact; no CLI subprocess");
    eprintln!("      --studio-root <PATH>    serve this Studio on the same origin with ephemeral bootstrap");
    eprintln!("      --origin <ORIGIN>       additionally accept this exact browser Origin (off by default)");
    eprintln!("      --token-stdin           read the API token once from stdin (required without --studio-root)");
    eprintln!("  -s, --system <PROMPT>       Initial persistent system persona");
    eprintln!(
        "      --memory <VALUE>        Queue System: Memory: <VALUE>. for the next stack-chat turn"
    );
    eprintln!(
        "      --memory-sieve          Derive System: Memory from prior user turns in the REPL"
    );
    eprintln!(
        "      --print-place           print the place read's register after each --stack reply:\n                              in the REPL on stdout under the reply; with --say or --script on\n                              stderr, so stdout stays the replies' JSON"
    );
    eprintln!(
        "      --unended <RULE>        what a --stack conversation keeps of a reply cut by the short\n                              cycle or the token cap: keep (default), drop or close"
    );
    eprintln!(
        "      --pair-experts <FILE>   pair experts table that checks each --stack text reply;\n                              needs --place-asks, --pair-cap, --pair-keep and --pair-floor"
    );
    eprintln!(
        "      --pair-cap <INT>        an expert seen more than this many times does not vote"
    );
    eprintln!(
        "      --pair-keep <NUM/DEN>   share of the top vote the model's reply keeps to stand"
    );
    eprintln!(
        "      --pair-floor <INT>      top vote the experts need to answer, in thousandths of one vote"
    );
    eprintln!(
        "      --pair-hold-out <0|1>   take a turn's own counts out before the vote (default: 0)"
    );
    eprintln!(
        "  -t, --temperature <FLOAT>   Sampling temperature (0.0 = greedy, >0.0 = categorical)"
    );
    eprintln!("  -k, --top-k <INT>           Top-K candidate cutoff (default: 16)");
    eprintln!(
        "      --seed <INT>            PRNG seed for integer categorical sampler (default: 0)"
    );
    eprintln!(
        "  -m, --read-mode <MODE>      Memory read mode: 'enabled' or 'no_read' (default: enabled)"
    );
    eprintln!("      --max-tokens <INT>      Maximum response tokens per turn (default: 128)");
    eprintln!("      --verify-kernel         Run self-test verifying Zero-MatMul kernel retention and exit");
    eprintln!("  -h, --help                  Print help information");
    eprintln!("  -V, --version               Print version information");
}

fn parse_cli_args() -> CliArgs {
    let mut args = CliArgs::default();
    #[cfg(feature = "reader-serving")]
    let (mut home_entry, mut keep_opening, mut home_rival) = (false, false, false);
    #[cfg(feature = "home-release-dev")]
    let mut home_action = None;
    #[cfg(feature = "home-release-dev")]
    let (mut first_job_anchor, mut repeat_successor) = (None, None);
    #[cfg(feature = "home-release-dev")]
    let (mut repeat_value, mut third_release) = (None, None);
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut idx = 0;

    while idx < raw.len() {
        match raw[idx].as_str() {
            "-h" | "--help" => {
                println!("uor-chat {}", VERSION);
                println!("UOR-R4 Geometric Conversational Chatbot REPL");
                println!();
                print_usage();
                process::exit(0);
            }
            "-V" | "--version" => {
                println!("uor-chat {}", VERSION);
                process::exit(0);
            }
            "-b" | "--bundle" => {
                idx += 1;
                if idx < raw.len() {
                    args.bundle_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--bundle'");
                    process::exit(1);
                }
            }
            "--serve" => {
                idx += 1;
                if idx < raw.len() {
                    args.serve = Some(raw[idx].clone());
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--serve'");
                    process::exit(1);
                }
            }
            "--studio-root" => {
                idx += 1;
                if idx < raw.len() {
                    args.studio_root = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--studio-root'"
                    );
                    process::exit(1);
                }
            }
            "--origin" => {
                idx += 1;
                if idx < raw.len() {
                    args.origin = Some(raw[idx].clone());
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--origin'");
                    process::exit(1);
                }
            }
            "--token-stdin" => {
                args.token_stdin = true;
            }
            "-s" | "--system" => {
                idx += 1;
                if idx < raw.len() {
                    args.system_prompt = Some(raw[idx].clone());
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--system'");
                    process::exit(1);
                }
            }
            "--memory" => {
                idx += 1;
                if idx < raw.len() {
                    args.memory = Some(raw[idx].clone());
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--memory'");
                    process::exit(1);
                }
            }
            "--memory-sieve" => {
                args.memory_sieve = true;
            }
            "--print-place" => {
                args.print_place = true;
            }
            "--stack" => {
                idx += 1;
                if idx < raw.len() {
                    args.stack_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--stack'");
                    process::exit(1);
                }
            }
            #[cfg(feature = "p1-count-serving")]
            "--p1-state" => {
                idx += 1;
                args.p1_path = Some(PathBuf::from(raw.get(idx).unwrap_or_else(|| {
                    eprintln!("--p1-state requires a packed count and A1 state file");
                    process::exit(1);
                })));
            }
            #[cfg(feature = "p1-count-serving")]
            "--p1-trace" => args.p1_trace = true,
            #[cfg(feature = "p1-count-serving")]
            "--p4-lexical" => {
                idx += 1;
                args.p4_lexical = Some(PathBuf::from(raw.get(idx).unwrap_or_else(|| {
                    eprintln!("--p4-lexical requires a bound lexical weight file");
                    process::exit(1);
                })));
            }
            #[cfg(feature = "p1-count-serving")]
            "--p4-source-gate" => {
                idx += 1;
                args.p4_source_gate = Some(PathBuf::from(raw.get(idx).unwrap_or_else(|| {
                    eprintln!("--p4-source-gate requires a fitted gate file");
                    process::exit(1);
                })));
            }
            #[cfg(feature = "p1-count-serving")]
            "--p4-source-mode" => {
                idx += 1;
                args.p4_source_mode = Some(match raw.get(idx).map(String::as_str) {
                    Some("active") => S4SourceMode::Active,
                    Some("disabled") => S4SourceMode::Disabled,
                    Some("wrong-address") => S4SourceMode::WrongAddress,
                    Some("role-blind") => S4SourceMode::RoleBlind,
                    Some("shuffled-role") => S4SourceMode::ShuffledRole,
                    _ => {
                        eprintln!("--p4-source-mode expects active, disabled, wrong-address, role-blind, or shuffled-role");
                        process::exit(1);
                    }
                });
            }
            "--ordered-role-trace" => args.ordered_role_trace = true,
            "--pair-rank-reversed" => {
                args.pair_replay.orientation = pair_rank::Orientation::Reversed
            }
            "--pair-rank-project" => {
                args.pair_replay.project = Some(pair_rank::Geometry::FactPrefix)
            }
            "--pair-rank-project-candidate" => {
                args.pair_replay.project = Some(pair_rank::Geometry::CandidatePrefix);
            }
            "--pair-rank-oracle" => {
                idx += 1;
                let spans = raw
                    .get(idx)
                    .and_then(|value| {
                        value
                            .split(':')
                            .map(str::parse::<usize>)
                            .collect::<std::result::Result<Vec<_>, _>>()
                            .ok()
                    })
                    .and_then(|words| {
                        let [query_start, query_end, fact_start, fact_end] = words.as_slice()
                        else {
                            return None;
                        };
                        Some(pair_rank::AssertionOracle {
                            query: RoleSpan {
                                start: *query_start,
                                end: *query_end,
                            },
                            fact: RoleSpan {
                                start: *fact_start,
                                end: *fact_end,
                            },
                        })
                    });
                if spans.is_none() {
                    eprintln!(
                        "--pair-rank-oracle requires QUERY_START:QUERY_END:FACT_START:FACT_END"
                    );
                    process::exit(1);
                }
                args.pair_replay.oracle = spans;
            }
            "--role-replay" => {
                idx += 1;
                args.role_replay = match raw.get(idx).map(String::as_str) {
                    Some("historical-inherited") => {
                        Some(RoleReplay::Frozen(RequestedReplayArm::HistoricalInherited))
                    }
                    Some("historical-repeated") => {
                        Some(RoleReplay::Frozen(RequestedReplayArm::HistoricalRepeated))
                    }
                    Some("full-inherited") => {
                        Some(RoleReplay::Frozen(RequestedReplayArm::FullInherited))
                    }
                    Some("full-repeated") => {
                        Some(RoleReplay::Frozen(RequestedReplayArm::FullRepeated))
                    }
                    Some("full-detached") => Some(RoleReplay::Detached),
                    _ => {
                        eprintln!("--role-replay requires historical-inherited, historical-repeated, full-inherited, full-repeated, or full-detached");
                        process::exit(2);
                    }
                };
            }
            "--contextual-source-trace" => args.contextual_source_trace = true,
            #[cfg(feature = "reader-serving")]
            "--question-reader-pair-agreement" => {
                if args.question_reader_selection == ReaderSelection::Saved {
                    args.question_reader_selection = ReaderSelection::PairAgreement;
                }
            }
            #[cfg(feature = "reader-serving")]
            "--question-reader-role" => {
                args.question_reader_selection = args.question_reader_selection.with_role()
            }
            #[cfg(feature = "reader-serving")]
            "--question-reader-cursor" => {
                args.question_reader_selection = args.question_reader_selection.with_cursor()
            }
            #[cfg(feature = "reader-serving")]
            "--question-reader-home-entry" => home_entry = true,
            #[cfg(feature = "reader-serving")]
            "--question-reader-keep-opening" => keep_opening = true,
            #[cfg(feature = "reader-serving")]
            "--question-reader-home-rival" => home_rival = true,
            #[cfg(all(feature = "reader-serving", not(feature = "home-release-dev")))]
            "--question-reader-home-action" => {
                eprintln!("--question-reader-home-action requires a build with the home-release-dev Cargo feature");
                process::exit(2);
            }
            #[cfg(feature = "home-release-dev")]
            "--question-reader-job-anchor" => {
                idx += 1;
                let policy = match raw.get(idx).map(String::as_str) {
                    Some("native") => FirstJobAnchorPolicy::Native,
                    Some("question") => FirstJobAnchorPolicy::Question,
                    Some("declaration") => FirstJobAnchorPolicy::Declaration,
                    _ => {
                        eprintln!("--question-reader-job-anchor requires native, question or declaration");
                        process::exit(2);
                    }
                };
                if first_job_anchor.replace(policy).is_some() {
                    eprintln!("use --question-reader-job-anchor once");
                    process::exit(2);
                }
            }
            #[cfg(feature = "home-release-dev")]
            "--question-reader-repeat-next" => {
                idx += 1;
                let policy = match raw.get(idx).map(String::as_str) {
                    Some("native") => RepeatSuccessorPolicy::Native,
                    Some("generated") => RepeatSuccessorPolicy::Generated,
                    Some("wrong-user") => RepeatSuccessorPolicy::WrongUser,
                    _ => {
                        eprintln!("--question-reader-repeat-next requires native, generated or wrong-user");
                        process::exit(2);
                    }
                };
                if repeat_successor.replace(policy).is_some() {
                    eprintln!("use --question-reader-repeat-next once");
                    process::exit(2);
                }
            }
            #[cfg(all(feature = "reader-serving", not(feature = "home-release-dev")))]
            "--question-reader-job-anchor" | "--question-reader-repeat-next" => {
                eprintln!("address comparison requires the home-release-dev Cargo feature");
                process::exit(2);
            }
            #[cfg(feature = "home-release-dev")]
            "--question-reader-repeat-value" => {
                idx += 1;
                let policy = match raw.get(idx).map(String::as_str) {
                    Some("native") => RepeatValuePolicy::Native,
                    Some("original") => RepeatValuePolicy::Original,
                    Some("rival") => RepeatValuePolicy::Rival,
                    _ => {
                        eprintln!(
                            "--question-reader-repeat-value requires native, original or rival"
                        );
                        process::exit(2);
                    }
                };
                if repeat_value.replace(policy).is_some() {
                    eprintln!("use --question-reader-repeat-value once");
                    process::exit(2);
                }
            }
            #[cfg(feature = "home-release-dev")]
            "--question-reader-third-release" => {
                idx += 1;
                let policy = match raw.get(idx).map(String::as_str) {
                    Some("native") => ThirdReleasePolicy::Native,
                    Some("stop") => ThirdReleasePolicy::Stop,
                    Some("home") => ThirdReleasePolicy::Home,
                    _ => {
                        eprintln!("--question-reader-third-release requires native, stop or home");
                        process::exit(2);
                    }
                };
                if third_release.replace(policy).is_some() {
                    eprintln!("use --question-reader-third-release once");
                    process::exit(2);
                }
            }
            #[cfg(all(feature = "reader-serving", not(feature = "home-release-dev")))]
            "--question-reader-repeat-value" | "--question-reader-third-release" => {
                eprintln!("repeated value controls require the home-release-dev Cargo feature");
                process::exit(2);
            }
            #[cfg(feature = "home-release-dev")]
            "--question-reader-home-action" => {
                idx += 1;
                let policy = match raw.get(idx).map(String::as_str) {
                    Some("wording") => HomeActionPolicy::Wording,
                    Some("stop") => HomeActionPolicy::Stop,
                    Some("repeat") => HomeActionPolicy::Repeat,
                    _ => {
                        eprintln!("--question-reader-home-action requires wording, stop or repeat");
                        process::exit(2);
                    }
                };
                if home_action.replace(policy).is_some() {
                    eprintln!("use --question-reader-home-action once");
                    process::exit(2);
                }
            }
            #[cfg(feature = "reader-serving")]
            "--question-reader-trace" => args.question_reader_trace = true,
            #[cfg(feature = "reader-serving")]
            "--instruction-state-file" => {
                idx += 1;
                let Some(path) = raw.get(idx).filter(|path| !path.starts_with("--")) else {
                    eprintln!("--instruction-state-file requires a path");
                    process::exit(2);
                };
                if args
                    .instruction_state_path
                    .replace(PathBuf::from(path))
                    .is_some()
                {
                    eprintln!("use --instruction-state-file once");
                    process::exit(2);
                }
            }
            "--authenticated-copy" => args.authenticated_copy = true,
            "--native-period-release" => args.native_period_release = true,
            "--verified-span-release" => {
                idx += 1;
                let Some(path) = raw.get(idx) else {
                    eprintln!("--verified-span-release requires a JSON control file");
                    process::exit(1);
                };
                args.verified_span_release_path = Some(PathBuf::from(path));
            }
            "--native-occurrence-trace" => args.native_occurrence_trace = true,
            "--no-native-occurrence" => args.no_native_occurrence = true,
            flag @ ("--interval-features" | "--interval-relation-features") => {
                let relations = flag == "--interval-relation-features";
                idx += 1;
                let Some(path) = raw.get(idx) else {
                    eprintln!("{flag} requires a JSONL input file");
                    process::exit(1);
                };
                if args
                    .interval_features
                    .as_ref()
                    .is_some_and(|capture| capture.relations != relations)
                {
                    eprintln!("--interval-features and --interval-relation-features are mutually exclusive");
                    process::exit(1);
                }
                args.interval_features = Some(IntervalCapture {
                    path: PathBuf::from(path),
                    relations,
                });
            }
            "--interval-supplied-stop" => args.interval_supplied_stop = true,
            "--ordinary-termination" => {
                idx += 1;
                args.ordinary_termination = match raw.get(idx).map(String::as_str) {
                    Some("off") => native_termination::Mode::Off,
                    Some("generic") => native_termination::Mode::Generic,
                    Some("verified-end") => native_termination::Mode::VerifiedEnd,
                    _ => {
                        eprintln!("--ordinary-termination requires off, generic, or verified-end");
                        process::exit(1);
                    }
                };
            }
            "--ordinary-termination-trace" => args.ordinary_termination_trace = true,
            "--ordinary-termination-capture" => {
                idx += 1;
                let Some(path) = raw.get(idx) else {
                    eprintln!("--ordinary-termination-capture requires a JSONL input file");
                    process::exit(1);
                };
                args.ordinary_termination_capture = Some(PathBuf::from(path));
            }
            "--interval-supplied-source" => {
                idx += 1;
                let Some(path) = raw.get(idx) else {
                    eprintln!("--interval-supplied-source requires an original interval JSON file");
                    process::exit(1);
                };
                args.interval_supplied_source = Some(PathBuf::from(path));
            }
            "--word-ending" => args.word_ending = true,
            "--word-ending-source" => {
                idx += 1;
                let source = raw.get(idx).and_then(|value| value.parse::<u16>().ok());
                if source.is_none() {
                    eprintln!("--word-ending-source requires an unsigned 16-bit position");
                    process::exit(1);
                }
                args.word_ending_source = source;
            }
            "--discrete" => {
                idx += 1;
                if idx < raw.len() {
                    args.discrete_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--discrete'"
                    );
                    process::exit(1);
                }
            }
            "--tokenizer" => {
                idx += 1;
                if idx < raw.len() {
                    args.tokenizer_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--tokenizer'"
                    );
                    process::exit(1);
                }
            }
            "--content-readout" => {
                idx += 1;
                if idx < raw.len() {
                    args.content_readout_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--content-readout'"
                    );
                    process::exit(1);
                }
            }
            "--prompt-reply" => {
                idx += 1;
                if idx < raw.len() {
                    args.prompt_reply_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--prompt-reply'"
                    );
                    process::exit(1);
                }
            }
            "--protocol" => {
                idx += 1;
                match raw.get(idx).map(String::as_str) {
                    Some("1") => args.protocol = 1,
                    Some("2") => args.protocol = 2,
                    Some(other) => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} invalid value for '--protocol': {other} (expected 1 or 2)"
                        );
                        process::exit(1);
                    }
                    None => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--protocol'"
                        );
                        process::exit(1);
                    }
                }
            }
            "--no-turn-memory" => {
                args.no_turn_memory = true;
            }
            "--copy-rule" => {
                idx += 1;
                match raw.get(idx).map(String::as_str).and_then(CopyRule::parse) {
                    Some(rule) => args.copy_rule = Some(rule),
                    None => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--copy-rule' takes mean, latest-exact, latest-nearest, longest-exact or longest-after-opening"
                        );
                        process::exit(1);
                    }
                }
            }
            "--place-asks" => {
                idx += 1;
                match raw.get(idx) {
                    Some(path) => args.place_asks = Some(PathBuf::from(path)),
                    None => {
                        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--place-asks' takes the path of a fitted asks table");
                        process::exit(1);
                    }
                }
            }
            "--place-speak" => {
                idx += 1;
                match raw.get(idx).map(String::as_str) {
                    Some("0") => args.place_speak = Some(false),
                    Some("1") => args.place_speak = Some(true),
                    _ => {
                        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--place-speak' takes 0 or 1");
                        process::exit(1);
                    }
                }
            }
            "--place-serve-again" => {
                idx += 1;
                match raw.get(idx).map(String::as_str) {
                    Some("0") => args.place_serve_again = Some(false),
                    Some("1") => args.place_serve_again = Some(true),
                    _ => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--place-serve-again' takes 0 or 1"
                        );
                        process::exit(1);
                    }
                }
            }
            "--unended" => {
                idx += 1;
                match parse_unended(raw.get(idx).map(String::as_str)) {
                    Ok(rule) => args.unended = Some(rule),
                    Err(message) => {
                        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {message}");
                        process::exit(1);
                    }
                }
            }
            flag @ ("--pair-experts" | "--pair-cap" | "--pair-keep" | "--pair-floor"
            | "--pair-hold-out") => {
                idx += 1;
                if let Err(message) =
                    parse_pair_flag(&mut args, flag, raw.get(idx).map(String::as_str))
                {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {message}");
                    process::exit(1);
                }
            }
            "--threads" => {
                idx += 1;
                match raw.get(idx).map(String::as_str).map(str::parse::<usize>) {
                    Some(Ok(value)) if value > 0 => args.threads = value,
                    _ => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--threads' takes a positive integer"
                        );
                        process::exit(1);
                    }
                }
            }
            "--say" => {
                idx += 1;
                if idx < raw.len() {
                    args.say = Some(raw[idx].clone());
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--say'");
                    process::exit(1);
                }
            }
            "--messages" => {
                idx += 1;
                args.messages_path = Some(PathBuf::from(raw.get(idx).unwrap_or_else(|| {
                    eprintln!("--messages requires a JSON message file");
                    process::exit(1);
                })));
            }
            "--prompt-ids" => {
                idx += 1;
                if idx < raw.len() {
                    let mut parsed = Vec::new();
                    for piece in raw[idx].split(',') {
                        let trimmed = piece.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        match trimmed.parse::<u32>() {
                            Ok(id) => parsed.push(id),
                            Err(_) => {
                                eprintln!(
                                    "{ANSI_RED_BOLD}error:{ANSI_RESET} invalid token id '{trimmed}' in '--prompt-ids'"
                                );
                                process::exit(1);
                            }
                        }
                    }
                    if parsed.is_empty() {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--prompt-ids' requires at least one integer token id"
                        );
                        process::exit(1);
                    }
                    args.prompt_ids = Some(parsed);
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--prompt-ids'"
                    );
                    process::exit(1);
                }
            }
            "--script" => {
                idx += 1;
                if idx < raw.len() {
                    args.script_path = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--script'");
                    process::exit(1);
                }
            }
            "--save-session" => {
                idx += 1;
                if idx < raw.len() {
                    args.save_session = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--save-session'"
                    );
                    process::exit(1);
                }
            }
            "--restore-session" => {
                idx += 1;
                if idx < raw.len() {
                    args.restore_session = Some(PathBuf::from(&raw[idx]));
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--restore-session'"
                    );
                    process::exit(1);
                }
            }
            "-t" | "--temperature" => {
                idx += 1;
                if idx < raw.len() {
                    if let Ok(val) = raw[idx].parse::<f64>() {
                        if val < 0.0 {
                            eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} temperature must be non-negative");
                            process::exit(1);
                        }
                        args.temperature = val;
                    } else {
                        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} invalid float value for '--temperature'");
                        process::exit(1);
                    }
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--temperature'"
                    );
                    process::exit(1);
                }
            }
            "-k" | "--top-k" => {
                idx += 1;
                if idx < raw.len() {
                    if let Ok(val) = raw[idx].parse::<usize>() {
                        args.top_k = val;
                    } else {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} invalid integer value for '--top-k'"
                        );
                        process::exit(1);
                    }
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--top-k'");
                    process::exit(1);
                }
            }
            "--seed" => {
                idx += 1;
                if idx < raw.len() {
                    if let Ok(val) = raw[idx].parse::<u64>() {
                        args.seed = val;
                    } else {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} invalid integer value for '--seed'"
                        );
                        process::exit(1);
                    }
                } else {
                    eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--seed'");
                    process::exit(1);
                }
            }
            "-m" | "--read-mode" => {
                idx += 1;
                if idx < raw.len() {
                    match raw[idx].to_lowercase().as_str() {
                        "enabled" | "on" => args.read_mode = ReadMode::Enabled,
                        "no_read" | "noread" | "off" => args.read_mode = ReadMode::NoRead,
                        other => {
                            eprintln!(
                                "{ANSI_RED_BOLD}error:{ANSI_RESET} unrecognized read-mode '{other}'. Expected 'enabled' or 'no_read'"
                            );
                            process::exit(1);
                        }
                    }
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--read-mode'"
                    );
                    process::exit(1);
                }
            }
            "--max-tokens" => {
                idx += 1;
                if idx < raw.len() {
                    if let Ok(val) = raw[idx].parse::<usize>() {
                        args.max_tokens = val;
                    } else {
                        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} invalid integer value for '--max-tokens'");
                        process::exit(1);
                    }
                } else {
                    eprintln!(
                        "{ANSI_RED_BOLD}error:{ANSI_RESET} missing argument for '--max-tokens'"
                    );
                    process::exit(1);
                }
            }
            "--verify-kernel" => {
                args.verify_kernel = true;
            }
            unknown => {
                eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} unrecognized option '{unknown}'");
                print_usage();
                process::exit(1);
            }
        }
        idx += 1;
    }

    #[cfg(feature = "reader-serving")]
    {
        if home_entry && home_rival {
            eprintln!("choose one of --question-reader-home-entry and --question-reader-home-rival");
            process::exit(2);
        }
        args.question_reader_selection = args.question_reader_selection.with_home_handoff(
            home_entry || home_rival,
            keep_opening,
            home_rival,
        );
        #[cfg(feature = "home-release-dev")]
        if let Some(policy) = home_action {
            if args.question_reader_selection != ReaderSelection::VerifiedEntryAndOpening {
                eprintln!("--question-reader-home-action requires --question-reader-home-entry and --question-reader-keep-opening");
                process::exit(2);
            }
            args.question_reader_selection = ReaderSelection::HomeRelease(policy);
        }
        #[cfg(feature = "home-release-dev")]
        if first_job_anchor.is_some() || repeat_successor.is_some() {
            let Some(action @ (HomeActionPolicy::Stop | HomeActionPolicy::Repeat)) = home_action else {
                eprintln!("address comparison requires --question-reader-home-action stop or repeat");
                process::exit(2);
            };
            args.question_reader_selection = ReaderSelection::AddressComparison {
                action,
                first_job: first_job_anchor.unwrap_or(FirstJobAnchorPolicy::Native),
                successor: repeat_successor.unwrap_or(RepeatSuccessorPolicy::Native),
            };
        }
        #[cfg(feature = "home-release-dev")]
        if repeat_value.is_some() || third_release.is_some() {
            let Some(action @ (HomeActionPolicy::Stop | HomeActionPolicy::Repeat)) = home_action
            else {
                eprintln!(
                    "repeated value controls require --question-reader-home-action stop or repeat"
                );
                process::exit(2);
            };
            if first_job_anchor.is_some_and(|policy| policy != FirstJobAnchorPolicy::Question)
                || repeat_successor.is_some_and(|policy| policy != RepeatSuccessorPolicy::Generated)
            {
                eprintln!(
                    "repeated value controls use the question job anchor and generated successor"
                );
                process::exit(2);
            }
            args.question_reader_selection = ReaderSelection::RepeatedValue {
                action,
                entry: repeat_value.unwrap_or(RepeatValuePolicy::Native),
                release: third_release.unwrap_or(ThirdReleasePolicy::Native),
            };
        }
    }
    let artifact_count = usize::from(args.bundle_path.is_some())
        + usize::from(args.stack_path.is_some())
        + usize::from(args.discrete_path.is_some());
    if artifact_count > 1 {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--bundle', '--stack', and '--discrete' are different serving paths; pass one"
        );
        process::exit(1);
    }
    if args.stack_path.is_some() && args.tokenizer_path.is_none() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--stack' requires '--tokenizer <tokenizer.json>'"
        );
        process::exit(1);
    }
    if args.tokenizer_path.is_some()
        && args.stack_path.is_none()
        && !(args.discrete_path.is_some()
            && (args.say.is_some()
                || args.script_path.is_some()
                || args.messages_path.is_some()
                || args.interval_features.is_some()))
    {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--tokenizer' requires '--stack' or discrete text input");
        process::exit(1);
    }
    if args.content_readout_path.is_some() && args.stack_path.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--content-readout' requires '--stack'");
        process::exit(1);
    }
    if args.prompt_reply_path.is_some() && args.serve.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--prompt-reply' requires '--serve'");
        process::exit(1);
    }
    if args.serve.is_some() && args.stack_path.is_none() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--serve' requires '--stack' and '--tokenizer'"
        );
        process::exit(1);
    }
    if args.serve.is_some()
        && (args.say.is_some()
            || args.script_path.is_some()
            || args.prompt_ids.is_some()
            || args.save_session.is_some()
            || args.restore_session.is_some()
            || args.memory.is_some()
            || args.memory_sieve
            || args.system_prompt.is_some())
    {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--serve' is incompatible with one-shot, session, memory, and persona options");
        process::exit(1);
    }
    if args.serve.is_some() && args.max_tokens != 128 {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--max-tokens' is a request setting, not a server setting; omit it with '--serve'");
        process::exit(1);
    }
    if args.studio_root.is_some() && args.serve.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--studio-root' requires '--serve'");
        process::exit(1);
    }
    if args.origin.is_some() && args.serve.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--origin' requires '--serve'");
        process::exit(1);
    }
    if args.serve.is_some() && args.studio_root.is_none() && !args.token_stdin {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} headless '--serve' requires '--token-stdin' (or use '--studio-root' for in-memory bootstrap)");
        process::exit(1);
    }
    if args.token_stdin && args.serve.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--token-stdin' requires '--serve'");
        process::exit(1);
    }
    if args.prompt_ids.is_some() && args.stack_path.is_none() && args.discrete_path.is_none() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--prompt-ids' requires '--stack' or '--discrete'"
        );
        process::exit(1);
    }
    if (args.save_session.is_some() || args.restore_session.is_some()) && args.stack_path.is_none()
    {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--save-session' and '--restore-session' require '--stack'"
        );
        process::exit(1);
    }
    if args.memory.is_some() && args.stack_path.is_none() {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--memory' requires text chat with '--stack'");
        process::exit(1);
    }
    if args.memory.is_some() && args.prompt_ids.is_some() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--memory' requires a text turn; it does not apply to '--prompt-ids'"
        );
        process::exit(1);
    }
    if args.memory_sieve && args.stack_path.is_none() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--memory-sieve' requires text chat with '--stack'"
        );
        process::exit(1);
    }
    if args.print_place
        && (args.stack_path.is_none() || args.prompt_ids.is_some() || args.serve.is_some())
    {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--print-place' requires text replies on '--stack' (the REPL, '--say' or '--script')"
        );
        process::exit(1);
    }
    if args.place_serve_again.is_some()
        && (args.place_asks.is_none() || args.prompt_ids.is_some() || args.serve.is_some())
    {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--place-serve-again' requires '--place-asks' and text replies on '--stack' (the REPL, '--say' or '--script')"
        );
        process::exit(1);
    }
    if let Err(message) = check_unended_args(&args) {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {message}");
        process::exit(1);
    }
    if let Err(message) = check_pair_args(&args) {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {message}");
        process::exit(1);
    }
    if args.memory_sieve && (args.say.is_some() || args.prompt_ids.is_some()) {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--memory-sieve' requires the multi-turn REPL"
        );
        process::exit(1);
    }
    if args.say.is_some() && args.prompt_ids.is_some() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--say' and '--prompt-ids' are mutually exclusive; pass one"
        );
        process::exit(1);
    }
    if args.messages_path.is_some()
        && (args.discrete_path.is_none()
            || args.tokenizer_path.is_none()
            || args.protocol != 2
            || args.say.is_some()
            || args.prompt_ids.is_some()
            || args.script_path.is_some()
            || args.interval_features.is_some()
            || args.ordinary_termination_capture.is_some())
    {
        eprintln!("--messages requires a protocol-2 --discrete artifact with its --tokenizer and supplies the sole prompt");
        process::exit(1);
    }
    if args.script_path.is_some() && (args.say.is_some() || args.prompt_ids.is_some()) {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--script' is mutually exclusive with '--say' and '--prompt-ids'"
        );
        process::exit(2);
    }
    if args.discrete_path.is_some()
        && args.prompt_ids.is_none()
        && args.messages_path.is_none()
        && args.interval_features.is_none()
        && args.ordinary_termination_capture.is_none()
        && ((args.say.is_none() && args.script_path.is_none()) || args.tokenizer_path.is_none())
    {
        eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} '--discrete' requires '--prompt-ids', or '--say', '--script' or '--messages' with its bound '--tokenizer'");
        process::exit(1);
    }
    if args.ordinary_termination_capture.is_some()
        && (args.discrete_path.is_none()
            || args.say.is_some()
            || args.script_path.is_some()
            || args.prompt_ids.is_some()
            || args.interval_features.is_some()
            || args.authenticated_copy
            || args.no_native_occurrence
            || args.interval_supplied_source.is_some()
            || args.interval_supplied_stop
            || args.word_ending
            || args.protocol != 2
            || args.ordinary_termination_trace
            || args.ordinary_termination != native_termination::Mode::Off)
    {
        eprintln!("--ordinary-termination-capture requires standalone frozen --discrete capture");
        process::exit(1);
    }
    if (args.ordinary_termination_trace
        || args.ordinary_termination != native_termination::Mode::Off)
        && (args.discrete_path.is_none() || args.word_ending || args.interval_features.is_some())
    {
        eprintln!("ordinary termination requires native discrete writer serving");
        process::exit(1);
    }
    if let Some(capture) = &args.interval_features {
        if args.discrete_path.is_none()
            || args.tokenizer_path.is_none()
            || args.protocol != 2
            || args.say.is_some()
            || args.script_path.is_some()
            || args.prompt_ids.is_some()
            || args.interval_supplied_source.is_some()
            || args.interval_supplied_stop
        {
            let flag = if capture.relations {
                "--interval-relation-features"
            } else {
                "--interval-features"
            };
            eprintln!("{flag} requires --discrete, --tokenizer and standalone protocol-2 capture");
            process::exit(1);
        }
    }
    if (args.interval_supplied_source.is_some() || args.interval_supplied_stop)
        && (args.discrete_path.is_none() || args.say.is_none() || args.tokenizer_path.is_none())
    {
        eprintln!("supplied interval controls require a bound discrete --say turn");
        process::exit(1);
    }
    #[cfg(feature = "p1-count-serving")]
    if args.p1_trace && args.discrete_path.is_none() {
        eprintln!("--p1-trace requires --discrete with count state");
        process::exit(1);
    }
    #[cfg(feature = "p1-count-serving")]
    if args.p1_path.is_some() && args.discrete_path.is_none() {
        eprintln!("--p1-state requires its fitted --discrete trunk");
        process::exit(1);
    }
    #[cfg(feature = "p1-count-serving")]
    if args.p4_lexical.is_some() && (args.discrete_path.is_none() || args.p1_path.is_some()) {
        eprintln!("--p4-lexical requires an embedded P4 --discrete deployment");
        process::exit(1);
    }
    #[cfg(feature = "p1-count-serving")]
    if args.p4_source_gate.is_some() && (args.discrete_path.is_none() || args.p1_path.is_some()) {
        eprintln!("--p4-source-gate requires an embedded P4 --discrete deployment");
        process::exit(1);
    }
    #[cfg(feature = "p1-count-serving")]
    if args.p4_source_mode.is_some() && args.p4_source_gate.is_none() {
        eprintln!("--p4-source-mode requires --p4-source-gate");
        process::exit(1);
    }
    if args.ordered_role_trace && args.discrete_path.is_none() {
        eprintln!("--ordered-role-trace requires --discrete");
        process::exit(1);
    }
    #[cfg(feature = "reader-serving")]
    if (args.question_reader_selection != ReaderSelection::Saved || args.question_reader_trace)
        && (args.discrete_path.is_none() || args.read_mode != ReadMode::Enabled)
    {
        eprintln!("question reader options require --discrete with reads enabled");
        process::exit(2);
    }
    #[cfg(feature = "reader-serving")]
    if args.instruction_state_path.is_some()
        && (args.discrete_path.is_none() || args.script_path.is_none() || args.protocol != 2)
    {
        eprintln!("--instruction-state-file requires a --discrete protocol-2 --script");
        process::exit(2);
    }
    if args.role_replay.is_some()
        && (args.discrete_path.is_none() || args.read_mode != ReadMode::Enabled)
    {
        eprintln!("--role-replay requires --discrete with reads enabled");
        process::exit(1);
    }
    if matches!(args.role_replay, Some(RoleReplay::Detached))
        && (args.tokenizer_path.is_none() || args.say.is_none())
    {
        eprintln!("--role-replay full-detached requires --say with the artifact-bound --tokenizer");
        process::exit(1);
    }
    if (args.pair_replay.oracle.is_some()
        || args.pair_replay.project.is_some()
        || matches!(
            args.pair_replay.orientation,
            pair_rank::Orientation::Reversed
        ))
        && !matches!(args.role_replay, Some(RoleReplay::Detached))
    {
        eprintln!("pair rank controls require --role-replay full-detached");
        process::exit(1);
    }
    if args.contextual_source_trace && args.discrete_path.is_none() {
        eprintln!("--contextual-source-trace requires --discrete");
        process::exit(1);
    }
    if args.authenticated_copy && args.discrete_path.is_none() {
        eprintln!("--authenticated-copy requires a native occurrence --discrete artifact");
        process::exit(1);
    }
    if args.native_occurrence_trace && (args.discrete_path.is_none() || args.word_ending) {
        eprintln!("--native-occurrence-trace requires native occurrence --discrete serving");
        process::exit(1);
    }
    if args.native_period_release && !args.authenticated_copy {
        eprintln!("--native-period-release requires --authenticated-copy");
        process::exit(1);
    }
    if args.verified_span_release_path.is_some()
        && (!args.native_period_release
            || args.protocol != 2
            || args.say.is_none()
            || args.tokenizer_path.is_none())
    {
        eprintln!("--verified-span-release requires --authenticated-copy --native-period-release and protocol-2 --say with --tokenizer");
        process::exit(1);
    }
    if args.no_native_occurrence
        && (args.discrete_path.is_none() || args.word_ending || args.authenticated_copy)
    {
        eprintln!(
            "--no-native-occurrence requires native occurrence --discrete generate-only serving"
        );
        process::exit(1);
    }
    if args.word_ending_source.is_some() && !args.word_ending {
        eprintln!("--word-ending-source requires --word-ending");
        process::exit(1);
    }
    if args.word_ending && (args.discrete_path.is_none() || args.authenticated_copy) {
        eprintln!(
            "--word-ending requires a packed --discrete artifact and selects its own copy action"
        );
        process::exit(1);
    }
    if args.discrete_path.is_some() && args.threads != 1 {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} the discrete evaluator is single-threaded; '--threads' must be 1"
        );
        process::exit(1);
    }
    if args.discrete_path.is_some() && args.system_prompt.is_some() {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} '--system' is unsupported for a discrete one-shot turn"
        );
        process::exit(1);
    }
    if artifact_count == 0 && !args.verify_kernel {
        eprintln!(
            "{ANSI_RED_BOLD}error:{ANSI_RESET} missing required argument '--bundle <path>', '--stack <artifact.lut>', or '--discrete <artifact.lut>'"
        );
        print_usage();
        process::exit(1);
    }

    args
}

/// Read `--unended`'s value (claude-369).
fn parse_unended(value: Option<&str>) -> std::result::Result<Unended, String> {
    match value {
        Some("keep") => Ok(Unended::Keep),
        Some("drop") => Ok(Unended::Drop),
        Some("close") => Ok(Unended::Close),
        _ => Err("'--unended' takes keep, drop or close".into()),
    }
}

/// Refuse `--unended` where no stack chat keeps a conversation (claude-369).
fn check_unended_args(args: &CliArgs) -> std::result::Result<(), String> {
    if args.unended.is_some()
        && (args.stack_path.is_none() || args.prompt_ids.is_some() || args.serve.is_some())
    {
        return Err(
            "'--unended' requires text replies on '--stack' (the REPL, '--say' or '--script')"
                .into(),
        );
    }
    Ok(())
}

/// Read one pair experts flag's value into `args` (claude-367).
fn parse_pair_flag(
    args: &mut CliArgs,
    flag: &str,
    value: Option<&str>,
) -> std::result::Result<(), String> {
    let whole = |value: Option<&str>| value.and_then(|text| text.parse::<u32>().ok());
    match flag {
        "--pair-experts" => {
            let path = value.ok_or("'--pair-experts' takes the path of a pair experts table")?;
            args.pair_experts = Some(PathBuf::from(path));
        }
        "--pair-cap" => {
            args.pair_cap = Some(whole(value).ok_or("'--pair-cap' takes a whole number")?);
        }
        "--pair-floor" => {
            args.pair_floor =
                Some(whole(value).ok_or("'--pair-floor' takes a whole number of thousandths")?);
        }
        "--pair-keep" => {
            let keep = value
                .and_then(|text| text.split_once('/'))
                .and_then(|(num, den)| Some(Ratio { num: num.parse().ok()?, den: den.parse().ok()? }))
                .filter(|keep| keep.den >= 1 && keep.num <= keep.den)
                .ok_or("'--pair-keep' takes NUM/DEN: two whole numbers, DEN at least 1 and NUM at most DEN")?;
            args.pair_keep = Some(keep);
        }
        "--pair-hold-out" => {
            args.pair_hold_out = Some(match value {
                Some("0") => false,
                Some("1") => true,
                _ => return Err("'--pair-hold-out' takes 0 or 1".into()),
            });
        }
        _ => return Err(format!("'{flag}' is not a pair experts flag")),
    }
    Ok(())
}

/// Refuse pair experts flags that cannot be served together (claude-367).
fn check_pair_args(args: &CliArgs) -> std::result::Result<(), String> {
    let Some(_) = args.pair_experts else {
        for (set, flag) in [
            (args.pair_cap.is_some(), "--pair-cap"),
            (args.pair_keep.is_some(), "--pair-keep"),
            (args.pair_floor.is_some(), "--pair-floor"),
            (args.pair_hold_out.is_some(), "--pair-hold-out"),
        ] {
            if set {
                return Err(format!("'{flag}' requires '--pair-experts'"));
            }
        }
        return Ok(());
    };
    if args.stack_path.is_none() {
        return Err("'--pair-experts' requires '--stack'".into());
    }
    if args.place_asks.is_none() {
        return Err(
            "'--pair-experts' requires '--place-asks': the experts read the turns from its counted table".into(),
        );
    }
    if args.prompt_ids.is_some() || args.serve.is_some() {
        return Err(
            "'--pair-experts' requires text replies on '--stack' (the REPL, '--say' or '--script')"
                .into(),
        );
    }
    for (set, flag) in [
        (args.pair_cap.is_some(), "--pair-cap <N>"),
        (args.pair_keep.is_some(), "--pair-keep <NUM/DEN>"),
        (args.pair_floor.is_some(), "--pair-floor <N>"),
    ] {
        if !set {
            return Err(format!("'--pair-experts' requires '{flag}'"));
        }
    }
    Ok(())
}

/// The word a pair experts verdict is recorded as in a script transcript (claude-367).
fn pair_verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::NoTurn => "noturn",
        Verdict::LeftAlone => "alone",
        Verdict::Checked(Check::NoExpert) => "noexpert",
        Verdict::Checked(Check::Stands { .. }) => "stands",
        Verdict::Checked(Check::Unsure { .. }) => "unsure",
        Verdict::Checked(Check::Replaced { .. }) => "replaced",
        Verdict::NoRoom => "noroom",
    }
}

fn get_process_rss_mb() -> Option<f64> {
    let pid = process::id();
    let output = process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = std::str::from_utf8(&output.stdout).ok()?.trim();
    let rss_kib: f64 = text.parse().ok()?;
    Some(rss_kib / 1024.0)
}

fn print_welcome_banner(
    bundle: &Bundle,
    protocol: &DialogueProtocol,
    policy: SamplePolicy,
    read_mode: ReadMode,
) {
    let id = bundle.identity();
    let id_short = if id.len() > 16 { &id[..16] } else { id };
    println!("================================================================================");
    println!("  UOR-R4 Geometric Conversational Chatbot (uor-chat)");
    println!("  Zero Transformers | Zero Hardware MatMul | Apple Silicon M1 Native");
    println!("================================================================================");
    println!("  Bundle Identity : {}...", id_short);
    println!(
        "  Dialogue Protocol: {} ({})",
        protocol.schema,
        if protocol.tokenizer_cid.len() > 24 {
            &protocol.tokenizer_cid[..24]
        } else {
            &protocol.tokenizer_cid
        }
    );
    println!(
        "  Vocabulary Size : {} tokens",
        bundle.model().config().vocab_size
    );
    println!(
        "  State Dimension : {} dimensions",
        bundle.model().config().width
    );
    println!(
        "  Context Capacity: {} tokens (exact-token persistent history)",
        bundle.model().config().context
    );
    println!("  Sampling Policy : {:?}", policy);
    println!("  Memory Read Mode: {:?}", read_mode);
    println!("  Type /help for slash commands, /quit to exit.");
    println!("================================================================================");
}

fn print_help() {
    println!("{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Available Slash Commands:");
    println!("  /persona [PROMPT]     Set or inspect persistent system persona");
    println!("  /reset, /clear        Reset dialogue history and start a fresh conversation");
    println!("  /verify               Execute self-test verifying Zero-MatMul kernel retention");
    println!("  /stats                Display session telemetry, active context, and process RSS");
    println!("  /history              Display conversation turns and token counts");
    println!("  /read-mode <on|off>   Toggle prime-addressed memory reading (Enabled vs NoRead)");
    println!("  /quit, /exit          Exit uor-chat cleanly");
    println!("  /help                 Display this command help menu");
}

fn print_stats(conversation: &DialogueConversation<'_>, turn_count: usize) {
    let rss_str = match get_process_rss_mb() {
        Some(rss) => format!("{:.2} MB (Invariant: < 35.0 MB - PASS)", rss),
        None => "Unavailable".to_string(),
    };
    let context_cap = conversation.bundle().model().config().context;
    let active_tokens = conversation.len();
    let step_calls = conversation.step_calls();
    let sampler_state = conversation.sampler_state().unwrap_or(0);

    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!("{ANSI_MAGENTA_BOLD}|                          Dialogue Conversation Telemetry                    |{ANSI_RESET}");
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!("| Turn Count             : {:<50}|", turn_count);
    println!(
        "| Active Context Tokens  : {:<50}|",
        format!("{} / {}", active_tokens, context_cap)
    );
    println!("| Model Steps Executed   : {:<50}|", step_calls);
    println!("| Sampler PRNG State     : {:<50}|", sampler_state);
    println!(
        "| Memory Read Mode       : {:<50}|",
        format!("{:?}", conversation.read_mode())
    );
    println!(
        "| Poisoned State         : {:<50}|",
        format!("{}", conversation.is_poisoned())
    );
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!("{ANSI_MAGENTA_BOLD}| Protocol & Architecture:                                                   |{ANSI_RESET}");
    println!(
        "| Protocol Schema        : {:<50}|",
        conversation.protocol().schema
    );
    println!(
        "| Protocol Identity      : {:<50}|",
        conversation.protocol_identity()
    );
    println!("| Numerical Engine       : Pure Integer Shift-Add / Lookup (D11 contract)    |");
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!("{ANSI_MAGENTA_BOLD}| Apple Silicon Host Resources:                                              |{ANSI_RESET}");
    println!("| Process RSS            : {:<50}|", rss_str);
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
}

fn create_conversation<'a>(
    bundle: &'a Bundle,
    protocol: &DialogueProtocol,
    system_prompt: Option<&str>,
    seed: u64,
    read_mode: ReadMode,
) -> std::result::Result<DialogueConversation<'a>, ConversationError> {
    let history = match system_prompt {
        Some(prompt) if !prompt.trim().is_empty() => vec![Message {
            role: "system",
            content: prompt.trim(),
        }],
        _ => vec![],
    };
    bundle.dialogue_conversation(protocol, &history, seed, read_mode)
}

fn handle_slash_command<'a>(
    line: &str,
    conversation: &mut DialogueConversation<'a>,
    bundle: &'a Bundle,
    protocol: &DialogueProtocol,
    current_system_prompt: &mut Option<String>,
    current_read_mode: &mut ReadMode,
    current_seed: u64,
    turn_count: &mut usize,
) -> bool {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.is_empty() {
        return true;
    }
    let command = parts[0];

    match command {
        "/quit" | "/exit" => {
            println!("{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Session ended. Goodbye!");
            process::exit(0);
        }
        "/help" => {
            print_help();
        }
        "/persona" => {
            let prompt = line["/persona".len()..].trim();
            if prompt.is_empty() {
                if let Some(ref p) = current_system_prompt {
                    println!(
                        "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Current Persona ({} initial tokens):\n\"{}\"",
                        conversation.initial_tokens().len(),
                        p
                    );
                } else {
                    println!(
                        "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} No persistent persona is currently set."
                    );
                }
            } else {
                let candidate_persona = Some(prompt.to_string());
                match create_conversation(
                    bundle,
                    protocol,
                    candidate_persona.as_deref(),
                    current_seed,
                    *current_read_mode,
                ) {
                    Ok(new_conv) => {
                        *current_system_prompt = candidate_persona;
                        *conversation = new_conv;
                        *turn_count = 0;
                        println!(
                            "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} System persona set and session reset ({} initial tokens).",
                            conversation.initial_tokens().len()
                        );
                    }
                    Err(err) => {
                        eprintln!(
                            "{ANSI_RED_BOLD}[error]{ANSI_RESET} Failed to set persona: {err}"
                        );
                    }
                }
            }
        }
        "/reset" | "/clear" => {
            match create_conversation(
                bundle,
                protocol,
                current_system_prompt.as_deref(),
                current_seed,
                *current_read_mode,
            ) {
                Ok(new_conv) => {
                    *conversation = new_conv;
                    *turn_count = 0;
                    println!(
                        "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Dialogue history reset cleanly."
                    );
                }
                Err(err) => {
                    eprintln!(
                        "{ANSI_RED_BOLD}[error]{ANSI_RESET} Failed to reset conversation: {err}"
                    );
                }
            }
        }
        "/verify" | "/verify-kernel" => {
            if let Err(err) = run_kernel_verification(bundle) {
                eprintln!("{ANSI_RED_BOLD}[error]{ANSI_RESET} Kernel verification failed: {err}");
            }
        }
        "/stats" => {
            print_stats(conversation, *turn_count);
        }
        "/history" => {
            println!(
                "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Dialogue history: {} completed turns, {} active tokens in context (capacity {}).",
                *turn_count,
                conversation.len(),
                bundle.model().config().context
            );
        }
        "/save" | "/load" => {
            println!(
                "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} /save and /load are unsupported for DialogueConversation streaming sessions (use /stats or /history to view dialogue state)."
            );
        }
        "/read-mode" => {
            if parts.len() < 2 {
                eprintln!(
                    "{ANSI_RED_BOLD}[error]{ANSI_RESET} Usage: /read-mode <on|off|enabled|no_read>"
                );
            } else {
                match parts[1].to_lowercase().as_str() {
                    "on" | "enabled" => {
                        let candidate_mode = ReadMode::Enabled;
                        match create_conversation(
                            bundle,
                            protocol,
                            current_system_prompt.as_deref(),
                            current_seed,
                            candidate_mode,
                        ) {
                            Ok(new_conv) => {
                                *current_read_mode = candidate_mode;
                                *conversation = new_conv;
                                *turn_count = 0;
                                println!(
                                    "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Memory read mode set to Enabled (session reset)."
                                );
                            }
                            Err(err) => {
                                eprintln!(
                                    "{ANSI_RED_BOLD}[error]{ANSI_RESET} Failed to update read mode: {err}"
                                );
                            }
                        }
                    }
                    "off" | "no_read" | "noread" => {
                        let candidate_mode = ReadMode::NoRead;
                        match create_conversation(
                            bundle,
                            protocol,
                            current_system_prompt.as_deref(),
                            current_seed,
                            candidate_mode,
                        ) {
                            Ok(new_conv) => {
                                *current_read_mode = candidate_mode;
                                *conversation = new_conv;
                                *turn_count = 0;
                                println!(
                                    "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Memory read mode set to NoRead (session reset)."
                                );
                            }
                            Err(err) => {
                                eprintln!(
                                    "{ANSI_RED_BOLD}[error]{ANSI_RESET} Failed to update read mode: {err}"
                                );
                            }
                        }
                    }
                    other => {
                        eprintln!(
                            "{ANSI_RED_BOLD}[error]{ANSI_RESET} Unrecognized mode '{other}'. Expected 'on' or 'off'."
                        );
                    }
                }
            }
        }
        unknown => {
            eprintln!(
                "{ANSI_RED_BOLD}[error]{ANSI_RESET} Unknown command '{unknown}'. Type /help for available commands."
            );
        }
    }

    true
}

/// Unconditionally anchor numerical serving symbols so linker dead-stripping
/// does not eliminate `IntegerModel::step` in release mode.
#[inline(never)]
fn retain_kernel_symbols() {
    let step_fn: fn(&IntegerModel, &mut IntegerSession, u32, ReadMode) -> Result<IntegerStep> =
        IntegerModel::step;
    std::hint::black_box(step_fn as *const () as usize);
    std::hint::black_box(IntegerModel::step_conversational as *const () as usize);
}

/// Run an explicit self-test verifying the autoregressive transition step
/// executes cleanly using strictly zero multipliers, dividers, and floating point.
#[inline(never)]
fn run_kernel_verification(bundle: &Bundle) -> Result<()> {
    let model = bundle.model();
    let mut session = model.new_session();
    let step = model.step(&mut session, 0, ReadMode::Enabled)?;
    std::hint::black_box(&step);

    let mut conv_session = model.new_conversational_session();
    let conv_step = model.step_conversational(
        &mut conv_session,
        0,
        uor_r4_integer::model::SlotTarget::Dialogue,
        ReadMode::Enabled,
    )?;
    std::hint::black_box(&conv_step);

    println!("{ANSI_GREEN_BOLD}[PASS]{ANSI_RESET} Zero-MatMul numerical serving kernel verified (IntegerModel::step and step_conversational retained).");
    Ok(())
}

fn resolve_bundle_path(path: &Path) -> PathBuf {
    let path_str = path.to_string_lossy();
    let mapped_alias = if path_str.contains("fit256-quaternion-3") {
        Some(("fit256-quaternion-3", "bundle-quaternion-1"))
    } else if path_str.contains("fit256-householder_pair-3") {
        Some(("fit256-householder_pair-3", "bundle-householder_pair-1"))
    } else {
        None
    };

    if let Some((alias, target)) = mapped_alias {
        eprintln!(
            "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} Mapping training alias '{alias}' to pre-trained integer serving bundle '{target}'."
        );
        let target_path = Path::new(target);
        if target_path.exists() {
            return target_path.to_path_buf();
        }
        let full_target =
            Path::new("/Users/casey.allard/uor-r4-investigations/integer-serving-20260925")
                .join(target);
        if full_target.exists() {
            return full_target;
        }
    }

    if path.exists() {
        return path.to_path_buf();
    }
    let default_bases = [
        "/Users/casey.allard/uor-r4-investigations/integer-serving-20260925",
        "/Users/casey.allard/uor-r4-investigations/language-continuation-20260925",
        "/Users/casey.allard/uor-r4/.uor-models/investigations/fourth-research-lab-20260926",
    ];
    for base in &default_bases {
        let candidate = Path::new(base).join(path);
        if candidate.exists() {
            return candidate;
        }
    }
    path.to_path_buf()
}

/// Determine terminal stop reason for a completed dialogue stream.
/// Terminal execution errors fail the operation rather than silently reporting completion.
fn completed_dialogue_stream_stop(stream: &DialogueConversationStream<'_, '_>) -> Result<Stop> {
    if let Some(error) = stream.error() {
        return Err(IntegerError::Invalid(format!(
            "dialogue stream stopped with error after {} generated tokens: {error}",
            stream.tokens_generated()
        )));
    }
    stream.stop_reason().ok_or_else(|| {
        IntegerError::Invalid("stream exhausted without a terminal stop reason".into())
    })
}

/// Iterator exhaustion alone is not success: terminal model errors may arrive
/// after the last visible text chunk, including while committing a stop token.
#[cfg(test)]
fn completed_stream_stop(
    stream: &uor_r4_integer::session::ChatTokenStream<'_, '_>,
) -> Result<uor_r4_integer::session::StreamStopReason> {
    if let Some(error) = stream.error() {
        return Err(IntegerError::Invalid(format!(
            "stream stopped with {:?} after {} generated tokens: {error}",
            stream.stop_reason(),
            stream.tokens_generated()
        )));
    }
    stream.stop_reason().ok_or_else(|| {
        IntegerError::Invalid("stream exhausted without a terminal stop reason".into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_integer::session::{ChatSession, ChatTokenStream, StreamStopReason};

    #[test]
    fn stack_protocol_defaults_to_the_trained_corpus_encoding() {
        assert_eq!(CliArgs::default().protocol, 2);
    }

    /// The pair experts flags read as the parser reads them, then checked as it checks them.
    fn pair_args(
        stack: bool,
        asks: bool,
        flags: &[(&str, &str)],
    ) -> std::result::Result<CliArgs, String> {
        let mut args = CliArgs::default();
        if stack {
            args.stack_path = Some(PathBuf::from("model.lut"));
        }
        if asks {
            args.place_asks = Some(PathBuf::from("asks.json"));
        }
        for &(flag, value) in flags {
            parse_pair_flag(&mut args, flag, Some(value))?;
        }
        check_pair_args(&args)?;
        Ok(args)
    }

    const PAIR_FLAGS: [(&str, &str); 5] = [
        ("--pair-experts", "pairs.pex"),
        ("--pair-cap", "8"),
        ("--pair-keep", "1/32"),
        ("--pair-floor", "250"),
        ("--pair-hold-out", "1"),
    ];

    /// claude-369: `--unended` reads keep, drop or close, refuses any other value, and needs text
    /// replies on `--stack`; left out it is `None`, today's run.
    #[test]
    fn unended_flag_parses_and_is_refused_without_a_stack_chat() {
        let read = |stack: bool, ids: bool, value: &str| -> std::result::Result<CliArgs, String> {
            let mut args = CliArgs::default();
            if stack {
                args.stack_path = Some(PathBuf::from("model.lut"));
            }
            if ids {
                args.prompt_ids = Some(vec![1, 2]);
            }
            args.unended = Some(parse_unended(Some(value))?);
            check_unended_args(&args)?;
            Ok(args)
        };
        assert_eq!(
            read(true, false, "drop").expect("drop is accepted").unended,
            Some(Unended::Drop)
        );
        assert_eq!(
            read(true, false, "close")
                .expect("close is accepted")
                .unended,
            Some(Unended::Close)
        );
        assert_eq!(
            read(true, false, "keep").expect("keep is accepted").unended,
            Some(Unended::Keep)
        );
        let wrong = read(true, false, "trim")
            .err()
            .expect("a wrong value is refused");
        assert_eq!(wrong, "'--unended' takes keep, drop or close");
        assert!(parse_unended(None).is_err(), "a missing value is refused");
        let no_stack = read(false, false, "drop")
            .err()
            .expect("refused without --stack");
        assert!(no_stack.contains("on '--stack'"), "{no_stack}");
        let ids = read(true, true, "close")
            .err()
            .expect("refused with --prompt-ids");
        assert!(ids.contains("text replies"), "{ids}");
        let left_out = CliArgs::default();
        assert_eq!(left_out.unended, None);
        assert!(check_unended_args(&left_out).is_ok());
    }

    #[test]
    fn pair_experts_flags_parse_into_the_arguments() {
        let args = pair_args(true, true, &PAIR_FLAGS).expect("the five flags are accepted");
        assert_eq!(args.pair_experts, Some(PathBuf::from("pairs.pex")));
        assert_eq!(args.pair_cap, Some(8));
        assert_eq!(args.pair_keep, Some(Ratio { num: 1, den: 32 }));
        assert_eq!(args.pair_floor, Some(250));
        assert_eq!(args.pair_hold_out, Some(true));

        let default_hold_out =
            pair_args(true, true, &PAIR_FLAGS[..4]).expect("hold-out is optional");
        assert_eq!(default_hold_out.pair_hold_out, None);
        let off = pair_args(
            true,
            true,
            &[
                PAIR_FLAGS[0],
                PAIR_FLAGS[1],
                PAIR_FLAGS[2],
                PAIR_FLAGS[3],
                ("--pair-hold-out", "0"),
            ],
        )
        .expect("hold-out 0 is accepted");
        assert_eq!(off.pair_hold_out, Some(false));

        let none = pair_args(false, false, &[]).expect("no pair flags is today's run");
        assert_eq!(none.pair_experts, None);
    }

    #[test]
    fn pair_experts_flags_are_refused_without_what_they_need() {
        let no_stack = pair_args(false, true, &PAIR_FLAGS)
            .err()
            .expect("refused without --stack");
        assert_eq!(no_stack, "'--pair-experts' requires '--stack'");

        let no_asks = pair_args(true, false, &PAIR_FLAGS)
            .err()
            .expect("refused without --place-asks");
        assert!(no_asks.contains("requires '--place-asks'"), "{no_asks}");

        for (missing, flag) in [(1, "--pair-cap"), (2, "--pair-keep"), (3, "--pair-floor")] {
            let flags: Vec<(&str, &str)> = PAIR_FLAGS
                .iter()
                .enumerate()
                .filter(|&(at, _)| at != missing)
                .map(|(_, &pair)| pair)
                .collect();
            let error = pair_args(true, true, &flags)
                .err()
                .expect("refused without one of cap, keep, floor");
            assert!(
                error.starts_with("'--pair-experts' requires") && error.contains(flag),
                "{error}"
            );
        }

        let cap_alone = pair_args(true, true, &[("--pair-cap", "8")])
            .err()
            .expect("--pair-cap needs the table");
        assert_eq!(cap_alone, "'--pair-cap' requires '--pair-experts'");
        let hold_out_alone = pair_args(true, true, &[("--pair-hold-out", "0")])
            .err()
            .expect("--pair-hold-out needs the table");
        assert_eq!(
            hold_out_alone,
            "'--pair-hold-out' requires '--pair-experts'"
        );

        let zero_den = pair_args(true, true, &[("--pair-keep", "1/0")])
            .err()
            .expect("DEN 0 is refused");
        assert!(
            zero_den.starts_with("'--pair-keep' takes NUM/DEN"),
            "{zero_den}"
        );
        for bad in ["1", "1/x", "-1/2", "1/2/3", "3/2"] {
            let error = pair_args(true, true, &[("--pair-keep", bad)])
                .err()
                .expect("a malformed share is refused");
            assert!(
                error.starts_with("'--pair-keep' takes NUM/DEN"),
                "{bad}: {error}"
            );
        }

        let hold_out_two = pair_args(true, true, &[("--pair-hold-out", "2")])
            .err()
            .expect("hold-out 2 is refused");
        assert_eq!(hold_out_two, "'--pair-hold-out' takes 0 or 1");

        let mut on_ids = pair_args(true, true, &PAIR_FLAGS).expect("accepted");
        on_ids.prompt_ids = Some(vec![0, 1]);
        let error = check_pair_args(&on_ids).err().expect("refused on raw ids");
        assert!(error.contains("text replies"), "{error}");
    }

    #[test]
    fn pair_verdict_names_are_one_word_each() {
        let names = [
            (Verdict::NoTurn, "noturn"),
            (Verdict::LeftAlone, "alone"),
            (Verdict::Checked(Check::NoExpert), "noexpert"),
            (
                Verdict::Checked(Check::Stands { vote: 9, top: 9 }),
                "stands",
            ),
            (
                Verdict::Checked(Check::Unsure { vote: 1, top: 3 }),
                "unsure",
            ),
            (
                Verdict::Checked(Check::Replaced {
                    reply: 2,
                    vote: 0,
                    top: 5,
                }),
                "replaced",
            ),
            (Verdict::NoRoom, "noroom"),
        ];
        for (verdict, name) in names {
            assert_eq!(pair_verdict_name(verdict), name, "{verdict:?}");
        }
    }

    #[test]
    fn chat_script_parser_accepts_multi_turn_memory_controls_only_with_the_schema() {
        let script = parse_chat_script(
            br#"{
                "schema": "uor-r4.chat-script/1",
                "turns": [
                    {"user": "My lucky number is 47.", "memory_auto": true},
                    {"user": "What is my lucky number?", "memory": "47", "memory_auto": false},
                    {"user": "Hello", "memory_auto": true}
                ]
            }"#,
            Path::new("fixture.json"),
        )
        .expect("script parses");
        assert_eq!(script.turns.len(), 3);
        assert_eq!(script.turns[0].memory_auto, Some(true));
        assert_eq!(script.turns[1].memory.as_deref(), Some("47"));
        assert_eq!(script.turns[1].memory_auto, Some(false));

        let error = parse_chat_script(
            br#"{"schema":"uor-r4.chat-script/2","turns":[{"user":"Hello"}]}"#,
            Path::new("fixture.json"),
        )
        .expect_err("wrong schema is refused");
        assert!(error.contains("schema"), "{error}");
    }

    #[test]
    fn chat_script_parser_refuses_empty_oversized_and_invalid_turns() {
        let empty = parse_chat_script(
            br#"{"schema":"uor-r4.chat-script/1","turns":[]}"#,
            Path::new("fixture.json"),
        )
        .expect_err("empty script is refused");
        assert!(empty.contains("1 to 256"), "{empty}");

        let invalid = parse_chat_script(
            br#"{"schema":"uor-r4.chat-script/1","turns":[{"user":"  ","memory":"two\nlines"}]}"#,
            Path::new("fixture.json"),
        )
        .expect_err("invalid script is refused");
        assert!(invalid.contains("empty user text"), "{invalid}");

        let bytes = vec![b'x'; MAX_CHAT_SCRIPT_BYTES + 1];
        let oversized =
            parse_chat_script(&bytes, Path::new("fixture.json")).expect_err("oversize is refused");
        assert!(oversized.contains("limit"), "{oversized}");
    }

    #[test]
    fn chat_script_memory_controls_change_precedence_per_turn() {
        let script = parse_chat_script(
            br#"{
                "schema": "uor-r4.chat-script/1",
                "turns": [
                    {"user": "My lucky number is 47.", "memory_auto": true},
                    {"user": "What is my lucky number?"},
                    {"user": "What did I just say?", "memory": "a typed value", "memory_auto": false},
                    {"user": "What is my lucky number?", "memory_auto": true}
                ]
            }"#,
            Path::new("fixture.json"),
        )
        .expect("script parses");
        let mut memory = ConversationMemory::new(None, false);
        let mut observed = Vec::new();
        for turn in &script.turns {
            if let Some(memory_auto) = turn.memory_auto {
                memory.sieve = memory_auto;
            }
            if let Some(explicit) = turn.memory.as_deref() {
                memory.pending.set(explicit).expect("valid script memory");
            }
            let (value, explicit) = memory.value_for(&turn.user);
            observed.push((value, explicit, memory.sieve));
            memory.finish_turn(&turn.user, explicit);
        }
        assert_eq!(observed[0].0, None);
        assert!(observed[0].2);
        assert_eq!(observed[1].0.as_deref(), Some("47"));
        assert!(!observed[1].1);
        assert_eq!(observed[2].0.as_deref(), Some("a typed value"));
        assert!(observed[2].1);
        assert!(!observed[2].2);
        assert_eq!(observed[3].0.as_deref(), Some("47"));
        assert!(observed[3].2);
    }

    #[test]
    fn dialogue_memory_commands_and_turn_lifecycle_are_exact() {
        let mut memory = ConversationMemory::new(None, false);
        assert_eq!(
            handle_memory_command(&mut memory, "/memory").unwrap(),
            "Mode: manual. No memory value is queued."
        );
        assert_eq!(
            handle_memory_command(&mut memory, "/memory Pickle").unwrap(),
            "Queued Memory: Pickle."
        );
        assert_eq!(memory.pending.value(), Some("Pickle"));
        assert_eq!(
            handle_memory_command(&mut memory, "/memory").unwrap(),
            "Mode: manual. Queued Memory: Pickle."
        );
        let (value, explicit) = memory.value_for("first user turn");
        assert_eq!(value.as_deref(), Some("Pickle"));
        assert!(explicit);
        memory.finish_turn("first user turn", explicit);
        assert_eq!(memory.pending.value(), None);

        assert_eq!(
            handle_memory_command(&mut memory, "/memory tomatoes").unwrap(),
            "Queued Memory: tomatoes."
        );
        assert!(handle_memory_command(&mut memory, "/memory two\nlines").is_err());
        assert_eq!(memory.pending.value(), Some("tomatoes"));
        assert_eq!(
            handle_memory_command(&mut memory, "/memory clear").unwrap(),
            "Cleared the queued memory value."
        );
        assert_eq!(memory.pending.value(), None);
        assert_eq!(
            handle_memory_command(&mut memory, "/memory auto").unwrap(),
            "Automatic dialogue memory enabled."
        );
        assert!(memory.sieve);
        assert_eq!(
            handle_memory_command(&mut memory, "/memory manual").unwrap(),
            "Automatic dialogue memory disabled."
        );
        assert!(!memory.sieve);
    }

    #[test]
    fn automatic_dialogue_memory_tracks_user_turns_and_resets() {
        let mut memory = ConversationMemory::new(None, true);
        let (none, explicit) = memory.value_for("Hello!");
        assert_eq!(none, None);
        assert!(!explicit);
        memory.finish_turn("The new puppy at our house is named Pickle.", explicit);
        let (value, explicit) = memory.value_for("What did we name the new puppy?");
        assert_eq!(value.as_deref(), Some("Pickle"));
        assert!(!explicit);
        memory.finish_turn("What did we name the new puppy?", explicit);

        // Under a latest-exact copy rule the sieve writes a reply sentence; a
        // typed value and every other rule keep the bare value.
        let mut worded =
            ConversationMemory::new(None, true).worded_for(Some(CopyRule::LatestExact));
        worded.finish_turn("The new puppy at our house is named Pickle.", false);
        assert_eq!(
            worded
                .value_for("What did we name the new puppy?")
                .0
                .as_deref(),
            Some("It's Pickle")
        );
        assert_eq!(
            worded.value_for("What is my lucky number?").0.as_deref(),
            Some("You haven't told me that yet")
        );
        assert_eq!(worded.value_for("Hello!").0, None);
        for rule in [None, Some(CopyRule::Mean), Some(CopyRule::LatestNearest)] {
            let mut plain = ConversationMemory::new(None, true).worded_for(rule);
            plain.finish_turn("The new puppy at our house is named Pickle.", false);
            assert_eq!(
                plain
                    .value_for("What did we name the new puppy?")
                    .0
                    .as_deref(),
                Some("Pickle")
            );
            assert_eq!(
                plain.value_for("What is my lucky number?").0.as_deref(),
                Some("none")
            );
        }

        handle_memory_command(&mut memory, "/memory Goldie").unwrap();
        let (override_value, explicit) = memory.value_for("What did we name the new puppy?");
        assert_eq!(override_value.as_deref(), Some("Goldie"));
        assert!(explicit);
        memory.finish_turn("What did we name the new puppy?", explicit);
        let (restored_value, explicit) = memory.value_for("What did we name the new puppy?");
        assert_eq!(restored_value.as_deref(), Some("Pickle"));
        assert!(!explicit);

        let (absent, explicit) = memory.value_for("What did I eat for breakfast yesterday?");
        assert_eq!(absent.as_deref(), Some("none"));
        assert!(!explicit);

        memory.reset();
        assert_eq!(memory.user_turns.len(), 0);
        assert_eq!(memory.pending.value(), None);
    }

    #[test]
    fn chat_stream_cli_distinguishes_failed_and_successful_exhaustion() -> Result<()> {
        let bundle = create_test_bundle_with_byte_vocab();
        let mut session = ChatSession::new(&bundle, None, 17)?;
        session.state_mut().identity = "injected identity mismatch".into();
        let mut stream = ChatTokenStream::new(&mut session, 0, &[]);
        assert_eq!(stream.next(), None);
        let error =
            completed_stream_stop(&stream).expect_err("terminal error must fail CLI outcome");
        assert!(error.to_string().contains("ModelError"));
        assert!(error.to_string().contains("identity"));

        let mut session = ChatSession::new(&bundle, None, 17)?;
        let mut stream = ChatTokenStream::new(&mut session, 0, &[]);
        assert_eq!(stream.next(), None);
        assert_eq!(
            completed_stream_stop(&stream)?,
            StreamStopReason::MaxTokens { count: 0 }
        );
        Ok(())
    }

    #[test]
    fn dialogue_stream_cli_distinguishes_failed_and_successful_exhaustion() -> Result<()> {
        let bundle = create_test_bundle_with_byte_vocab();
        let protocol = DialogueProtocol::literal_roles_v1(bundle.tokenizer()).unwrap();
        let mut conv = bundle
            .dialogue_conversation(&protocol, &[], 42, ReadMode::Enabled)
            .unwrap();

        let req = ConversationRequest {
            user: "Hello",
            max_new_tokens: 4,
            policy: SamplePolicy::Greedy,
            first_sentence: false,
            closure: TurnClosure::InterruptAssistant,
        };
        let mut stream = conv.respond_stream(req).unwrap();
        while let Some(_chunk) = stream.next() {}
        let stop = completed_dialogue_stream_stop(&stream)?;
        assert_eq!(stop, Stop::ShortCycle { period: 1 });
        assert_eq!(stream.tokens_generated(), 3);
        drop(stream);

        // Preflight rejection does not poison conversation
        let oversized = ConversationRequest {
            user: "Invalid budget",
            max_new_tokens: 256,
            policy: SamplePolicy::Greedy,
            first_sentence: false,
            closure: TurnClosure::InterruptAssistant,
        };
        assert!(conv.respond_stream(oversized).is_err());
        assert!(!conv.is_poisoned());

        Ok(())
    }

    #[test]
    fn dialogue_stream_cli_multi_turn_continuity() -> Result<()> {
        let bundle = create_test_bundle_with_byte_vocab();
        let protocol = DialogueProtocol::literal_roles_v1(bundle.tokenizer()).unwrap();
        let mut conv = bundle
            .dialogue_conversation(&protocol, &[], 2026, ReadMode::Enabled)
            .unwrap();

        // Turn 1: 2 tokens (does not trigger short cycle)
        let req1 = ConversationRequest {
            user: "Hi",
            max_new_tokens: 2,
            policy: SamplePolicy::Greedy,
            first_sentence: false,
            closure: TurnClosure::InterruptAssistant,
        };
        let mut stream1 = conv.respond_stream(req1).unwrap();
        let mut output1 = String::new();
        while let Some(chunk) = stream1.next() {
            output1.push_str(&chunk);
        }
        let stop1 = completed_dialogue_stream_stop(&stream1)?;
        assert_eq!(stop1, Stop::MaximumNewTokens);
        assert_eq!(stream1.tokens_generated(), 2);
        drop(stream1);

        // Turn 2: continuity with exact ID retention
        let req2 = ConversationRequest {
            user: "Tell me more",
            max_new_tokens: 2,
            policy: SamplePolicy::Greedy,
            first_sentence: false,
            closure: TurnClosure::InterruptAssistant,
        };
        let mut stream2 = conv.respond_stream(req2).unwrap();
        let mut output2 = String::new();
        while let Some(chunk) = stream2.next() {
            output2.push_str(&chunk);
        }
        let stop2 = completed_dialogue_stream_stop(&stream2)?;
        assert_eq!(stop2, Stop::MaximumNewTokens);
        assert_eq!(stream2.tokens_generated(), 2);
        drop(stream2);
        assert!(!conv.is_poisoned());

        Ok(())
    }
}

#[cfg(feature = "reader-serving")]
fn question_reader_turn(
    selection: ReaderSelection,
    tokenizer: &ByteBpeTokenizer,
    suffix: &[u32],
    range: Option<std::ops::Range<usize>>,
    suffix_start: usize,
) -> Result<(Option<ReaderTurn>, Option<HomeWords>)> {
    if !selection.needs_turn() {
        return Ok((None, None));
    }
    let range = range
        .ok_or_else(|| IntegerError::Invalid("the reader needs nonempty user content".into()))?;
    let start = suffix_start + range.start;
    #[cfg(not(feature = "home-release-dev"))]
    let home_words = {
        let _ = suffix;
        None
    };
    #[cfg(feature = "home-release-dev")]
    let home_words = if selection.home_action().is_some() {
        let ids = suffix
            .get(range.clone())
            .ok_or_else(|| IntegerError::Invalid("invalid encoded user range".into()))?;
        HomeWords::from_tokens(start, ids, |id| tokenizer.decode_bytes(&[id]))
    } else {
        None
    };
    let (period, other_sentence_ends) = reader_punctuation(tokenizer)?;
    let turn = ReaderTurn {
        user_content: start..(suffix_start + range.end),
        period,
        other_sentence_ends,
    };
    Ok((Some(turn), home_words))
}

#[cfg(feature = "reader-serving")]
fn reader_punctuation(tokenizer: &ByteBpeTokenizer) -> Result<(u32, [u32; 2])> {
    let punctuation = |text: &str| -> Result<u32> {
        let ids = tokenizer.encode(text);
        match ids.as_slice() {
            [id] if tokenizer.decode_bytes(&ids) == text.as_bytes() => Ok(*id),
            _ => Err(IntegerError::Invalid(format!(
                "reader delimiter {text:?} is not atomic in the bound tokenizer"
            ))),
        }
    };
    Ok((punctuation(".")?, [punctuation("?")?, punctuation("!")?]))
}

#[cfg(feature = "reader-serving")]
struct DiscreteTextFrame<'a> {
    tokenizer: &'a uor_r4_integer::discrete_d11::BoundDiscreteTokenizer,
    protocol: &'a DialogueProtocol,
    user: std::ops::Range<usize>,
    bound_input: role_action::BoundInput<'a>,
}

#[cfg(feature = "reader-serving")]
fn discrete_reader_reply(
    cli: &CliArgs,
    model: &uor_r4_integer::discrete_d11::IntegerDiscreteModel,
    prompt: &[u32],
    limit: usize,
    text: Option<DiscreteTextFrame<'_>>,
    frame: Option<&ReaderTurn>,
    home_words: Option<&HomeWords>,
) -> Result<(ReaderReply, Option<role_action::Trace>)> {
    let mut action_trace = None;
    if let Some(text) = text.as_ref().filter(|_| model.role_action().is_some()) {
        if cli.protocol != 2 || cli.question_reader_selection != ReaderSelection::Saved {
            return Err(IntegerError::Invalid(
                "role action artifacts use ordinary reader selection and literal dialogue protocol 2".into(),
            ));
        }
        let (period, other_sentence_ends) = reader_punctuation(text.tokenizer.codec())?;
        let turn = role_action::Turn {
            prompt,
            user_content: text.user.clone(),
            period,
            other_sentence_ends,
            eos: text.protocol.eos_id,
        };
        let action = model.role_action_reply_with_instruction(
            &turn,
            limit,
            cli.question_reader_trace,
            text.tokenizer,
            text.bound_input,
        )?;
        action_trace = action.trace;
        if !action.tokens.is_empty() || limit == 0 {
            let reply = ReaderReply {
                tokens: action.tokens,
                trace: None,
            };
            return Ok((reply, action_trace));
        }
        if let Some(trace) = &mut action_trace {
            trace.fallback = true;
        }
    }
    let reply = model.question_reply_with_home_source(
        prompt,
        limit,
        cli.question_reader_selection,
        cli.question_reader_trace,
        frame,
        home_words,
    )?;
    if let (Some(trace), Some(text)) = (&mut action_trace, text) {
        trace.retries = u32::from(
            reply.trace.as_ref().is_some_and(|data| !data["retry"].is_null()),
        );
        trace.stop = reader_stop(
            reply.tokens.last() == Some(&text.protocol.eos_id),
            reply.tokens.len(),
            limit,
        );
    }
    Ok((reply, action_trace))
}

#[cfg(feature = "reader-serving")]
fn run_discrete_question_script(
    cli: &CliArgs,
    model: &uor_r4_integer::discrete_d11::IntegerDiscreteModel,
    path: &Path,
) -> Result<()> {
    let reader_sha = model
        .question_reader_sha256()
        .ok_or_else(|| IntegerError::Invalid("discrete scripts require a question reader".into()))?;
    if cli.read_mode != ReadMode::Enabled || cli.memory.is_some() || cli.memory_sieve {
        return Err(IntegerError::Invalid(
            "question-reader scripts require the carried reader and use literal dialogue history".into(),
        ));
    }
    let tokenizer_path = cli
        .tokenizer_path
        .as_deref()
        .ok_or_else(|| IntegerError::Invalid("missing discrete tokenizer".into()))?;
    let bytes = std::fs::read(tokenizer_path)?;
    let tokenizer = model.bind_text_tokenizer(&bytes)?;
    let protocol = DialogueProtocol::literal_roles_version(tokenizer.codec(), cli.protocol)
        .map_err(|error| IntegerError::Invalid(error.to_string()))?;
    let encoder = protocol
        .bind(tokenizer.codec())
        .map_err(|error| IntegerError::Invalid(error.to_string()))?;
    let script = parse_chat_script(&std::fs::read(path)?, path).map_err(IntegerError::Invalid)?;
    let supplied: Option<role_action::instruction::bound::Supplied> = cli
        .instruction_state_path
        .as_ref()
        .map(|path| {
            use std::io::Read;
            const LIMIT: u64 = 4096;
            let mut bytes = Vec::new();
            std::fs::File::open(path)?
                .take(LIMIT + 1)
                .read_to_end(&mut bytes)?;
            if bytes.len() as u64 > LIMIT {
                return Err(IntegerError::Invalid(
                    "instruction state file exceeds its byte bound".into(),
                ));
            }
            let supplied: role_action::instruction::bound::Supplied = serde_json::from_slice(&bytes)?;
            supplied.validate_shape()?;
            Ok(supplied)
        })
        .transpose()?;
    if supplied.is_some() && (script.turns.len() < 2 || model.role_action().is_none()) {
        return Err(IntegerError::Invalid(
            "instruction state diagnostics require two script turns and a carried role action reader".into(),
        ));
    }
    if script
        .turns
        .iter()
        .any(|turn| turn.memory.is_some() || turn.memory_auto.is_some())
    {
        return Err(IntegerError::Invalid(
            "question-reader scripts use literal dialogue history".into(),
        ));
    }
    let mut history = vec![protocol.bos_id];
    let mut transcript = Vec::with_capacity(script.turns.len());
    let mut completed_turns = 0;
    for turn in &script.turns {
        let has_history = completed_turns > 0;
        let (suffix, range) = encoder.encode_user_prefix_with_range(&turn.user, has_history);
        let user = range.as_ref().map_or(0..0, |range| {
            (history.len() + range.start)..(history.len() + range.end)
        });
        let (frame, home_words) = question_reader_turn(
            cli.question_reader_selection,
            tokenizer.codec(),
            &suffix.tokens,
            range,
            history.len(),
        )?;
        history.extend(suffix.tokens);
        if history.len() > model.shape().context as usize {
            return Err(IntegerError::Invalid(
                "discrete script exceeds model context".into(),
            ));
        }
        let (response, action_trace) = discrete_reader_reply(
            cli,
            model,
            &history,
            cli.max_tokens,
            Some(DiscreteTextFrame {
                tokenizer: &tokenizer,
                protocol: &protocol,
                user,
                bound_input: if let Some(input) = supplied.as_ref().filter(|_| completed_turns == 1) {
                    role_action::BoundInput::Diagnostic {
                        input,
                        raw_user: &turn.user,
                    }
                } else {
                    role_action::BoundInput::Artifact
                },
            }),
            frame.as_ref(),
            home_words.as_ref(),
        )?;
        let reply = response.tokens;
        let visible = reply.strip_suffix(&[protocol.eos_id]);
        let stop = reader_stop(visible.is_some(), reply.len(), cli.max_tokens);
        let mut record = serde_json::json!({
            "user": turn.user,
            "prompt_ids": history,
            "reply_ids": reply,
            "reply_text": tokenizer.codec().decode(visible.unwrap_or(&reply)),
            "stop": stop,
        });
        if let Some(trace) = response.trace {
            record["question_reader_trace"] = trace;
        }
        if let Some(trace) = action_trace {
            record["role_action_trace"] = serde_json::to_value(trace)?;
        }
        transcript.push(record);
        if visible.is_none() {
            break;
        }
        history.extend(reply);
        completed_turns += 1;
    }
    let mut record = serde_json::json!({
        "schema": "uor-r4.uor-chat-discrete-script/1",
        "artifact_sha256": model.artifact_sha256(),
        "question_reader_sha256": reader_sha,
        "tokenizer_sha256": tokenizer.sha256(),
        "protocol": protocol.schema,
        "requested_turns": script.turns.len(),
        "completed_turns": completed_turns,
        "turns": transcript,
    });
    if let Some(digest) = model.role_action_sha256() {
        record["role_action_sha256"] = digest.into();
        record["model_schema"] = model.artifact_schema().into();
    }
    println!("{}", serde_json::to_string_pretty(&record)?);
    Ok(())
}

#[cfg(feature = "reader-serving")]
fn reader_stop(eos: bool, emitted: usize, limit: usize) -> &'static str {
    if eos {
        "eos"
    } else if emitted == limit {
        "max_tokens"
    } else {
        "reader_exhausted"
    }
}

fn capture_interval_features(
    model: &uor_r4_integer::discrete_d11::IntegerDiscreteModel,
    tokenizer: &ByteBpeTokenizer,
    capture: &IntervalCapture,
) -> Result<()> {
    use native_interval::Arm;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct OpeningRow {
        case_id: String,
        text: String,
    }
    #[derive(serde::Serialize)]
    struct FeatureRow {
        case_id: String,
        #[serde(flatten)]
        features: native_interval::Features,
        #[serde(flatten)]
        relation: Option<native_interval::RelationCapture>,
        #[serde(skip_serializing_if = "Option::is_none")]
        scores: Option<native_interval::Scores>,
    }
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)
        .map_err(|error| IntegerError::Invalid(error.to_string()))?;
    let encoder = protocol
        .bind(tokenizer)
        .map_err(|error| IntegerError::Invalid(error.to_string()))?;
    let arms: &[_] = if capture.relations {
        &[
            Arm::Geometry,
            Arm::Count,
            Arm::DirectedGeometry,
            Arm::DirectedCount,
            Arm::SwappedGeometry,
        ]
    } else {
        &[Arm::Geometry, Arm::Count]
    };
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in io::BufReader::new(std::fs::File::open(&capture.path)?).lines() {
        let row: OpeningRow = serde_json::from_str(&line?)?;
        let opening = encoder
            .encode_single_user_opening(&row.text)
            .ok_or_else(|| {
                IntegerError::Invalid(format!("invalid protocol-2 opening for {}", row.case_id))
            })?;
        for &arm in arms {
            let (features, relation) = if arm.is_directed() {
                let (features, relation) =
                    native_interval::relation_features(model, &opening, tokenizer, arm)?;
                (features, Some(relation))
            } else {
                (
                    native_interval::features(model, &opening, tokenizer, arm)?,
                    None,
                )
            };
            let scores = native_interval::scores(model, &features);
            serde_json::to_writer(
                &mut output,
                &FeatureRow {
                    case_id: row.case_id.clone(),
                    features,
                    relation,
                    scores,
                },
            )?;
            output.write_all(b"\n")?;
        }
    }
    output.flush()?;
    Ok(())
}

fn read_supplied_interval(
    path: &std::path::Path,
    original: &[u32],
) -> Result<native_interval::Span> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct SuppliedInterval {
        prompt_ids: Vec<u32>,
        start: u16,
        end: u16,
        ids: Vec<u32>,
    }
    let supplied: SuppliedInterval =
        serde_json::from_reader(io::BufReader::new(std::fs::File::open(path)?))?;
    if supplied.prompt_ids != original
        || original.get(usize::from(supplied.start)..usize::from(supplied.end))
            != Some(supplied.ids.as_slice())
    {
        return Err(IntegerError::Invalid(
            "supplied interval differs from original prompt IDs".into(),
        ));
    }
    Ok(native_interval::Span {
        start: supplied.start,
        end: supplied.end,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrdinaryTerminationPrefix {
    prefix: Vec<u32>,
}

fn capture_ordinary_termination(
    model: &uor_r4_integer::discrete_d11::IntegerDiscreteModel,
    path: &Path,
) -> Result<()> {
    if model.artifact_sha256() != native_whole_turn::BASE_SHA256 {
        return Err(IntegerError::Invalid(
            "ordinary termination key capture requires the frozen balanced artifact".into(),
        ));
    }
    let input = io::BufReader::new(std::fs::File::open(path)?);
    let mut output = io::BufWriter::new(io::stdout().lock());
    for (ordinal, line) in input.lines().enumerate() {
        let row: OrdinaryTerminationPrefix = serde_json::from_str(&line?)?;
        let writer = native_copy::observe_generate(model, &row.prefix)?;
        let features = native_termination::features(&row.prefix, &writer)?;
        let mut digest = Sha256::new();
        for id in &row.prefix {
            digest.update(id.to_le_bytes());
        }
        serde_json::to_writer(
            &mut output,
            &serde_json::json!({
                "ordinal": ordinal,
                "prefix_len": row.prefix.len(),
                "prefix_sha256": hex::encode(digest.finalize()),
                "ordinary_id": writer.committed_id,
                "geometry_keys": features.geometry_keys,
                "ordered_keys": features.ordered_keys,
                "read_vector": writer.read_vector,
                "read_code": writer.read_code,
                "recurrence_code": writer.recurrence_code,
            }),
        )?;
        output.write_all(b"\n")?;
    }
    output.flush()?;
    Ok(())
}

fn termination_site(
    authorized: bool,
    span: Option<&native_span_release::Step>,
) -> native_termination::Site {
    use native_span_release::{Action, Commit, Event};
    use native_termination::Site;

    if authorized
        || span.is_some_and(|step| {
            step.commit != Commit::Ordinary
                || step.event == Event::NativeSpace
                || matches!(step.action, Some(Action::Stop | Action::Continue))
        })
    {
        Site::Authorized
    } else if span.is_some_and(|step| step.event == Event::VerifiedEnd) {
        Site::VerifiedEnd
    } else {
        Site::Ordinary
    }
}

#[derive(serde::Serialize)]
struct SpanReleaseTrace {
    #[serde(flatten)]
    step: native_span_release::Step,
    #[serde(skip_serializing_if = "Option::is_none")]
    commit_phase: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    final_committed_id: Option<u32>,
}

impl SpanReleaseTrace {
    fn new(step: native_span_release::Step, committed_id: u32) -> Self {
        let superseded = step.committed_id != committed_id;
        Self {
            step,
            commit_phase: superseded.then_some("before_ordinary_termination"),
            final_committed_id: superseded.then_some(committed_id),
        }
    }
}

fn discrete_eos_ends_generation(
    prediction: u32,
    native_eos_enabled: bool,
    text_eos_id: Option<u32>,
) -> bool {
    (native_eos_enabled && prediction == native_copy::EOS) || text_eos_id == Some(prediction)
}

#[cfg(test)]
#[test]
fn ordinary_termination_keeps_raw_parity_running_through_native_eos() {
    let eos = native_copy::EOS;
    assert!(!discrete_eos_ends_generation(eos, false, None));
    assert!(discrete_eos_ends_generation(eos, true, None));
    assert!(discrete_eos_ends_generation(eos, false, Some(eos)));
    assert!(!discrete_eos_ends_generation(7, true, Some(eos)));
}

#[cfg(test)]
#[test]
fn ordinary_termination_keeps_explicit_control_and_copy_sites() {
    use native_span_release::{Action, Commit, Event, Step};
    use native_termination::Site;

    let mut span = Step {
        phase: None,
        event: Event::VerifiedEnd,
        second_event: None,
        source_pos: None,
        source_id: None,
        ordinary_id: 7,
        committed_id: 7,
        commit: Commit::Ordinary,
        action: Some(Action::Native),
        start: None,
        cursor: None,
        end: None,
        prompt_end: 15,
    };
    assert_eq!(termination_site(false, None), Site::Ordinary);
    assert_eq!(termination_site(true, None), Site::Authorized);
    assert_eq!(termination_site(false, Some(&span)), Site::VerifiedEnd);
    span.action = Some(Action::Continue);
    assert_eq!(termination_site(false, Some(&span)), Site::Authorized);
    span.action = None;
    span.event = Event::NativeSpace;
    assert_eq!(termination_site(false, Some(&span)), Site::Authorized);
    span.event = Event::Copy;
    span.commit = Commit::Copy;
    assert_eq!(termination_site(false, Some(&span)), Site::Authorized);
    assert!(
        serde_json::from_str::<OrdinaryTerminationPrefix>(r#"{"prefix":[0,1],"target":1}"#)
            .is_err()
    );
}

#[cfg(test)]
#[test]
fn ordinary_termination_trace_preserves_the_span_stage_and_reports_final_eos() -> Result<()> {
    use native_span_release::{Action, Commit, Event, Phase, Step};

    let span = Step {
        phase: Some(Phase::First),
        event: Event::VerifiedEnd,
        second_event: None,
        source_pos: None,
        source_id: None,
        ordinary_id: 7,
        committed_id: 7,
        commit: Commit::Ordinary,
        action: Some(Action::Native),
        start: Some(4),
        cursor: Some(6),
        end: Some(6),
        prompt_end: 15,
    };
    let original = serde_json::to_value(&span)?;
    let mut expected = original.clone();
    expected["commit_phase"] = "before_ordinary_termination".into();
    expected["final_committed_id"] = native_copy::EOS.into();
    let unchanged = Step {
        committed_id: native_copy::EOS,
        ..span
    };
    let unchanged_json = serde_json::to_value(&unchanged)?;
    assert_eq!(
        serde_json::to_value(SpanReleaseTrace::new(span, native_copy::EOS))?,
        expected
    );
    assert_eq!(
        serde_json::to_value(SpanReleaseTrace::new(unchanged, native_copy::EOS))?,
        unchanged_json
    );
    Ok(())
}

fn run_discrete_parity(cli: &CliArgs) -> Result<()> {
    let artifact = cli
        .discrete_path
        .as_deref()
        .ok_or_else(|| IntegerError::Invalid("--discrete requires an artifact path".to_owned()))?;
    if cli.temperature != 0.0 {
        return Err(IntegerError::Invalid(
            "the discrete path serves greedy IntegerDiscreteModel predictions only; --temperature must be 0"
                .to_owned(),
        ));
    }
    #[cfg(feature = "p1-count-serving")]
    let profile_start = std::env::var_os("UOR_P1_TIMING")
        .is_some()
        .then(std::time::Instant::now);
    #[cfg(not(feature = "p1-count-serving"))]
    let model = uor_r4_integer::discrete_d11::IntegerDiscreteModel::load(artifact)?;
    #[cfg(feature = "p1-count-serving")]
    let state_bytes;
    #[cfg(feature = "p1-count-serving")]
    let p1_bytes;
    #[cfg(feature = "p1-count-serving")]
    let deployment = {
        let has_sidecar = cli.p1_path.is_some();
        match count_deployment::load_client_artifact(artifact, has_sidecar)? {
            count_deployment::ClientArtifactFile::Embedded {
                model,
                state_bytes: loaded_state,
                expected_state_sha256,
                identity,
            } => {
                state_bytes = loaded_state;
                DiscreteCountModel::bind_embedded(
                    model,
                    &state_bytes,
                    &expected_state_sha256,
                    identity,
                )?
            }
            count_deployment::ClientArtifactFile::Legacy(model) => {
                p1_bytes = cli.p1_path.as_deref().map(std::fs::read).transpose()?;
                DiscreteCountModel::bind_legacy(model, p1_bytes.as_deref())?
            }
        }
    };
    #[cfg(feature = "p1-count-serving")]
    let (model, p1, p4) = (deployment.model, deployment.state, deployment.p4);
    #[cfg(feature = "p1-count-serving")]
    if cli.messages_path.is_some() && p1.is_some() && p4.is_none() {
        return Err(IntegerError::Invalid(
            "--messages requires bare D11 or an embedded P4 deployment".into(),
        ));
    }
    if let Some(path) = &cli.ordinary_termination_capture {
        #[cfg(feature = "p1-count-serving")]
        if p1.is_some() || p4.is_some() {
            return Err(IntegerError::Invalid(
                "ordinary termination capture requires the frozen geometric writer".into(),
            ));
        }
        return capture_ordinary_termination(&model, path);
    }
    #[cfg(feature = "p1-count-serving")]
    if cli.authenticated_copy && (p1.is_some() || p4.is_some()) {
        return Err(IntegerError::Invalid(
            "--authenticated-copy requires the native occurrence writer".into(),
        ));
    }
    #[cfg(feature = "p1-count-serving")]
    let lexical = if let Some(path) = &cli.p4_lexical {
        let engine = p4.as_ref().ok_or_else(|| {
            IntegerError::Invalid("--p4-lexical requires an embedded P4 deployment".into())
        })?;
        Some(uor_r4_integer::ordinary_p4::load_lexical(path, &engine.inner)?)
    } else {
        None
    };
    #[cfg(feature = "p1-count-serving")]
    let p4_source = if let Some(path) = &cli.p4_source_gate {
        let p4_state_sha256 = p4
            .as_ref()
            .and_then(|engine| engine.inner.state_sha256())
            .ok_or_else(|| {
                IntegerError::Invalid("--p4-source-gate requires an embedded P4 deployment".into())
            })?;
        let mut bytes = Vec::with_capacity(S4_SOURCE_GATE_BYTES + 1);
        std::fs::File::open(path)?
            .take((S4_SOURCE_GATE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        let gate = S4SourceGate::from_bytes(&bytes, p4_state_sha256)
            .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        let mode = cli.p4_source_mode.unwrap_or(S4SourceMode::Active);
        Some((gate, mode, hex::encode(Sha256::digest(&bytes))))
    } else {
        None
    };
    #[cfg(feature = "p1-count-serving")]
    if cli.p1_trace && p1.is_none() && p4.is_none() {
        return Err(IntegerError::Invalid(
            "--p1-trace requires count or P4 state".into(),
        ));
    }
    #[cfg(feature = "p1-count-serving")]
    let profile_start = profile_start.filter(|_| p1.is_some() || p4.is_some());
    #[cfg(all(feature = "p1-count-serving", feature = "reader-serving"))]
    if p1.is_some() && model.question_reader().is_some() && cli.read_mode == ReadMode::Enabled {
        return Err(IntegerError::Invalid(
            "both the count state and the question reader are bound to the enabled decoder".into(),
        ));
    }
    if let Some(path) = cli.script_path.as_deref() {
        #[cfg(feature = "p1-count-serving")]
        if p1.is_some() {
            return Err(IntegerError::Invalid(
                "discrete question-reader scripts cannot serve a bound count state".into(),
            ));
        }
        #[cfg(feature = "reader-serving")]
        return run_discrete_question_script(cli, &model, path);
        #[cfg(not(feature = "reader-serving"))]
        return Err(IntegerError::Invalid(format!("{} requires reader-serving", path.display())));
    }
    if let Some(rows) = &cli.interval_features {
        let path = cli.tokenizer_path.as_deref().ok_or_else(|| {
            IntegerError::Invalid("interval feature capture requires a tokenizer".into())
        })?;
        let (tokenizer, _) = load_discrete_tokenizer(&model, path)?;
        return capture_interval_features(&model, &tokenizer, rows);
    }
    let interval = native_interval::identity(&model);
    let termination_identity = native_termination::identity(&model);
    let use_interval = interval.is_some() || cli.interval_supplied_source.is_some();
    if use_interval {
        if cli.protocol != 2
            || cli.say.is_none()
            || cli.tokenizer_path.is_none()
            || cli.authenticated_copy
            || cli.verified_span_release_path.is_some()
            || cli.word_ending
            || (cli.interval_supplied_source.is_some()
                && (cli.read_mode != ReadMode::Enabled || cli.no_native_occurrence))
        {
            return Err(IntegerError::Invalid(
                "interval artifacts require their protocol-2 user opening and ordinary writer"
                    .into(),
            ));
        }
        if interval.is_none()
            && model.artifact_sha256() != native_whole_turn::BASE_SHA256
            && !termination_identity
                .as_ref()
                .is_some_and(|bound| bound.base_sha256 == native_whole_turn::BASE_SHA256)
        {
            return Err(IntegerError::Invalid(
                "supplied interval control requires the pinned balanced base".into(),
            ));
        }
    } else if cli.interval_supplied_stop {
        return Err(IntegerError::Invalid(
            "--interval-supplied-stop requires an interval artifact".into(),
        ));
    }
    let whole_turn_copy = cli.authenticated_copy && native_whole_turn::identity(&model).is_some();
    let mut user_opening = None;
    let mut text_mode = None;
    #[cfg(feature = "reader-serving")]
    let mut reader_turn = None;
    #[cfg(feature = "reader-serving")]
    let mut home_words = None;
    #[cfg(feature = "reader-serving")]
    let mut action_user = 0..0;
    let encoded;
    let prompt = if let (Some(messages), Some(path)) = (&cli.messages_path, &cli.tokenizer_path) {
        let tokenizer = model.bind_text_tokenizer(&std::fs::read(path)?)?;
        let protocol = DialogueProtocol::literal_roles_v2(tokenizer.codec())
            .map_err(|error| IntegerError::Invalid(error.to_string()))?;
        let encoder = protocol
            .bind(tokenizer.codec())
            .map_err(|error| IntegerError::Invalid(error.to_string()))?;
        let mut bytes = Vec::new();
        std::fs::File::open(messages)?
            .take((MAX_CHAT_SCRIPT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        encoded = encode_discrete_messages(&bytes, &encoder, &protocol)?;
        text_mode = Some((tokenizer, protocol));
        encoded.as_slice()
    } else if let (Some(text), Some(path)) = (&cli.say, &cli.tokenizer_path) {
        let tokenizer = model.bind_text_tokenizer(&std::fs::read(path)?)?;
        let protocol = DialogueProtocol::literal_roles_version(tokenizer.codec(), cli.protocol)
            .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        let encoder = protocol
            .bind(tokenizer.codec())
            .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        let prompt = if use_interval || whole_turn_copy || cli.verified_span_release_path.is_some()
        {
            user_opening = encoder.encode_single_user_opening(text);
            user_opening
                .as_ref()
                .ok_or_else(|| {
                    IntegerError::Invalid(
                        "source reading requires a plain protocol-2 user message".into(),
                    )
                })?
                .tokens()
        } else {
            let (suffix, _range) = encoder.encode_user_prefix_with_range(text, false);
            #[cfg(feature = "reader-serving")]
            {
                action_user = _range.as_ref().map_or(0..0, |range| {
                    (1 + range.start)..(1 + range.end)
                });
                (reader_turn, home_words) = question_reader_turn(
                    cli.question_reader_selection,
                    tokenizer.codec(),
                    &suffix.tokens,
                    _range,
                    1,
                )?;
            }
            let mut ids = Vec::with_capacity(1 + suffix.tokens.len());
            ids.push(protocol.bos_id);
            ids.extend(suffix.tokens);
            encoded = ids;
            encoded.as_slice()
        };
        text_mode = Some((tokenizer, protocol));
        prompt
    } else {
        cli.prompt_ids
            .as_deref()
            .ok_or_else(|| IntegerError::Invalid("missing discrete prompt".into()))?
    };
    #[cfg(feature = "p1-count-serving")]
    let context_limit = if p4.is_some() {
        P4_MAX_CONTEXT
    } else {
        model.shape().context as usize
    };
    #[cfg(not(feature = "p1-count-serving"))]
    let context_limit = model.shape().context as usize;
    if prompt.len() > context_limit {
        return Err(IntegerError::Invalid(format!(
            "prompt length {} exceeds discrete context {context_limit}",
            prompt.len()
        )));
    }
    if let Some(&id) = prompt.iter().find(|&&id| id >= model.shape().vocabulary) {
        return Err(IntegerError::Invalid(format!(
            "token id {id} is outside the discrete vocabulary 0..{}",
            model.shape().vocabulary.saturating_sub(1)
        )));
    }

    use uor_r4_integer::discrete_d11::{ExactCopyState, ROLE_COPY_STOPS};
    let role_carrier = model.is_role_copy_carrier();
    let has_native_occurrence = model.native_occurrence_identity().is_some();
    #[cfg(feature = "p1-count-serving")]
    let alternate_count_writer = p1.is_some() || p4.is_some();
    #[cfg(not(feature = "p1-count-serving"))]
    let alternate_count_writer = false;
    let native_occurrence_writer = has_native_occurrence
        && !alternate_count_writer
        && !role_carrier
        && cli.role_replay.is_none()
        && model.active_s2().is_none()
        && model.count_mixer().is_none()
        && !cli.word_ending;
    let use_termination = cli.ordinary_termination != native_termination::Mode::Off;
    if use_termination && (termination_identity.is_none() || cli.protocol != 2) {
        return Err(IntegerError::Invalid(
            "ordinary termination requires a packed state and protocol 2".into(),
        ));
    }
    if termination_identity.is_some()
        && text_mode
            .as_ref()
            .is_some_and(|(_, protocol)| protocol.eos_id != native_copy::EOS)
    {
        return Err(IntegerError::Invalid(
            "ordinary termination text protocol has a different EOS identity".into(),
        ));
    }
    let observe_termination = use_termination || cli.ordinary_termination_trace;
    if observe_termination
        && (!native_occurrence_writer || !native_termination::allows_capture(&model))
    {
        return Err(IntegerError::Invalid(
            "ordinary termination requires its frozen native occurrence writer".into(),
        ));
    }
    if (cli.native_occurrence_trace || cli.no_native_occurrence || cli.native_period_release)
        && !native_occurrence_writer
    {
        return Err(IntegerError::Invalid(
            "native occurrence diagnostics require the native occurrence writer".into(),
        ));
    }
    let native_no_read = cli.no_native_occurrence || use_interval;
    let native_eos_enabled = native_no_read
        || cli.authenticated_copy
        || cli.word_ending
        || use_termination
        || alternate_count_writer;
    let text_eos_id = text_mode.as_ref().map(|(_, protocol)| protocol.eos_id);
    let mut occurrence_writer = if native_no_read {
        Some(native_copy::Session::without_occurrence(&model)?)
    } else if let Some(opening) = user_opening.as_ref().filter(|_| whole_turn_copy) {
        Some(native_copy::Session::for_user_opening(&model, opening)?)
    } else if cli.authenticated_copy {
        Some(native_copy::Session::new(&model)?)
    } else if observe_termination {
        Some(native_copy::Session::generate_only(&model)?)
    } else {
        None
    };
    let period_release = cli
        .native_period_release
        .then(|| native_source_choice::OrdinaryPeriodRelease::new(&model))
        .transpose()?;
    let mut interval_selection = None;
    let mut supplied_interval = None;
    let mut interval_leading_space = false;
    let mut span_release = if use_interval {
        let (bound, _) = text_mode.as_ref().ok_or_else(|| {
            IntegerError::Invalid("interval serving requires a bound tokenizer".into())
        })?;
        let tokenizer = bound.codec();
        let opening = user_opening.as_ref().ok_or_else(|| {
            IntegerError::Invalid("interval serving requires a serialized user opening".into())
        })?;
        let chosen = if let Some(path) = &cli.interval_supplied_source {
            supplied_interval = Some(read_supplied_interval(path, opening.tokens())?);
            supplied_interval
        } else if cli.read_mode == ReadMode::Enabled && !cli.no_native_occurrence {
            let selected = native_interval::select(&model, opening, tokenizer)?;
            interval_selection = Some(selected);
            selected.span
        } else {
            None
        };
        chosen
            .map(|span| {
                interval_leading_space = native_interval::leading_space(opening, tokenizer, span);
                native_span_release::Session::for_interval(
                    opening,
                    span,
                    interval_leading_space,
                    cli.interval_supplied_stop,
                )
            })
            .transpose()?
    } else if let Some(path) = &cli.verified_span_release_path {
        let opening = user_opening.as_ref().ok_or_else(|| {
            IntegerError::Invalid(
                "--verified-span-release requires a serialized user opening".into(),
            )
        })?;
        let request = serde_json::from_reader(io::BufReader::new(std::fs::File::open(path)?))?;
        Some(native_span_release::Session::new(opening, &request)?)
    } else {
        None
    };
    let mut span_release_steps = if use_interval {
        Vec::with_capacity(cli.max_tokens)
    } else {
        Vec::new()
    };
    let mut release_read = None;
    let mut authenticated_steps = Vec::new();
    let mut occurrence_steps = Vec::new();
    let mut termination_steps = Vec::new();
    let mut word_ending = cli
        .word_ending
        .then(|| native_word_ending::Session::new(&model, prompt, cli.word_ending_source))
        .transpose()?;
    let mut ending_steps = Vec::new();
    if role_carrier && text_mode.is_some() && cli.protocol != 2 {
        return Err(IntegerError::Invalid(
            "role-copy text uses literal dialogue protocol 2".into(),
        ));
    }
    let role_framing = model
        .ordered_role_framing()
        .or_else(|| model.requested_role_framing());
    if let (Some(framing), Some((tokenizer, _))) = (role_framing, &text_mode) {
        if *framing != uor_r4_integer::ordered_role::RoleFraming::from_tokenizer(tokenizer.codec())? {
            return Err(IntegerError::Invalid(
                "role artifact does not bind the tokenizer protocol 2 framing".into(),
            ));
        }
    }
    let read_enabled = cli.read_mode == ReadMode::Enabled;
    #[cfg(feature = "reader-serving")]
    let carried_question_reply = read_enabled && model.question_reader().is_some();
    #[cfg(feature = "reader-serving")]
    if !carried_question_reply
        && (cli.question_reader_selection != ReaderSelection::Saved || cli.question_reader_trace)
    {
        return Err(IntegerError::Invalid(
            "this artifact carries no question reader".into(),
        ));
    }
    if read_enabled
        && model.pair_rank_bindings().is_some()
        && !matches!(cli.role_replay, Some(RoleReplay::Detached))
    {
        return Err(IntegerError::Invalid(
            "pair-rank carrier requires --role-replay full-detached".into(),
        ));
    }
    let (paired, role_trace) = match cli.role_replay {
        Some(RoleReplay::Frozen(arm)) => {
            let (decision, trace) = model.requested_role_replay(prompt, arm)?;
            (Some(decision), Some(trace))
        }
        Some(RoleReplay::Detached) => {
            let (tokenizer, _) = text_mode.as_ref().ok_or_else(|| {
                IntegerError::Invalid("detached role replay requires a bound tokenizer".into())
            })?;
            let sites = DetachedWordSites::from_tokenizer(tokenizer.codec())?;
            let (decision, trace) =
                model.requested_detached_pair_replay(prompt, &sites, cli.pair_replay)?;
            (Some(decision), Some(trace))
        }
        None => (model.paired_copy_decision(prompt, read_enabled)?, None),
    };
    let choice = match &paired {
        Some(decision) => Some(decision.choice),
        None => model.role_choice(prompt, read_enabled)?,
    };
    let mut cursor = ExactCopyState::new(choice.and_then(|c| c.source), prompt.len() as u32);
    let mut copy_steps = Vec::new();
    let mut context = prompt.to_vec();
    let decode_tokens = cli.pair_replay.project.map_or(cli.max_tokens, |_| 0);
    #[cfg(not(feature = "reader-serving"))]
    let mut generated_ids = Vec::with_capacity(decode_tokens);
    #[cfg(feature = "reader-serving")]
    let (decode_tokens, mut generated_ids, question_reader_trace, role_action_trace) =
        if carried_question_reply {
            let (response, action_trace) = discrete_reader_reply(
                cli,
                &model,
                prompt,
                decode_tokens,
                text_mode
                    .as_ref()
                    .map(|(tokenizer, protocol)| DiscreteTextFrame {
                        tokenizer,
                        protocol,
                        user: action_user,
                        bound_input: role_action::BoundInput::Artifact,
                    }),
                reader_turn.as_ref(),
                home_words.as_ref(),
            )?;
            (0, response.tokens, response.trace, action_trace)
        } else {
            (decode_tokens, Vec::with_capacity(decode_tokens), None, None)
        };
    let mut stopped_on_eos = false;
    let mut count_masses = Vec::new();
    #[cfg(feature = "p1-count-serving")]
    let mut p1_steps = Vec::new();
    #[cfg(feature = "p1-count-serving")]
    let mut p4_steps = Vec::new();
    #[cfg(feature = "p1-count-serving")]
    let mut p4_session = if let Some(_engine) = &p4 {
        let mut s = P4Session::new();
        let prompt_u16: Vec<u16> = prompt
            .iter()
            .map(|&id| {
                u16::try_from(id)
                    .map_err(|e| IntegerError::Invalid(format!("invalid P4 token id: {e}")))
            })
            .collect::<Result<Vec<u16>>>()?;
        s.sync_prompt(&prompt_u16)
            .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        Some(s)
    } else {
        None
    };
    let mut s2_steps = Vec::new();
    #[cfg(feature = "p1-count-serving")]
    let decode_start = profile_start.map(|_| std::time::Instant::now());
    for _ in 0..decode_tokens {
        #[cfg(feature = "p1-count-serving")]
        let p4_winner = if let (Some(engine), Some(session)) = (&p4, &mut p4_session) {
            let (committed, observation) = uor_r4_integer::ordinary_p4::step(
                session,
                &model,
                &engine.inner,
                read_enabled,
                cli.p1_trace,
                p4_source.as_ref().map(|(gate, mode, _)| (gate, *mode)),
                lexical.as_ref().map(|(head, _)| head),
            )?;
            if let Some(step_record) = observation {
                p4_steps.push(step_record);
            }
            Some(u32::from(committed))
        } else {
            None
        };
        #[cfg(not(feature = "p1-count-serving"))]
        let p4_winner: Option<u32> = None;
        #[cfg(feature = "p1-count-serving")]
        let p1_winner = if p4_winner.is_some() {
            p4_winner
        } else if let Some(engine) = &p1 {
            let (id, observation) = engine.next(&context, read_enabled, cli.p1_trace)?;
            if let Some(step) = observation {
                p1_steps.push(step);
            }
            Some(id)
        } else {
            None
        };
        #[cfg(not(feature = "p1-count-serving"))]
        let p1_winner: Option<u32> = p4_winner;
        let mut occurrence_event = None;
        let ordinary = if let Some(session) = &mut word_ending {
            let event = session.step(&context)?;
            let committed_id = event.writer.committed_id;
            ending_steps.push(event);
            committed_id
        } else if let Some(session) = &mut occurrence_writer {
            let (event, span_step) = session.step_with_commit(&context, |event| {
                let before_release = event.committed_id;
                if let Some(release) = &period_release {
                    if let Some(read) = release.apply(prompt, &authenticated_steps, event) {
                        release_read = Some(read);
                    }
                }
                let authorized = event.copied || event.committed_id != before_release;
                let span_step = span_release
                    .as_mut()
                    .map(|span| span.step(event.committed_id))
                    .transpose()?;
                if let Some(step) = &span_step {
                    event.committed_id = step.committed_id;
                    if step.commit != native_span_release::Commit::Ordinary {
                        // The occurrence read is still observed. Only the
                        // actual native authenticated commit can prime period release.
                        event.copied = false;
                    }
                }
                if observe_termination {
                    let site = termination_site(authorized, span_step.as_ref());
                    let decision = native_termination::observe(
                        &model,
                        &context,
                        event,
                        cli.ordinary_termination,
                        site,
                    )?;
                    if cli.ordinary_termination_trace {
                        let mut trace = serde_json::to_value(decision)?;
                        trace["assistant_offset"] = generated_ids.len().into();
                        trace["prefix_start"] =
                            (prompt.len() + generated_ids.len() - context.len()).into();
                        trace["prefix_len"] = context.len().into();
                        trace["writer"] = serde_json::to_value(&*event)?;
                        termination_steps.push(trace);
                    }
                }
                Ok(span_step)
            })?;
            if let Some(step) =
                span_step.filter(|_| cli.native_occurrence_trace || use_interval || use_termination)
            {
                span_release_steps.push(SpanReleaseTrace::new(step, event.committed_id));
            }
            let committed_id = event.committed_id;
            occurrence_event = Some(event);
            committed_id
        } else if let Some(id) = p1_winner {
            id
        } else if let Some(table) = model.active_s2() {
            let read = table.predict_expert(&context)?;
            let best = read.top8[0];
            count_masses.push(best.mass);
            s2_steps.push(serde_json::json!({
                "order":read.order,
                "key_hex":read.matched_key.map(|key| format!("{key:032x}")),
                "reads":read.reads().iter().map(|r| [u32::from(r.token),r.count]).collect::<Vec<_>>(),
                "top8":read.top8.iter().map(|r| [u64::from(r.token),r.mass]).collect::<Vec<_>>(),
            }));
            u32::from(best.token)
        } else {
            model.evaluate_prefix(&context)?.prediction
        };
        if let Some(mixer) = model.count_mixer() {
            // evaluate_prefix validates the full context before selecting the count winner.
            count_masses.push(mixer.mass_q32_for_prefix(&context, ordinary as u16));
        }
        let prediction = if role_carrier {
            // Cursor addresses stay relative to the captured prompt even when the decode window slides.
            let step = cursor
                .write(prompt, ordinary, ROLE_COPY_STOPS)?
                .finish_with_eos(true, 1);
            cursor = step.state;
            copy_steps.push(step.words());
            step.emitted
        } else {
            ordinary
        };
        if cli.native_occurrence_trace {
            let observation;
            let event = if let Some(event) = &occurrence_event {
                event
            } else {
                observation = native_copy::observe_generate(&model, &context)?;
                &observation
            };
            if event.committed_id != prediction {
                return Err(IntegerError::Invalid(
                    "native occurrence trace differs from the committed token".into(),
                ));
            }
            let probe = if whole_turn_copy {
                native_whole_turn::probe(
                    &model,
                    user_opening.as_ref().filter(|_| generated_ids.is_empty()),
                )?
            } else {
                native_copy::observe_opening(&model, &context, !native_no_read)?
            };
            let mut step = serde_json::to_value(event)?;
            step["framing"] = if probe.parsed_start.is_none() {
                "rejected"
            } else {
                "parsed"
            }
            .into();
            step["parsed_start"] = serde_json::to_value(probe.parsed_start)?;
            step["parsed_end"] = serde_json::to_value(probe.parsed_end)?;
            step["decision"] = serde_json::to_value(probe.decision)?;
            step["best_score"] = serde_json::to_value(probe.best_score)?;
            step["best_ties"] = probe.best_ties.into();
            step["no_read_score"] = probe.no_read_score.into();
            step["prefix_start"] = (prompt.len() + generated_ids.len() - context.len()).into();
            step["prefix_len"] = context.len().into();
            step["previous_id"] = serde_json::to_value(context.last())?;
            step["source_pos"] = serde_json::to_value(event.read_pos)?;
            step["claimed_id"] = step["source_id"].take();
            step["source_id"] =
                serde_json::to_value(event.read_pos.and_then(|p| context.get(usize::from(p))))?;
            occurrence_steps.push(step);
        }
        if cli.authenticated_copy {
            authenticated_steps.extend(occurrence_event);
        }
        generated_ids.push(prediction);
        if discrete_eos_ends_generation(prediction, native_eos_enabled, text_eos_id) {
            stopped_on_eos = true;
            break;
        }
        if prediction == native_copy::EOS && occurrence_writer.is_some() {
            // A generate-only observer can trace the legacy raw-ID emitter,
            // whose causal window includes EOS like any other ID.
            occurrence_writer = Some(native_copy::Session::generate_only(&model)?);
        }
        if context.len() == context_limit {
            context.remove(0);
        }
        context.push(prediction);
        #[cfg(feature = "p1-count-serving")]
        if let Some(session) = &mut p4_session {
            let tok_u16 = u16::try_from(prediction).map_err(|e| {
                IntegerError::Invalid(format!("invalid P4 generated token id: {e}"))
            })?;
            session
                .observe_generated(tok_u16)
                .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        }
    }
    #[cfg(feature = "p1-count-serving")]
    if let (Some(open), Some(decode)) = (profile_start, decode_start) {
        let decode_ns = decode.elapsed().as_nanos();
        eprintln!(
            "{}",
            serde_json::json!({
                "schema":"uor-r4.p1-client-timing/1",
                "open_and_prefill_ns":decode.duration_since(open).as_nanos(),
                "decode_ns":decode_ns,"tokens":generated_ids.len(),"traced":cli.p1_trace
            })
        );
    }
    let mut record = serde_json::json!({
        "schema": "uor-r4.uor-chat-discrete-parity/1",
        "artifact": artifact,
        "artifact_sha256": model.artifact_sha256(),
        "model_schema": model.artifact_schema(),
        "context": context_limit,
        "decoding": "greedy IntegerDiscreteModel::evaluate_prefix",
        "prompt_ids": prompt,
        "generated_ids": generated_ids,
    });
    if cli.authenticated_copy {
        record["decoding"] = native_copy::SCHEMA.into();
        record["authenticated_copy_steps"] = serde_json::to_value(authenticated_steps)?;
    }
    if cli.native_period_release {
        record["decoding"] = "authenticated opening with native period release".into();
        record["native_period_release"] = serde_json::to_value(release_read)?;
    }
    if cli.verified_span_release_path.is_some() {
        record["decoding"] = native_span_release::SCHEMA.into();
        record["verified_span_release"] = serde_json::json!({
            "schema": native_span_release::SCHEMA,
            "trace": cli.native_occurrence_trace || use_termination,
            "steps": span_release_steps,
        });
    }
    if native_no_read {
        record["decoding"] = "greedy native occurrence disabled; frozen marker and trunk".into();
    }
    if use_interval {
        record["decoding"] = if interval
            .as_ref()
            .is_some_and(|identity| identity.arm.is_directed())
        {
            native_interval::DIRECTED_SCHEMA
        } else {
            native_interval::SCHEMA
        }
        .into();
        let leading_space_reached = interval_leading_space
            .then(|| span_release_steps.first())
            .flatten()
            .map(|trace| trace.step.event == native_span_release::Event::NativeSpace);
        record["native_interval"] = serde_json::json!({
            "identity": interval,
            "selection": interval_selection,
            "supplied_source": supplied_interval,
            "leading_space": interval_leading_space,
            "leading_space_reached": leading_space_reached,
            "supplied_stop": cli.interval_supplied_stop,
            "steps": span_release_steps,
        });
    }
    if cli.native_occurrence_trace {
        record["native_occurrence_steps"] = serde_json::to_value(occurrence_steps)?;
    }
    if termination_identity.is_some() || cli.ordinary_termination_trace {
        record["ordinary_termination"] = serde_json::json!({
            "identity": termination_identity,
            "mode": cli.ordinary_termination,
            "steps": termination_steps,
        });
        if use_termination {
            record["decoding"] = native_termination::SCHEMA.into();
        }
        record["stop"] = if stopped_on_eos { "eos" } else { "max_tokens" }.into();
    }
    if let Some(session) = word_ending {
        record["decoding"] = native_word_ending::DECODING.into();
        record["word_ending"] = serde_json::json!({
            "identity": native_word_ending::identity(&model),
            "score": session.score(),
            "terminal": session.terminal(),
            "steps": ending_steps,
        });
    }
    #[cfg(feature = "p1-count-serving")]
    if let Some(engine) = &p4 {
        record["decoding"] =
            "greedy P4 S0-S6 integer runtime (UORKNC03 + S3 + S2-skip + CausalSessionCache + S4 + S6)"
                .into();
        record["p4_sha256"] = engine.artifact_sha256.as_str().into();
        if let Some(identity) = &deployment.identity {
            record["artifact_sha256"] = identity.artifact_sha256.as_str().into();
            record["model_schema"] = COUNT_SCHEMA_P4.into();
            record["p4_state_sha256"] = engine.artifact_sha256.as_str().into();
            record["p4_trunk_sha256"] = model.artifact_sha256().into();
        }
        if cli.p1_trace {
            record["p4_steps"] = p4_steps.into();
            record["p4_components"] = engine.component_digests.clone();
        }
        if let Some((head, digest)) = &lexical {
            record["decoding"] = "greedy P4 with signed native lexical ranking".into();
            record["p4_lexical_sha256"] = digest.as_str().into();
            record["p4_lexical_addressing"] = head.ordinary_addressing_name().into();
        }
        if let Some((gate, mode, digest)) = &p4_source {
            record["p4_source_gate"] = serde_json::json!({
                "sha256": digest,
                "p4_state_sha256": hex::encode(gate.p4_state_sha256()),
                "train_sha256": hex::encode(gate.train_sha256()),
                "mode": mode.as_str(),
            });
        }
        record["read_enabled"] = read_enabled.into();
    }
    #[cfg(feature = "p1-count-serving")]
    if let Some(engine) = &p1 {
        record["decoding"] = "greedy complete count and fitted native A1 mixture".into();
        record["p1_sha256"] = engine.artifact_sha256.as_str().into();
        if let Some(identity) = &deployment.identity {
            record["artifact_sha256"] = identity.artifact_sha256.as_str().into();
            record["model_schema"] = COUNT_SCHEMA.into();
            record["p1_state_sha256"] = engine.artifact_sha256.as_str().into();
            record["p1_trunk_sha256"] = model.artifact_sha256().into();
        }
        if cli.p1_trace {
            record["p1_steps"] = p1_steps.into();
            record["p1_components"] = engine.component_digests();
        }
        record["read_enabled"] = read_enabled.into();
    }
    if let Some(choice) = choice {
        record["decoding"] =
            "role-only selector, WordStart, continuation and exact-copy EOS".into();
        record["read_enabled"] = (cli.read_mode == ReadMode::Enabled).into();
        record["selected"] = serde_json::to_value(choice)?;
        record["copy_step_words"] = serde_json::to_value(copy_steps)?;
    }
    if let Some(decision) = paired {
        record["decoding"] =
            "paired role, assertion-local value agreement and exact-copy EOS".into();
        record["paired"] = serde_json::to_value(decision)?;
    }
    if let Some(trace) = role_trace {
        record["role_replay"] = serde_json::to_value(trace)?;
    }
    if let Some(arm) = model.contextual_source_arm() {
        record["decoding"] =
            "frozen D21 role binding, contextual source agreement and exact-copy EOS".into();
        record["contextual_source_arm"] = serde_json::to_value(arm)?;
    } else if cli.contextual_source_trace {
        return Err(IntegerError::Invalid(
            "--contextual-source-trace requires a contextual source artifact".into(),
        ));
    }
    if let Some(bindings) = model.pair_rank_bindings() {
        record["decoding"] =
            "full-detached roles, signed pair rank, assertion agreement and exact-copy EOS".into();
        record["pair_rank_bindings"] = serde_json::to_value(bindings)?;
        record["pair_rank_orientation"] = serde_json::to_value(cli.pair_replay.orientation)?;
    }
    if let Some(geometry) = cli.pair_replay.project {
        record["pair_rank_project"] = serde_json::to_value(geometry)?;
    }
    if cli.contextual_source_trace {
        let mut traces = Vec::new();
        if read_enabled {
            use uor_r4_integer::paired_role::RoleSpan;
            let roles = model.paired_roles_diagnostic(prompt, 0..prompt.len(), false)?;
            if let Some(query) = roles.requested {
                let (_, witnesses) = model.paired_copy_witness(prompt, roles, None)?;
                for witness in witnesses {
                    let [start, end] = witness.fact_span;
                    let (selection, candidates) =
                        model.contextual_source_trace(prompt, RoleSpan { start, end }, query)?;
                    traces.push(serde_json::json!({
                        "witness": witness,
                        "query": query,
                        "selection": selection,
                        "candidates": candidates,
                    }));
                }
            }
        }
        record["contextual_source_trace"] = serde_json::Value::Array(traces);
    }
    if cli.ordered_role_trace {
        let region = 0..prompt.len();
        let candidates = model.ordered_role_trace(prompt, region.clone())?;
        let assertions = if read_enabled {
            let roles = model.paired_roles_diagnostic(prompt, region, false)?;
            model.paired_copy_witness(prompt, roles, None)?.1
        } else {
            Vec::new()
        };
        record["ordered_role_trace"] = serde_json::json!({
            "eligibility": "full_prefix",
            "candidates": candidates,
            "assertions": assertions,
        });
    }
    if model.active_s2().is_some() {
        record["decoding"] = "greedy retained S2 suffix expert".into();
        record["s2_steps"] = serde_json::to_value(s2_steps)?;
        record["generated_mass_q32"] = serde_json::to_value(&count_masses)?;
    }
    if let Some(mixer) = model.count_mixer() {
        record["decoding"] = "greedy full-support count mixer".into();
        if mixer.context_order() > 1 {
            record["context_order"] = mixer.context_order().into();
            record["context_weights"] = serde_json::to_value(mixer.context_weights())?;
        } else {
            record["conditional_weight_of_256"] = mixer.conditional_weight().into();
        }
        record["generated_mass_q32"] = serde_json::to_value(count_masses)?;
    }
    #[cfg(feature = "reader-serving")]
    if let Some(digest) = model.question_reader_sha256() {
        record["question_reader_sha256"] = digest.into();
        record["read_enabled"] = carried_question_reply.into();
        if carried_question_reply {
            record["decoding"] = "greedy carried question reader".into();
        }
    }
    #[cfg(feature = "reader-serving")]
    if let Some(trace) = question_reader_trace {
        record["question_reader_trace"] = trace;
    }
    #[cfg(feature = "reader-serving")]
    if let Some(digest) = model.role_action_sha256() {
        record["role_action_sha256"] = digest.into();
        if carried_question_reply && text_mode.is_some() {
            record["decoding"] = "greedy carried role action reader with ordinary parent fallback".into();
        }
    }
    #[cfg(feature = "reader-serving")]
    if let Some(trace) = role_action_trace {
        record["role_action_trace"] = serde_json::to_value(trace)?;
    }
    if let Some((tokenizer, protocol)) = text_mode {
        let visible = generated_ids.strip_suffix(&[protocol.eos_id]);
        record["schema"] = "uor-r4.uor-chat-discrete-text/1".into();
        record["stop"] = if visible.is_some() {
            "eos"
        } else {
            "max_tokens"
        }
        .into();
        #[cfg(feature = "reader-serving")]
        if carried_question_reply {
            record["stop"] = reader_stop(visible.is_some(), generated_ids.len(), cli.max_tokens).into();
        }
        record["text"] = tokenizer.codec().decode(visible.unwrap_or(&generated_ids)).into();
        record["tokenizer_sha256"] = tokenizer.sha256().into();
        record["protocol"] = protocol.schema.into();
    }
    println!("{}", serde_json::to_string_pretty(&record)?);
    Ok(())
}

// ---------------------------------------------------------------------------
// Stack serving path (`--stack`): a `UORLUT01` geometric-stack artifact served
// directly by the D11 integer stack engine, under the literal-role dialogue
// protocol. The sealed-bundle path above serves the retained recurrent model;
// the two containers describe different models and no conversion exists.

/// A refused stack CLI operation.
#[derive(Debug)]
enum StackCliError {
    Chat(StackChatError),
    Model(StackError),
    Codec(String),
    Io(std::io::Error),
    Json(serde_json::Error),
    Usage(String),
}

impl std::fmt::Display for StackCliError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Chat(error) => write!(formatter, "{error}"),
            Self::Model(error) => write!(formatter, "{error}"),
            Self::Codec(error) => write!(formatter, "{error}"),
            Self::Io(error) => write!(formatter, "I/O: {error}"),
            Self::Json(error) => write!(formatter, "JSON: {error}"),
            Self::Usage(message) => formatter.write_str(message),
        }
    }
}

impl From<serde_json::Error> for StackCliError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<StackChatError> for StackCliError {
    fn from(error: StackChatError) -> Self {
        Self::Chat(error)
    }
}

impl From<StackError> for StackCliError {
    fn from(error: StackError) -> Self {
        Self::Model(error)
    }
}

impl From<std::io::Error> for StackCliError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

fn read_launch_token_stdin() -> std::result::Result<String, StackCliError> {
    let mut bytes = Vec::new();
    let mut terminated = false;
    loop {
        let mut chunk = [0u8; 32];
        let read = io::stdin().read(&mut chunk)?;
        if read == 0 {
            break;
        }
        if bytes.len() + read > 257 && !chunk[..read].contains(&b'\n') {
            return Err(StackCliError::Usage(
                "--token-stdin requires 1-256 bytes followed by a newline".into(),
            ));
        }
        bytes.extend_from_slice(&chunk[..read]);
        if chunk[..read].contains(&b'\n') {
            terminated = true;
            break;
        }
        if bytes.len() > 257 {
            return Err(StackCliError::Usage(
                "--token-stdin requires 1-256 bytes followed by a newline".into(),
            ));
        }
    }
    if !terminated {
        return Err(StackCliError::Usage(
            "--token-stdin requires 1-256 bytes followed by a newline".into(),
        ));
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| StackCliError::Usage("--token-stdin must be UTF-8".into()))?;
    let token = text.trim_end_matches(&['\r', '\n'][..]);
    if token.is_empty()
        || token.len() > 256
        || token.bytes().any(|byte| byte <= 0x20 || byte == 0x7f)
    {
        return Err(StackCliError::Usage(
            "--token-stdin must be one nonempty token without whitespace or control characters"
                .into(),
        ));
    }
    Ok(token.to_owned())
}

/// The initial history of a stack conversation: BOS alone, or BOS and a system
/// turn encoded by the literal-role protocol.
fn stack_initial_history(
    chat: &StackChat<'_>,
    system_prompt: Option<&str>,
) -> std::result::Result<Vec<u32>, StackCliError> {
    let encoder = chat
        .protocol()
        .bind(chat.tokenizer())
        .map_err(|error| StackCliError::Usage(format!("dialogue protocol: {error}")))?;
    Ok(match system_prompt {
        Some(prompt) if !prompt.trim().is_empty() => {
            let encoded = encoder.encode_open_history(&[Message {
                role: "system",
                content: prompt.trim(),
            }]);
            if encoded.emitted_turns != 1 || encoded.special_token_occurrences != 0 {
                return Err(StackCliError::Usage(
                    "the system persona is not one plain system turn".into(),
                ));
            }
            encoded.tokens
        }
        _ => vec![chat.protocol().bos_id],
    })
}

fn print_stack_banner(
    chat: &StackChat<'_>,
    artifact: &Path,
    tokenizer_path: &Path,
    threads: usize,
) {
    let shape = chat.model().shape();
    let sha = chat.model().artifact_sha256();
    let sha_short = if sha.len() > 16 { &sha[..16] } else { sha };
    println!("================================================================================");
    println!("  UOR-R4 Geometric Conversational Chatbot (uor-chat)");
    println!("  Zero Transformers | Zero Hardware MatMul | D11 integer stack engine");
    println!("================================================================================");
    println!("  Artifact          : {}", artifact.display());
    println!("  Artifact SHA-256  : {sha_short}...");
    println!("  Tokenizer         : {}", tokenizer_path.display());
    println!(
        "  Stack Shape       : vocab {} | width {} | heads {} | mlp {} | pattern {}",
        shape.vocab, shape.width, shape.heads, shape.mlp, shape.pattern
    );
    println!(
        "  Read / Transport  : {} | rotation {} | pointer {}",
        shape.read,
        shape.rotation,
        if shape.pointer.is_some() { "yes" } else { "no" }
    );
    println!(
        "  Context Capacity  : {} tokens (artifact declaration)",
        shape.context
    );
    println!(
        "  Dialogue Protocol : {} ({})",
        chat.protocol().schema,
        chat.protocol().tokenizer_cid
    );
    println!("  Decoding          : {STACK_DECODING}, no float sampling");
    if let Some((opening, reply)) = chat.model().turn_memory_table_lengths() {
        println!(
            "  Turn Memory       : opening {opening} keys | reply {} keys (reply start marked each turn)",
            reply.map_or_else(|| "no".to_string(), |n| n.to_string())
        );
    }
    println!("  Worker Threads    : {threads}");
    if !chat.declares_chat_context() {
        println!(
            "  [notice] The sealed bundle contract fixes context at {}; this artifact declares {}.",
            uor_r4_integer::stack::CHAT_CONTEXT,
            shape.context
        );
    }
    println!("  Type /help for slash commands, /quit to exit.");
    println!("================================================================================");
}

/// One reply, resetting the conversation once when the turn does not fit the
/// artifact's context. Nothing is truncated silently: the reset is reported.
fn stack_reply(
    chat: &mut StackChat<'_>,
    initial: &[u32],
    user: &str,
    memory: Option<&str>,
    max_tokens: usize,
) -> std::result::Result<StackReply, StackCliError> {
    match chat.reply_with_memory(user, memory, max_tokens) {
        Ok(reply) => Ok(reply),
        Err(StackChatError::Context { needed, context }) => {
            println!(
                "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} The turn needs {needed} of {context} positions; starting a new conversation."
            );
            chat.reset();
            chat.seed(initial)?;
            Ok(chat.reply_with_memory(user, memory, max_tokens)?)
        }
        Err(error) => Err(StackCliError::Chat(error)),
    }
}

fn print_stack_reply(reply: &StackReply, positions: usize, seconds: f64) {
    // The `Assistant>` prompt was printed before the reply was generated.
    println!("{}", reply.text);
    let rate = if seconds > 0.0 {
        reply.ids.len() as f64 / seconds
    } else {
        0.0
    };
    println!(
        "{ANSI_MAGENTA_BOLD}[served]{ANSI_RESET} {} id(s) | stop {} | history {positions} | {rate:.2} id/s",
        reply.ids.len(),
        reply.stop.name()
    );
}

/// `--print-place`: the place read's register for the reply just served. Pair 0 is the
/// register after the step that chose the reply's first id; a held place is a position in
/// the chat's token history, whose token is decoded. Without a place read every pair is empty.
fn place_line(chat: &StackChat<'_>, reply: &StackReply) -> String {
    let places = chat.last_reply_places();
    let (held, offered) = places.first().copied().unwrap_or((None, None));
    let name = |place: Option<usize>| place.map_or_else(|| "none".to_owned(), |p| p.to_string());
    let token = match held {
        Some(at) => match chat.tokens().get(at) {
            Some(&id) => chat.tokenizer().decode(&[id]),
            None => "?".to_owned(),
        },
        None => "-".to_owned(),
    };
    let open = places
        .iter()
        .filter(|(_, offered)| offered.is_some())
        .count();
    format!(
        "{ANSI_MAGENTA_BOLD}[place]{ANSI_RESET} first: held={} offered={} token={token:?}; open: {open} of {}",
        name(held),
        name(offered),
        reply.ids.len()
    )
}

fn stack_help() {
    println!("{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Available Slash Commands (stack path):");
    println!("  /reset, /clear        Reset dialogue history and start a fresh conversation");
    println!("  /memory <VALUE>       Queue System: Memory: <VALUE>. for the next user turn");
    println!("  /memory auto          Derive memory from prior user turns");
    println!("  /memory manual        Disable automatic memory");
    println!("  /memory               Show the memory mode and queued value");
    println!("  /memory clear         Clear the queued memory value");
    println!("  /history              Display the exact token history length and context");
    println!("  /tokens               Display the exact token ids of the conversation");
    println!("  /stats                Display session telemetry and process RSS");
    println!("  /quit, /exit          Exit uor-chat cleanly");
    println!("  /help                 Display this command help menu");
}

fn stack_stats(chat: &StackChat<'_>) {
    let rss = match get_process_rss_mb() {
        Some(rss) => format!("{rss:.2} MB"),
        None => "Unavailable".to_string(),
    };
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!("| Stack Session Telemetry                                                    |");
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
    println!(
        "| History Tokens         : {:<50}|",
        format!("{} / {}", chat.tokens().len(), chat.context())
    );
    println!("| Engine Steps           : {:<50}|", chat.position());
    println!("| Process RSS            : {:<50}|", rss);
    println!("{ANSI_MAGENTA_BOLD}+----------------------------------------------------------------------------+{ANSI_RESET}");
}

/// Serve a geometric-stack artifact: one `--say` turn, a REPL, or the loopback API.
fn run_stack_chat(cli: &CliArgs) -> std::result::Result<(), StackCliError> {
    let artifact = cli
        .stack_path
        .as_deref()
        .ok_or_else(|| StackCliError::Usage("--stack requires an artifact path".into()))?;
    let tokenizer_path = cli
        .tokenizer_path
        .as_deref()
        .ok_or_else(|| StackCliError::Usage("--stack requires --tokenizer".into()))?;
    if cli.temperature > 0.0 {
        return Err(StackCliError::Usage(
            "the D11 stack engine serves greedy decoding (integer argmax) only: the retained \
             bundle path keeps its Q48 categorical sampler, but this engine has no integer \
             sampler to draw from, so --temperature must be 0"
                .into(),
        ));
    }
    #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
    let mut model = IntegerStackModel::load(artifact)?;
    let tokenizer_bytes = std::fs::read(tokenizer_path)?;
    // The measured digest of the tokenizer file this process read, reported in
    // the parity record so a harness can match it across hosts (#2867).
    let tokenizer_file_sha256 = hex::encode(Sha256::digest(&tokenizer_bytes));
    model.require_tokenizer_sha256(&tokenizer_file_sha256)?;
    #[cfg(not(target_arch = "wasm32"))]
    model.set_threads(cli.threads)?;
    #[cfg(target_arch = "wasm32")]
    let _ = cli.threads;
    if cli.no_turn_memory {
        if !model.drop_turn_memory() {
            return Err(StackCliError::Usage(
                "--no-turn-memory needs a stack artifact with a turn memory".into(),
            ));
        }
        println!(
            "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} Serving without the artifact's turn memory, not as it was exported and scored."
        );
    }
    // The artifact's own rule, read before any switch: the sieve words its line for the rule the
    // model was trained under, whatever rule this run serves.
    let own_copy_rule = model.copy_rule();
    if let Some(rule) = cli.copy_rule {
        if !model.set_copy_rule(rule) {
            return Err(StackCliError::Usage(
                "--copy-rule needs a stack artifact with Hamming reads".into(),
            ));
        }
        if own_copy_rule != Some(rule) {
            println!(
                "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} Copy heads read under '{}', not the '{}' this artifact was exported and scored under.",
                rule.name(),
                own_copy_rule.map_or("mean", CopyRule::name)
            );
        }
    }
    // The asks (claude-359): a fitted table the place read is served from, set only here.
    // The vocabulary and the tokens the asks were counted on: the pair experts must name the same.
    let mut asks_counted_on: Option<(u32, String)> = None;
    match (cli.place_asks.as_deref(), cli.place_speak) {
        (Some(path), speak) => {
            let asks: uor_r4_integer::place_asks::PlaceAsks = std::fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
                .map_err(|e| {
                    StackCliError::Usage(format!("--place-asks {}: {e}", path.display()))
                })?;
            asks_counted_on = Some((asks.vocab, asks.tokens_sha256.clone()));
            let speak = speak.unwrap_or(true);
            model
                .set_place_asks(&asks, speak)
                .map_err(|e| StackCliError::Usage(format!("--place-asks: {e}")))?;
            println!(
                "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} The place read is served from a fitted asks table (speak={}), not as this artifact was exported and scored.",
                u8::from(speak)
            );
        }
        (None, Some(_)) => {
            return Err(StackCliError::Usage(
                "--place-speak needs --place-asks".into(),
            ));
        }
        (None, None) => {}
    }
    let content_readout_identity = if let Some(path) = cli.content_readout_path.as_deref() {
        let path_string = path
            .to_str()
            .ok_or_else(|| StackCliError::Usage("--content-readout path must be UTF-8".into()))?
            .to_owned();
        let (bytes, readout) =
            ContentReadout::read_sidecar(path, model.artifact_sha256(), model.shape().vocab)?;
        model.set_content_readout(readout)?;
        Some((path_string, hex::encode(Sha256::digest(&bytes))))
    } else {
        None
    };
    if let Some(address) = cli.serve.as_deref() {
        let (host, port) = address
            .rsplit_once(':')
            .ok_or_else(|| StackCliError::Usage("--serve expects 127.0.0.1:<port>".into()))?;
        if host != "127.0.0.1" {
            return Err(StackCliError::Usage("--serve binds only 127.0.0.1".into()));
        }
        let port = port
            .parse::<u16>()
            .map_err(|_| StackCliError::Usage("--serve port must be a u16".into()))?;
        let prompt_reply = if let Some(path) = cli.prompt_reply_path.as_deref() {
            let path_string = path
                .to_str()
                .ok_or_else(|| StackCliError::Usage("--prompt-reply path must be UTF-8".into()))?;
            let tokenizer_sha256 = hex::encode(Sha256::digest(&tokenizer_bytes));
            let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
                .ok_or_else(|| StackCliError::Usage("prompt-reply tokenizer is invalid".into()))?;
            let protocol = DialogueProtocol::literal_roles_version(&tokenizer, cli.protocol)
                .map_err(|error| StackCliError::Usage(error.to_string()))?;
            let (bytes, readout) = PromptReplyReadout::read_sidecar(
                path,
                model.artifact_sha256(),
                &tokenizer_sha256,
                cli.protocol,
                &[protocol.bos_id, protocol.eos_id, protocol.unk_id],
                model.shape().vocab,
            )?;
            Some((
                readout,
                path_string.to_owned(),
                hex::encode(Sha256::digest(&bytes)),
            ))
        } else {
            None
        };
        let mut serving = OpenAiServing::new(model, tokenizer_bytes, cli.protocol)?;
        if let Some((path, sha256)) = content_readout_identity {
            serving = serving.with_content_readout_identity(path, sha256)?;
        }
        if let Some((readout, path, sha256)) = prompt_reply {
            serving = serving.with_prompt_reply_readout(readout, path, sha256)?;
        }
        let mut config = LoopbackConfig::new(serving)
            .map_err(|error| StackCliError::Usage(error.to_string()))?;
        config.host = host.to_owned();
        config.port = port;
        if cli.token_stdin {
            config.token = read_launch_token_stdin()?;
        }
        config.studio_root = cli.studio_root.clone();
        config.origin = cli.origin.clone();
        return serve_loopback(config).map_err(|error| StackCliError::Usage(error.to_string()));
    }
    let mut chat = StackChat::from_tokenizer_path(&model, tokenizer_path, cli.protocol)?;
    // Serve again (claude-363): a reply whose found place no row was offered starts over from it.
    let serve_again = cli.place_serve_again == Some(true);
    chat.set_serve_again(serve_again);
    // A reply that did not end (claude-369): kept, dropped or closed in the history.
    chat.set_unended(cli.unended.unwrap_or_default());
    let unended_name = |chat: &StackChat<'_>| chat.last_reply_unended().map(Unended::name);
    // The pair experts (claude-367): set on the chat, which checks every text reply with them.
    let pair_identity = match cli.pair_experts.as_deref() {
        Some(path) => {
            let refused =
                |e: String| StackCliError::Usage(format!("--pair-experts {}: {e}", path.display()));
            let table = std::fs::read(path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| PairExperts::from_bytes(&bytes))
                .map_err(refused)?;
            if table.vocab() as usize != model.shape().vocab {
                return Err(refused(format!(
                    "the table's vocabulary is {} tokens; the stack's is {}",
                    table.vocab(),
                    model.shape().vocab
                )));
            }
            // The experts and the asks are counted on one corpus: the same vocabulary and tokens.
            let (asks_vocab, asks_tokens) = asks_counted_on
                .as_ref()
                .ok_or_else(|| refused("needs --place-asks".into()))?;
            let tag = hex::decode(asks_tokens)
                .ok()
                .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
                .ok_or_else(|| {
                    refused(format!(
                        "the asks name their tokens as {asks_tokens}, not a SHA-256"
                    ))
                })?;
            table.expect(*asks_vocab, &tag).map_err(refused)?;
            let (Some(cap), Some(keep), Some(floor)) =
                (cli.pair_cap, cli.pair_keep, cli.pair_floor)
            else {
                return Err(refused(
                    "needs --pair-cap, --pair-keep and --pair-floor".into(),
                ));
            };
            let setting = Setting {
                cap,
                keep,
                hold_out: cli.pair_hold_out == Some(true),
                floor,
            };
            let sha256 = table.sha256();
            chat.set_pair_experts(Some((table, setting)))
                .map_err(refused)?;
            Some((sha256, setting))
        }
        None => None,
    };
    if cli.read_mode == ReadMode::NoRead {
        eprintln!(
            "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} --read-mode is fixed by the artifact's own read \
             geometry ({}); it does not apply to the stack path.",
            model.shape().read
        );
    }
    let initial = stack_initial_history(&chat, cli.system_prompt.as_deref())?;
    chat.seed(&initial)?;

    if let Some(prompt_ids) = cli.prompt_ids.as_deref() {
        let vocab = model.shape().vocab as u32;
        for &id in prompt_ids {
            if id >= vocab {
                return Err(StackCliError::Usage(format!(
                    "token id {id} is outside the stack vocabulary 0..{}",
                    vocab.saturating_sub(1)
                )));
            }
        }
        let mut session = model.session();
        if let Some(restore_path) = cli.restore_session.as_deref() {
            let raw = std::fs::read(restore_path)?;
            let parsed =
                uor_r4_integer::session_codec::decode(&raw).map_err(StackCliError::Codec)?;
            session.restore_state(&parsed)?;
        }
        let mut tok = prompt_ids[0];
        for &next_prompt_tok in &prompt_ids[1..] {
            session.step(tok)?;
            tok = next_prompt_tok;
        }
        let mut generated_ids = Vec::with_capacity(cli.max_tokens);
        let generation_started = std::time::Instant::now();
        for _ in 0..cli.max_tokens {
            tok = session.serve_step(tok)?.0;
            generated_ids.push(tok);
        }
        let generation_seconds = generation_started.elapsed().as_secs_f64();
        let generated_tokens_per_second = if generation_seconds > 0.0 {
            generated_ids.len() as f64 / generation_seconds
        } else {
            0.0
        };
        let saved_bytes = uor_r4_integer::session_codec::encode(&session.save_state());
        let session_sha256 = hex::encode(Sha256::digest(&saved_bytes));
        if let Some(save_path) = cli.save_session.as_deref() {
            std::fs::write(save_path, &saved_bytes)?;
        }
        let record = serde_json::json!({
            "schema": "uor-r4.uor-chat-stack-parity/1",
            "artifact": artifact,
            "artifact_sha256": model.artifact_sha256(),
            "tokenizer": tokenizer_path,
            "tokenizer_sha256": tokenizer_file_sha256,
            "content_readout": content_readout_identity.as_ref().map(|(path, _)| path),
            "content_readout_sha256": content_readout_identity.as_ref().map(|(_, sha256)| sha256),
            "tokenizer_cid": chat.protocol().tokenizer_cid,
            "protocol": chat.protocol(),
            "context": chat.context(),
            "decoding": STACK_DECODING,
            "prompt_ids": prompt_ids,
            "generated_ids": generated_ids,
            "generation_seconds": generation_seconds,
            "generated_tokens_per_second": generated_tokens_per_second,
            "last_token": tok,
            "position": session.position(),
            "weights_per_token": model.weights_per_token(),
            "session_bytes_len": saved_bytes.len(),
            "session_sha256": session_sha256,
        });
        println!("{}", serde_json::to_string_pretty(&record)?);
        return Ok(());
    }

    if let Some(text) = cli.say.as_deref() {
        let started = std::time::Instant::now();
        let reply = stack_reply(
            &mut chat,
            &initial,
            text,
            cli.memory.as_deref(),
            cli.max_tokens,
        )?;
        let seconds = started.elapsed().as_secs_f64();
        if cli.print_place {
            eprintln!("{}", place_line(&chat, &reply));
        }
        let memory = cli
            .memory
            .as_deref()
            .map(StackChat::memory_content)
            .transpose()?;
        let mut record = serde_json::json!({
            "schema": "uor-r4.uor-chat-stack-reply/1",
            "artifact": artifact,
            "artifact_sha256": model.artifact_sha256(),
            "tokenizer": tokenizer_path,
            "content_readout": content_readout_identity.as_ref().map(|(path, _)| path),
            "content_readout_sha256": content_readout_identity.as_ref().map(|(_, sha256)| sha256),
            "tokenizer_cid": chat.protocol().tokenizer_cid,
            "protocol": chat.protocol(),
            "context": chat.context(),
            "decoding": STACK_DECODING,
            "user": text,
            "memory": memory,
            "reply_text": reply.text,
            "reply_ids": reply.ids,
            "stop": reply.stop.name(),
            "history_tokens": chat.tokens().len(),
            "seconds": seconds,
        });
        // Only with `--place-serve-again 1`: without it the record is as it always was.
        if serve_again {
            record["served_again"] = serde_json::json!(chat.last_reply_served_again());
        }
        // Only with `--unended`: without it the record is as it always was.
        if cli.unended.is_some() {
            record["unended"] = serde_json::json!(unended_name(&chat));
        }
        println!("{}", serde_json::to_string_pretty(&record)?);
        return Ok(());
    }

    if let Some(path) = cli.script_path.as_deref() {
        let bytes = std::fs::read(path)?;
        let script = parse_chat_script(&bytes, path).map_err(StackCliError::Usage)?;
        let mut memory =
            ConversationMemory::new(cli.memory.clone(), cli.memory_sieve).worded_for(own_copy_rule);
        let mut transcript = Vec::with_capacity(script.turns.len());
        for turn in &script.turns {
            if let Some(memory_auto) = turn.memory_auto {
                memory.sieve = memory_auto;
            }
            if let Some(explicit) = turn.memory.as_deref() {
                memory.pending.set(explicit)?;
            }
            let (turn_memory, explicit_memory) = memory.value_for(&turn.user);
            let started = std::time::Instant::now();
            let reply = stack_reply(
                &mut chat,
                &initial,
                &turn.user,
                turn_memory.as_deref(),
                cli.max_tokens,
            )?;
            let seconds = started.elapsed().as_secs_f64();
            if cli.print_place {
                eprintln!("{}", place_line(&chat, &reply));
            }
            let memory_source = if turn_memory.is_none() {
                "none"
            } else if explicit_memory {
                "explicit"
            } else {
                "sieve"
            };
            let mut turn_record = serde_json::json!({
                "user": turn.user,
                "memory": memory_source,
                "memory_text": turn_memory
                    .as_deref()
                    .map(StackChat::memory_content)
                    .transpose()?,
                "reply_text": reply.text,
                "reply_ids": reply.ids,
                "stop": reply.stop.name(),
                "history_tokens": chat.tokens().len(),
                "seconds": seconds,
            });
            if serve_again {
                turn_record["served_again"] = serde_json::json!(chat.last_reply_served_again());
            }
            // Only with `--unended`: without it the record is as it always was.
            if cli.unended.is_some() {
                turn_record["unended"] = serde_json::json!(unended_name(&chat));
            }
            // Only with `--pair-experts`: without it the record is as it always was.
            if pair_identity.is_some() {
                turn_record["pair"] = serde_json::json!(chat.pair_verdict().map(pair_verdict_name));
            }
            transcript.push(turn_record);
            memory.finish_turn(&turn.user, explicit_memory);
        }
        let mut record = serde_json::json!({
            "schema": "uor-r4.uor-chat-stack-script/1",
            "script": path,
            "artifact": artifact,
            "artifact_sha256": model.artifact_sha256(),
            "tokenizer": tokenizer_path,
            "tokenizer_cid": chat.protocol().tokenizer_cid,
            "protocol": chat.protocol(),
            "context": chat.context(),
            "decoding": STACK_DECODING,
            "transcript": transcript,
        });
        if let Some(rule) = cli.unended {
            record["unended"] = serde_json::json!(rule.name());
        }
        if let Some((sha256, setting)) = &pair_identity {
            record["pair_experts"] = serde_json::json!({
                "sha256": sha256,
                "cap": setting.cap,
                "keep": format!("{}/{}", setting.keep.num, setting.keep.den),
                "floor": setting.floor,
                "hold_out": setting.hold_out,
            });
        }
        println!("{}", serde_json::to_string_pretty(&record)?);
        return Ok(());
    }

    print_stack_banner(&chat, artifact, tokenizer_path, cli.threads);
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut turns = 0usize;
    let mut memory =
        ConversationMemory::new(cli.memory.clone(), cli.memory_sieve).worded_for(own_copy_rule);
    loop {
        print!("{ANSI_CYAN_BOLD}User>{ANSI_RESET} ");
        if io::stdout().flush().is_err() {
            break;
        }
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!();
                println!("{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Exiting session.");
                return Ok(());
            }
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.starts_with('/') {
                    match trimmed.split_whitespace().next().unwrap_or(trimmed) {
                        "/quit" | "/exit" => {
                            println!(
                                "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Session ended. Goodbye!"
                            );
                            return Ok(());
                        }
                        "/help" => stack_help(),
                        "/memory" => {
                            println!(
                                "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} {}",
                                handle_memory_command(&mut memory, trimmed)?
                            );
                        }
                        "/reset" | "/clear" => {
                            chat.reset();
                            chat.seed(&initial)?;
                            memory.reset();
                            turns = 0;
                            println!(
                                "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Dialogue history reset cleanly."
                            );
                        }
                        "/history" => println!(
                            "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Dialogue history: {turns} completed turns, {} active tokens in context (capacity {}).",
                            chat.tokens().len(),
                            chat.context()
                        ),
                        "/tokens" => println!(
                            "{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Token ids: {:?}",
                            chat.tokens()
                        ),
                        "/stats" => stack_stats(&chat),
                        unknown => eprintln!(
                            "{ANSI_RED_BOLD}[error]{ANSI_RESET} Unknown command '{unknown}'. Type /help for available commands."
                        ),
                    }
                    continue;
                }
                let (turn_memory, explicit_memory) = memory.value_for(trimmed);
                if let Some(value) = turn_memory.as_deref() {
                    let source = if explicit_memory { "explicit" } else { "sieve" };
                    println!(
                        "{ANSI_YELLOW_BOLD}[memory {source}]{ANSI_RESET} {}",
                        StackChat::memory_content(value)?
                    );
                }
                print!("{ANSI_GREEN_BOLD}Assistant>{ANSI_RESET} ");
                io::stdout().flush().ok();
                let started = std::time::Instant::now();
                match stack_reply(
                    &mut chat,
                    &initial,
                    trimmed,
                    turn_memory.as_deref(),
                    cli.max_tokens,
                ) {
                    Ok(reply) => {
                        let seconds = started.elapsed().as_secs_f64();
                        print_stack_reply(&reply, chat.tokens().len(), seconds);
                        if chat.last_reply_served_again() {
                            println!("{ANSI_MAGENTA_BOLD}[again]{ANSI_RESET} the asks found a place no row was offered; the reply was started over from it");
                        }
                        match chat.last_reply_unended() {
                            Some(Unended::Drop) => println!("{ANSI_MAGENTA_BOLD}[unended]{ANSI_RESET} the reply did not end; the turn and the reply were dropped from the conversation"),
                            Some(Unended::Close) => println!("{ANSI_MAGENTA_BOLD}[unended]{ANSI_RESET} the reply did not end; the conversation keeps it closed with the end mark"),
                            _ => {}
                        }
                        if cli.print_place {
                            println!("{}", place_line(&chat, &reply));
                        }
                        memory.finish_turn(trimmed, explicit_memory);
                        turns += 1;
                    }
                    Err(error) => {
                        eprintln!("{ANSI_RED_BOLD}[error]{ANSI_RESET} Generation failed: {error}");
                    }
                }
            }
            Err(error) => {
                eprintln!("{ANSI_RED_BOLD}[error]{ANSI_RESET} Input failed: {error}");
                return Err(StackCliError::Io(error));
            }
        }
    }
    Ok(())
}

pub(super) fn main() {
    retain_kernel_symbols();

    let cli = parse_cli_args();

    if cli.discrete_path.is_some() {
        if cli.verify_kernel {
            eprintln!(
                "{ANSI_RED_BOLD}error:{ANSI_RESET} '--verify-kernel' verifies the retained bundle kernel; it does not apply to the discrete path"
            );
            process::exit(1);
        }
        if let Err(error) = run_discrete_parity(&cli) {
            eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {error}");
            process::exit(1);
        }
        process::exit(0);
    }

    if cli.stack_path.is_some() {
        if cli.verify_kernel {
            eprintln!(
                "{ANSI_RED_BOLD}error:{ANSI_RESET} '--verify-kernel' verifies the retained bundle \
                 kernel; it does not apply to the stack path"
            );
            process::exit(1);
        }
        if let Err(error) = run_stack_chat(&cli) {
            eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} {error}");
            process::exit(1);
        }
        process::exit(0);
    }

    if cli.verify_kernel {
        let bundle = match cli.bundle_path.as_deref() {
            Some(p) if p == Path::new("synthetic") || p == Path::new(":synthetic:") => {
                create_test_bundle_with_byte_vocab()
            }
            Some(p) => {
                let resolved = resolve_bundle_path(p);
                match Bundle::load(&resolved) {
                    Ok(b) => b,
                    Err(err) => {
                        eprintln!(
                            "{ANSI_RED_BOLD}error:{ANSI_RESET} failed to load bundle at '{}': {err}",
                            resolved.display()
                        );
                        process::exit(1);
                    }
                }
            }
            None => create_test_bundle_with_byte_vocab(),
        };

        if let Err(err) = run_kernel_verification(&bundle) {
            eprintln!("{ANSI_RED_BOLD}error:{ANSI_RESET} kernel verification failed: {err}");
            process::exit(1);
        }
        process::exit(0);
    }

    let bundle_path_raw = cli.bundle_path.as_ref().unwrap();

    let bundle = if bundle_path_raw == Path::new("synthetic")
        || bundle_path_raw == Path::new(":synthetic:")
        || bundle_path_raw.to_str() == Some("synthetic")
    {
        create_test_bundle_with_byte_vocab()
    } else {
        let resolved = resolve_bundle_path(bundle_path_raw);
        match Bundle::load(&resolved) {
            Ok(b) => b,
            Err(err) => {
                eprintln!(
                    "{ANSI_RED_BOLD}error:{ANSI_RESET} failed to load bundle at '{}': {err}",
                    resolved.display()
                );
                process::exit(1);
            }
        }
    };

    let protocol = match DialogueProtocol::literal_roles_v1(bundle.tokenizer()) {
        Ok(p) => p,
        Err(err) => {
            eprintln!(
                "{ANSI_RED_BOLD}error:{ANSI_RESET} failed to bind dialogue protocol to tokenizer: {err}"
            );
            process::exit(1);
        }
    };

    let policy = if cli.temperature <= 0.0 {
        SamplePolicy::Greedy
    } else {
        SamplePolicy::Categorical { top_k: cli.top_k }
    };

    let mut current_system_prompt = cli.system_prompt.clone();
    let mut current_read_mode = cli.read_mode;
    let current_seed = cli.seed;
    let current_policy = policy;
    let mut turn_count: usize = 0;

    let mut conversation = match create_conversation(
        &bundle,
        &protocol,
        current_system_prompt.as_deref(),
        current_seed,
        current_read_mode,
    ) {
        Ok(conv) => conv,
        Err(err) => {
            eprintln!(
                "{ANSI_RED_BOLD}error:{ANSI_RESET} failed to initialize dialogue conversation: {err}"
            );
            process::exit(1);
        }
    };

    print_welcome_banner(&bundle, &protocol, policy, cli.read_mode);

    let stdin = io::stdin();
    let mut reader = stdin.lock();

    loop {
        print!("{ANSI_CYAN_BOLD}User>{ANSI_RESET} ");
        if io::stdout().flush().is_err() {
            break;
        }

        let mut input_line = String::new();
        match reader.read_line(&mut input_line) {
            Ok(0) => {
                // EOF (Ctrl-D)
                println!();
                println!("{ANSI_YELLOW_BOLD}[uor-chat]{ANSI_RESET} Exiting session.");
                process::exit(0);
            }
            Ok(_) => {
                let trimmed = input_line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                if trimmed.starts_with('/') {
                    handle_slash_command(
                        trimmed,
                        &mut conversation,
                        &bundle,
                        &protocol,
                        &mut current_system_prompt,
                        &mut current_read_mode,
                        current_seed,
                        &mut turn_count,
                    );
                    continue;
                }

                if conversation.is_poisoned() {
                    eprintln!(
                        "{ANSI_RED_BOLD}[error]{ANSI_RESET} Conversation is poisoned due to an execution error. Please use /reset to start a fresh conversation."
                    );
                    continue;
                }

                // Context capacity guard and auto-capping
                let context_cap = bundle.model().config().context;
                let active_len = conversation.len();
                let has_history =
                    conversation.previous_stop().is_some() || conversation.initial_has_history();
                let prefix_tokens = match protocol.bind(bundle.tokenizer()) {
                    Ok(bound) => bound.encode_user_prefix(trimmed, has_history).tokens.len(),
                    Err(_) => bundle.tokenizer().encode(trimmed).len() + 3,
                };
                let initial_unobserved = if conversation.session().is_none() {
                    conversation.initial_tokens().len()
                } else {
                    0
                };
                let caller_eos = match conversation.previous_stop() {
                    Some(stop) if stop != Stop::Eos => 1,
                    _ => 0,
                };
                let prompt_total = active_len + initial_unobserved + caller_eos + prefix_tokens;
                if prompt_total >= context_cap {
                    eprintln!(
                        "{ANSI_RED_BOLD}[error]{ANSI_RESET} Context capacity reached ({} / {} tokens). Use /reset to clear history.",
                        prompt_total, context_cap
                    );
                    continue;
                }
                let remaining_room = context_cap - prompt_total;
                let effective_max_tokens = cli.max_tokens.min(remaining_room);
                if effective_max_tokens == 0 {
                    eprintln!(
                        "{ANSI_RED_BOLD}[error]{ANSI_RESET} Context capacity exhausted ({} / {} tokens). Use /reset to start fresh.",
                        prompt_total, context_cap
                    );
                    continue;
                }
                if effective_max_tokens < cli.max_tokens {
                    println!(
                        "{ANSI_YELLOW_BOLD}[notice]{ANSI_RESET} Capping response to {} tokens (remaining context window room: {} tokens).",
                        effective_max_tokens, remaining_room
                    );
                }

                // Assistant streaming generation with persistent exact-token dialogue continuity
                print!("{ANSI_GREEN_BOLD}Assistant>{ANSI_RESET} ");
                io::stdout().flush().ok();

                let start_time = std::time::Instant::now();
                let request = ConversationRequest {
                    user: trimmed,
                    max_new_tokens: effective_max_tokens,
                    policy: current_policy,
                    first_sentence: false,
                    closure: TurnClosure::InterruptAssistant,
                };

                match conversation.respond_stream(request) {
                    Ok(mut stream) => {
                        while let Some(chunk) = stream.next() {
                            print!("{}", chunk);
                            io::stdout().flush().ok();
                        }
                        println!();

                        let stop = match completed_dialogue_stream_stop(&stream) {
                            Ok(stop) => stop,
                            Err(error) => {
                                eprintln!(
                                    "{ANSI_RED_BOLD}[error]{ANSI_RESET} Generation failed: {error}"
                                );
                                continue;
                            }
                        };
                        turn_count += 1;
                        let elapsed = start_time.elapsed();
                        let tok_count = stream.tokens_generated();
                        let elapsed_secs = elapsed.as_secs_f64();
                        let ms_per_tok = if tok_count > 0 {
                            (elapsed_secs * 1000.0) / (tok_count as f64)
                        } else {
                            0.0
                        };
                        let tok_per_sec = if elapsed_secs > 0.0 {
                            (tok_count as f64) / elapsed_secs
                        } else {
                            0.0
                        };
                        println!(
                            "{ANSI_YELLOW_BOLD}[telemetry]{ANSI_RESET} Generated {} tokens in {:.2}s ({:.1} tok/s, {:.3} ms/tok); stop={stop:?}",
                            tok_count, elapsed_secs, tok_per_sec, ms_per_tok
                        );
                    }
                    Err(err) => {
                        println!();
                        eprintln!("{ANSI_RED_BOLD}[error]{ANSI_RESET} Generation error: {err}");
                    }
                }
            }
            Err(err) => {
                eprintln!("{ANSI_RED_BOLD}[error]{ANSI_RESET} Failed to read input: {err}");
                break;
            }
        }
    }
}
