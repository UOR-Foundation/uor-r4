//! Word kinship counted from a token stream: how often a run of tokens
//! stands within a window of a word, beside how often each stands at all.
//!
//! `kin-probe count TOKENS_U16 WINDOW WORDS SPANS OUT_JSON`
//!
//! `WORDS` is a comma list of token ids. `SPANS` is a list of runs parted
//! by `/`, each a comma list of token ids. The stream is little-endian u16
//! token ids. For every span and word the report gives the places where the
//! span stands and a stand of the word begins within `WINDOW` tokens before
//! the span's first token or after its last, each place of the span counted
//! once a word. No count is scaled: the reader of the report compares
//! `near * stands(other word)` with `near(other) * stands(word)`.
//!
//! `kin-probe build READER_FILE TOKENS_U16 LIMIT WINDOW LEAST LONGEST TIMES STEPS MARKS VALUES OUT_KIN OUT_JSON [asked|asked:MARKS|told|told:asked]`
//!
//! counts the kin table of one reader (`conjunction::kin`): the grams are
//! runs of whole words the reader does not hold, of at most `LONGEST` tokens
//! in all; `MARKS` is a JSON list, one number a token id, of how the token
//! stands in a word (0 outside, 1 begins, 2 joins), or `-` for every token a
//! word of its own. The words are
//! those of the frames its kept turns read at reply limit `LIMIT`; a gram is
//! kin only where it stands near the word more than `TIMES` times as often
//! as chance. With `STEPS` above 1 a gram kin to no word is kin to the word
//! whose family, the word and the grams kin to it so far, it stands near by
//! the same comparison. `VALUES` is `-`, or the reader's TRAIN stream: the second
//! step is then counted by the words of the values TRAIN told with each word
//! (`Asked::kin_values`) and not by its kin. The table
//! is written to `OUT_KIN` and what the count saw to `OUT_JSON`. With
//! `asked` the table is counted for the words of the reader's kept turns
//! too (`Asked::kin_asked`), cut by the table's marks or by `MARKS`; a gram
//! is kin to one only where it is kin to no word of a frame. With `told` or
//! `told:asked` the table is counted for told statements: a word the reader
//! holds only as a value TRAIN told (`Asked::kin_held_told`) may be a gram.
//!
//! `kin-probe join KIN_FILE KIN_FILE all|bare OUT_KIN` writes the first table
//! with the grams of the second it does not hold (`Kin::joined`), read a token
//! at a time; `bare` takes a gram only where no run of it is a gram of the
//! first.
//!
//! `kin-probe read KIN_FILE IDS` prints the words the grams of the turn `IDS`
//! (a comma list) are kin to, one a gram (`Kin::words`).
//!
//! `kin-probe held READER_FILE LIMIT IDS [MARKS]` prints which of the tokens
//! `IDS` the reader holds (no gram may hold them) and the words its table is
//! counted for; with `MARKS`, the words of its kept turns too. `placed` is
//! every token it holds in a frame or a kept turn (`Asked::kin_held_told`).
//!
//! `kin-probe frames READER_FILE LIMIT` prints the head and tail of each of the
//! reader's frames and the kept turns that read it.
//!
//! `kin-probe follows READER_FILE TOKENS_U16 MARKS LEAST LONGEST TIMES TURNS_JSON OUT_JSON`
//! counts the words that stand where the last word of the reader's frames
//! stands (`conjunction::follows`): the last words are the last word of each
//! head no other head goes on from, cut by `MARKS`, and a word is listed
//! where what comes after it is what comes after a last word more than
//! `TIMES` times as often as chance. `TURNS_JSON` is a list of turns, each a
//! list of token ids; the report gives for each word of each turn what the
//! count saw of it.
//!
//! `kin-probe told READER_FILE TOKENS_U16 LIMIT MARKS WINDOW LEAST LONGEST TIMES OVER UNDER OUT_TOLD OUT_JSON`
//! counts the told table of one reader (`conjunction::told`), by which a told
//! turn no frame reads is read: the reader's held tokens
//! (`Asked::kin_held_told`), the linking words (the `follows` count's words
//! at or over `OVER` to `UNDER` of chance under a last word, first in at
//! least `LEAST` pairs), and for the reader's words (`Asked::told_words`,
//! at reply limit `LIMIT`) the whole words of the stream that stand within
//! `WINDOW` tokens of one at least `LEAST` times and over `TIMES` times
//! chance. The table is written to `OUT_TOLD` and what the count saw to
//! `OUT_JSON`.
//!
//! `kin-probe told-read TOLD_FILE IDS` prints how the table reads the body
//! `IDS` (a comma list: a told turn short of the tail it ends in): where
//! its value begins, the word it tells, the pair that names it and the
//! heads it would be read under (`Told::place`).
//!
//! `kin-probe told-turns READER_FILE KIN_FILE TOLD_FILE LIMIT PANEL_JSON`
//! prints, a row of the panel, how the reader with both tables read in
//! reads the told turns of the prompt: each turn's frame where a frame reads
//! it by the table's marks (`Frames::told_by`: the frame, its names, the cut
//! and the run), whether the turn is a frame as it stands, the prompt as
//! frames and table read it (`Asked::route_told`) and as the routed read
//! takes it (`Asked::told_read`). A listing: no reply is read.
//!
//! A host count over a stream, not a model read and not a milestone count.

use serde_json::json;
use std::error::Error;

fn ids(list: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    list.split(',')
        .filter(|id| !id.is_empty())
        .map(|id| Ok(id.trim().parse::<u16>()?))
        .collect()
}

fn tokens_of(path: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    Ok(bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect())
}

fn hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn build(args: &[String]) -> Result<(), Box<dyn Error>> {
    use uor_r4_discrete::conjunction::{
        kin::{Holds, Kin, Marks},
        saved::Reader,
    };
    // `told` and `told:asked` free the words TRAIN told only as values.
    let told = args
        .get(14)
        .is_some_and(|mode| mode == "told" || mode == "told:asked");
    let mode = match args.get(14).map(String::as_str) {
        Some("told") => None,
        Some("told:asked") => Some("asked"),
        other => other,
    };
    if args.len() != 14 && !(args.len() == 15 && (told || args[14].starts_with("asked"))) {
        return Err(
            "usage: kin-probe build READER_FILE TOKENS_U16 LIMIT WINDOW LEAST LONGEST TIMES STEPS MARKS VALUES OUT_KIN OUT_JSON [asked|asked:MARKS|told|told:asked]"
                .into(),
        );
    }
    for out in [&args[12], &args[13]] {
        if std::path::Path::new(out).exists() {
            return Err(format!("{out} exists").into());
        }
    }
    let started = std::time::Instant::now();
    let file = std::fs::read(&args[2])?;
    let reader = Reader::from_bytes(&file).map_err(|e| e.to_string())?;
    let limit: usize = args[4].parse()?;
    let reads = reader.asked.binding_reads(&reader.ladder, limit);
    let mut words = reader.asked.kin_words(&reads);
    let held = if told {
        reader.asked.kin_held_told()
    } else {
        reader.asked.kin_held()
    };
    let (marks, marks_sha) = match args[10].as_str() {
        "-" => (Marks::default(), None),
        path => {
            let file = std::fs::read(path)?;
            let marks: Vec<u8> = serde_json::from_slice(&file)?;
            (Marks::of(marks)?, Some(hex(&file)))
        }
    };
    let whole = reader.asked.kin_whole(&marks);
    let asked = match mode.map(|asked| asked.strip_prefix("asked:")) {
        Some(Some(path)) => {
            let cut: Vec<u8> = serde_json::from_slice(&std::fs::read(path)?)?;
            reader.asked.kin_asked(&reads, &Marks::of(cut)?)
        }
        Some(None) => reader.asked.kin_asked(&reads, &marks),
        None => Vec::new(),
    };
    words.extend(&asked);
    words.sort_unstable();
    words.dedup();
    let values = match args[11].as_str() {
        "-" => Vec::new(),
        path => {
            let train: Vec<u32> = tokens_of(path)?.into_iter().map(u32::from).collect();
            reader.asked.kin_values(&train, &reads, &marks)
        }
    };
    let tokens = tokens_of(&args[3])?;
    let holds = Holds {
        marks: &marks,
        held: &held,
        whole: &whole,
        words: &words,
        values: &values,
        asked: &asked,
    };
    let (kin, counted) = Kin::count(
        &tokens,
        holds,
        args[5].parse()?,
        args[6].parse()?,
        args[7].parse()?,
        args[8].parse()?,
        args[9].parse()?,
    )?;
    let bytes = kin.to_bytes();
    if Kin::from_bytes(&bytes)? != kin {
        return Err("the table does not read back".into());
    }
    std::fs::write(&args[12], &bytes)?;
    let report = json!({
        "schema": "uor-r4.kin-table/1",
        "reader_sha256": hex(&file),
        "limit": limit,
        "tokens": counted.tokens,
        "window": kin.window,
        "least": kin.least,
        "longest": kin.longest,
        "times_chance": kin.times,
        "steps": kin.steps,
        "value_words": kin.values,
        "value_words_by_word": values.iter().map(|(word, told)| (*word, told.len())).collect::<Vec<_>>(),
        "kin_grams_by_step_by_word": counted.kin_by_step,
        "family_stands_by_step_by_word": counted.family_stands,
        "held_tokens": held.len(),
        "value_words_free": told,
        "marks_sha256": marks_sha,
        "marks": marks.len(),
        "held_whole_words": whole,
        "words": counted.words,
        "asked_words": asked,
        "word_stands": counted.word_stands,
        "grams_standing_at_least_least_times_by_words": counted.frequent,
        "kin_grams": kin.len(),
        "kin_grams_by_word": counted.kin_by_word,
        "kin_sha256": hex(&bytes),
        "kin_bytes": bytes.len(),
        "count_ms_on_the_host_cpu": started.elapsed().as_millis() as u64,
    });
    std::fs::write(&args[13], serde_json::to_string(&report)?)?;
    println!("{report}");
    Ok(())
}

/// The last word of every head of the reader's frames no other head goes on
/// from, cut by `marks`: the word a told value follows.
fn lasts_of(
    reader: &uor_r4_discrete::conjunction::saved::Reader,
    marks: &uor_r4_discrete::conjunction::kin::Marks,
) -> Vec<Vec<u32>> {
    let heads: Vec<&[u32]> = reader.asked.frames().each().map(|(head, _)| head).collect();
    let mut lasts: Vec<Vec<u32>> = heads
        .iter()
        .filter(|head| {
            !heads
                .iter()
                .any(|other| other.len() > head.len() && other.starts_with(head))
        })
        .filter_map(|head| marks.words(head).last().map(|word| word.to_vec()))
        .collect();
    lasts.sort_unstable();
    lasts.dedup();
    lasts
}

/// `kin-probe told` (file doc): the told table of one reader, counted from
/// a stream.
fn told(args: &[String]) -> Result<(), Box<dyn Error>> {
    use uor_r4_discrete::conjunction::{
        follows::Follows,
        kin::Marks,
        saved::Reader,
        told::{Bars, Told},
    };
    if args.len() != 14 {
        return Err(
            "usage: kin-probe told READER_FILE TOKENS_U16 LIMIT MARKS WINDOW LEAST LONGEST TIMES OVER UNDER OUT_TOLD OUT_JSON"
                .into(),
        );
    }
    for out in [&args[12], &args[13]] {
        if std::path::Path::new(out).exists() {
            return Err(format!("{out} exists").into());
        }
    }
    let started = std::time::Instant::now();
    let file = std::fs::read(&args[2])?;
    let reader = Reader::from_bytes(&file).map_err(|e| e.to_string())?;
    let marks_file = std::fs::read(&args[5])?;
    let marks = Marks::of(serde_json::from_slice(&marks_file)?)?;
    let reads = reader.asked.binding_reads(&reader.ladder, args[4].parse()?);
    let words = reader.asked.told_words(&reads, &marks);
    let held = reader.asked.kin_held_told();
    let lasts = lasts_of(&reader, &marks);
    let bars = Bars {
        window: args[6].parse()?,
        least: args[7].parse()?,
        longest: args[8].parse()?,
        times: args[9].parse()?,
    };
    let (over, under): (u32, u32) = (args[10].parse()?, args[11].parse()?);
    if over == 0 || under == 0 {
        return Err("OVER and UNDER are at least 1".into());
    }
    let tokens = tokens_of(&args[3])?;
    let follows = Follows::count(
        &tokens,
        &marks,
        &lasts,
        bars.least,
        bars.longest as usize,
        bars.times,
    )?;
    let links = follows.over(over, under);
    // The words the questions ask by name themselves (`told` module doc).
    let own: Vec<Vec<u32>> = reader
        .asked
        .kin_asked(&reads, &marks)
        .into_iter()
        .map(|token| vec![token])
        .collect();
    let table = Told::count(&tokens, &marks, held, links, words, &own, bars)?;
    let bytes = table.to_bytes();
    std::fs::write(&args[12], &bytes)?;
    let each: Vec<_> = table
        .words()
        .iter()
        .enumerate()
        .map(|(index, word)| {
            let pairs = table
                .near()
                .iter()
                .filter(|pair| pair.word as usize == index)
                .count();
            json!({ "word": word.word, "stands": word.stands, "heads": word.heads, "pairs": pairs })
        })
        .collect();
    let report = json!({
        "schema": "uor-r4.told-count/1",
        "reader_sha256": hex(&file),
        "marks_sha256": hex(&marks_file),
        "tokens": tokens.len(),
        "window": bars.window,
        "least": bars.least,
        "longest": bars.longest,
        "times_chance": bars.times,
        "link_bar": [over, under],
        "last_words": lasts,
        "pairs_of_the_follows_count": follows.pairs,
        "links": table.links().len(),
        "held": table.held().len(),
        "own": own,
        "words": each,
        "near_pairs": table.near().len(),
        "told_sha256": hex(&bytes),
        "told_bytes": bytes.len(),
        "count_ms_on_the_host_cpu": started.elapsed().as_millis() as u64,
    });
    std::fs::write(&args[13], serde_json::to_string(&report)?)?;
    println!("{report}");
    Ok(())
}

/// `kin-probe follows` (file doc): the words that stand where the last
/// word of a reader's frames stands, counted from a stream.
fn follows(args: &[String]) -> Result<(), Box<dyn Error>> {
    use uor_r4_discrete::conjunction::{follows::Follows, kin::Marks, saved::Reader};
    if args.len() != 10 {
        return Err(
            "usage: kin-probe follows READER_FILE TOKENS_U16 MARKS LEAST LONGEST TIMES TURNS_JSON OUT_JSON"
                .into(),
        );
    }
    if std::path::Path::new(&args[9]).exists() {
        return Err(format!("{} exists", args[9]).into());
    }
    let started = std::time::Instant::now();
    let file = std::fs::read(&args[2])?;
    let reader = Reader::from_bytes(&file).map_err(|e| e.to_string())?;
    let marks_file = std::fs::read(&args[4])?;
    let marks = Marks::of(serde_json::from_slice(&marks_file)?)?;
    let lasts = lasts_of(&reader, &marks);
    let turns: Vec<Vec<u32>> = serde_json::from_slice(&std::fs::read(&args[8])?)?;
    let tokens = tokens_of(&args[3])?;
    let count = Follows::count(
        &tokens,
        &marks,
        &lasts,
        args[5].parse()?,
        args[6].parse()?,
        args[7].parse()?,
    )?;
    let listed = count.listed();
    let listed_by_last: Vec<usize> = (0..lasts.len())
        .map(|last| listed.iter().filter(|(_, under)| *under == last).count())
        .collect();
    // Each word of each turn: its tokens, the pairs it stands first in, how
    // many hundredths of chance it stands as each last word, and the last
    // word it is listed under.
    let read: Vec<_> = turns
        .iter()
        .map(|turn| {
            marks
                .words(turn)
                .into_iter()
                .map(|word| match count.seen(word) {
                    Some(seen) => {
                        let hundredths: Vec<u64> = (0..lasts.len())
                            .map(|last| count.hundredths(&seen, last))
                            .collect();
                        json!([word, seen.first, hundredths, count.stands_as(&seen)])
                    }
                    None => json!([word, 0, [], null]),
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let report = json!({
        "schema": "uor-r4.follows-count/1",
        "reader_sha256": hex(&file),
        "marks_sha256": hex(&marks_file),
        "tokens": tokens.len(),
        "pairs": count.pairs,
        "least": count.least,
        "longest": count.longest,
        "times_chance": count.times,
        "last_words": lasts,
        "chance_by_last_word": count.chance.iter().map(|chance| chance.to_string()).collect::<Vec<_>>(),
        "words_first_in_a_pair": count.len(),
        "listed": listed.len(),
        "listed_by_last_word": listed_by_last,
        "listed_words": listed,
        "turns": read,
        "count_ms_on_the_host_cpu": started.elapsed().as_millis() as u64,
    });
    std::fs::write(&args[9], serde_json::to_string(&report)?)?;
    println!(
        "{}",
        json!({
            "pairs": count.pairs,
            "last_words": report["last_words"],
            "listed": listed.len(),
            "listed_by_last_word": report["listed_by_last_word"],
            "count_ms_on_the_host_cpu": report["count_ms_on_the_host_cpu"],
        })
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("build") {
        return build(&args);
    }
    if args.get(1).map(String::as_str) == Some("held") && (args.len() == 5 || args.len() == 6) {
        use uor_r4_discrete::conjunction::saved::Reader;
        let reader = Reader::from_bytes(&std::fs::read(&args[2])?).map_err(|e| e.to_string())?;
        let reads = reader.asked.binding_reads(&reader.ladder, args[3].parse()?);
        let held = reader.asked.kin_held();
        let asked = match args.get(5) {
            Some(path) => {
                let marks: Vec<u8> = serde_json::from_slice(&std::fs::read(path)?)?;
                let marks = uor_r4_discrete::conjunction::kin::Marks::of(marks)?;
                reader.asked.kin_asked(&reads, &marks)
            }
            None => Vec::new(),
        };
        let tokens: Vec<u32> = ids(&args[4])?.into_iter().map(u32::from).collect();
        let of: Vec<u32> = tokens
            .iter()
            .copied()
            .filter(|id| held.contains(id))
            .collect();
        println!(
            "{}",
            json!({
                "held": of,
                "placed": reader.asked.kin_held_told(),
                "words": reader.asked.kin_words(&reads),
                "asked": asked
            })
        );
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("frames") && args.len() == 4 {
        use uor_r4_discrete::conjunction::saved::Reader;
        let reader = Reader::from_bytes(&std::fs::read(&args[2])?).map_err(|e| e.to_string())?;
        let reads = reader.asked.binding_reads(&reader.ladder, args[3].parse()?);
        let frames = reader.asked.frames();
        let kept = reader.asked.routes().len();
        let each: Vec<_> = frames
            .each()
            .enumerate()
            .map(|(frame, (head, tail))| {
                let read: Vec<usize> = (0..kept)
                    .filter(|&turn| reads.get(frame * kept + turn).copied().unwrap_or(false))
                    .collect();
                json!({ "head": head, "tail": tail, "read_by_kept_turns": read })
            })
            .collect();
        println!("{}", json!({ "frames": each, "kept_turns": kept }));
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("join") && args.len() == 6 {
        use uor_r4_discrete::conjunction::kin::Kin;
        if std::path::Path::new(&args[5]).exists() {
            return Err("the table exists".into());
        }
        let first = Kin::from_bytes(&std::fs::read(&args[2])?)?;
        let second = Kin::from_bytes(&std::fs::read(&args[3])?)?;
        let (one, two) = (first.len(), second.len());
        let both = first.joined(&second, args[4] == "bare")?;
        let bytes = both.to_bytes();
        std::fs::write(&args[5], &bytes)?;
        println!(
            "{}",
            json!({ "grams": [one, two, both.len()], "kin_sha256": hex(&bytes) })
        );
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("read") && args.len() == 4 {
        let kin = uor_r4_discrete::conjunction::kin::Kin::from_bytes(&std::fs::read(&args[2])?)?;
        let turn: Vec<u32> = ids(&args[3])?.into_iter().map(u32::from).collect();
        println!(
            "{}",
            json!({ "grams": kin.len(), "words": kin.words(&turn) })
        );
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("follows") {
        return follows(&args);
    }
    if args.get(1).map(String::as_str) == Some("told") {
        return told(&args);
    }
    if args.get(1).map(String::as_str) == Some("told-turns") && args.len() == 7 {
        use uor_r4_discrete::conjunction::{kin::Kin, saved::Reader, told::Told, PanelRow};
        let mut reader =
            Reader::from_bytes(&std::fs::read(&args[2])?).map_err(|e| e.to_string())?;
        reader
            .asked
            .read_kin(Kin::from_bytes(&std::fs::read(&args[3])?)?);
        let table = Told::from_bytes(&std::fs::read(&args[4])?)?;
        reader.asked.read_told(table.clone());
        let limit: usize = args[5].parse()?;
        let panel: Vec<PanelRow> = serde_json::from_slice(&std::fs::read(&args[6])?)?;
        let frames = reader.asked.frames();
        let eos = reader.asked.eos();
        let rows: Vec<serde_json::Value> = panel
            .iter()
            .map(|row| {
                let mut first = 0;
                let mut turns = Vec::new();
                for (place, &token) in row.prompt.iter().enumerate() {
                    if token != eos {
                        continue;
                    }
                    let turn = &row.prompt[first..place];
                    let framed = frames.told_by(turn, Some(table.marks())).map(|(_, how)| {
                        json!({
                            "frame": how.frame,
                            "names": frames.names_of(how.frame),
                            "cut": how.cut,
                            "shared": how.shared,
                            "distance": how.distance,
                            "run": turn[how.cut..],
                        })
                    });
                    turns.push(json!({
                        "from": first,
                        "framed": framed,
                        "a_frame_as_it_stands": frames.tells(turn).is_some(),
                    }));
                    first = place + 1;
                }
                let (routed, by_route) = reader.asked.route_told(&row.prompt);
                let (read, as_frames, bound) =
                    reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                json!({
                    "turns": turns,
                    "routed": routed,
                    "routed_turns": by_route,
                    "read": read,
                    "read_turns": as_frames,
                    "bound": bound,
                })
            })
            .collect();
        println!("{}", json!(rows));
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("told-read") && args.len() == 4 {
        use uor_r4_discrete::conjunction::told::Told;
        let table = Told::from_bytes(&std::fs::read(&args[2])?)?;
        let body: Vec<u32> = ids(&args[3])?.into_iter().map(u32::from).collect();
        let read = match table.place(&body) {
            None => json!(null),
            Some(placed) => json!({
                "cut": placed.cut,
                "value": body[placed.cut..],
                "word": placed.word.word,
                "heads": placed.word.heads,
                "gram": placed.by.gram,
                "near": placed.by.near,
                "gram_stands": placed.by.stands,
                "word_stands": placed.word.stands,
            }),
        };
        // Each word of the body: whether the reader holds a token of it,
        // whether it links, and every pair the table keeps for it.
        let each: Vec<serde_json::Value> = table
            .marks()
            .words(&body)
            .into_iter()
            .map(|word| {
                json!({
                    "word": word,
                    "held": word.iter().any(|token| table.held().binary_search(token).is_ok()),
                    "links": table.links().binary_search_by(|link| link.as_slice().cmp(word)).is_ok(),
                    "pairs": table.pairs(word).iter().map(|pair| json!([
                        table.words()[pair.word as usize].word, pair.near, pair.stands,
                        table.words()[pair.word as usize].stands
                    ])).collect::<Vec<_>>(),
                })
            })
            .collect();
        println!("{}", json!({"read": read, "each": each}));
        return Ok(());
    }
    if args.len() != 7 || args[1] != "count" {
        return Err("usage: kin-probe count TOKENS_U16 WINDOW WORDS SPANS OUT_JSON".into());
    }
    let window: usize = args[3].parse()?;
    let words = ids(&args[4])?;
    let spans: Vec<Vec<u16>> = args[5].split('/').map(ids).collect::<Result<_, _>>()?;
    if spans.iter().any(Vec::is_empty) || words.is_empty() {
        return Err("an empty span or no word".into());
    }
    if std::path::Path::new(&args[6]).exists() {
        return Err("the report exists".into());
    }
    let tokens = tokens_of(&args[2])?;

    let mut word_of = vec![usize::MAX; usize::from(u16::MAX) + 1];
    for (index, &word) in words.iter().enumerate() {
        word_of[usize::from(word)] = index;
    }
    let mut word_stands = vec![0u64; words.len()];
    for &token in &tokens {
        let index = word_of[usize::from(token)];
        if index != usize::MAX {
            word_stands[index] += 1;
        }
    }
    let mut span_stands = vec![0u64; spans.len()];
    let mut near = vec![vec![0u64; words.len()]; spans.len()];
    let mut seen = vec![false; words.len()];
    for (which, span) in spans.iter().enumerate() {
        let first = span[0];
        for place in 0..tokens.len().saturating_sub(span.len() - 1) {
            if tokens[place] != first || tokens[place..place + span.len()] != span[..] {
                continue;
            }
            span_stands[which] += 1;
            seen.iter_mut().for_each(|mark| *mark = false);
            let low = place.saturating_sub(window);
            let high = (place + span.len() + window).min(tokens.len());
            let around = tokens[low..place]
                .iter()
                .chain(&tokens[place + span.len()..high]);
            for &token in around {
                let index = word_of[usize::from(token)];
                if index != usize::MAX && !seen[index] {
                    seen[index] = true;
                    near[which][index] += 1;
                }
            }
        }
    }
    let report = json!({
        "schema": "uor-r4.kin-count/1",
        "tokens": tokens.len(),
        "window": window,
        "words": words,
        "word_stands": word_stands,
        "spans": spans,
        "span_stands": span_stands,
        "near": near,
    });
    std::fs::write(&args[6], serde_json::to_string(&report)?)?;
    println!("{}", serde_json::to_string(&report)?);
    Ok(())
}
