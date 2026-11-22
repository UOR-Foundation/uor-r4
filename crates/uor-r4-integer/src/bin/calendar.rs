//! `calendar`: a JSONL exact calendar for a conversation.
//!
//! One JSON object per input line, one per output line. Today is supplied by the caller with
//! `"today":"YYYY-MM-DD"` so a run is reproducible; the process never reads the clock.
//!
//!   {"action":"add_event","title":"dentist","date":"2026-11-25","time":"15:00"}
//!   {"action":"list_events","date":"2026-11-25"}
//!   {"action":"list_events","from":"2026-11-25","to":"2026-12-02"}
//!   {"action":"next_event","after":"2026-11-25","after_time":"09:00"}
//!   {"action":"cancel_event","id":3}
//!   {"action":"events"}
//!   {"action":"reset"}

use std::io::{BufRead, Write};
use std::process::ExitCode;

use serde_json::{json, Value};
use uor_r4_integer::calendar::{Calendar, Date, Event, Repeat, Time};

fn state_path() -> Option<std::path::PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == "--state" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

fn save(state: &Option<std::path::PathBuf>, calendar: &Calendar) {
    if let Some(path) = state {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, calendar.to_jsonl());
    }
}

fn main() -> ExitCode {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let state = state_path();
    let mut calendar = Calendar::default();
    if let Some(path) = &state {
        if let Ok(text) = std::fs::read_to_string(path) {
            calendar.load_jsonl(&text);
        }
    }
    let mut today: Option<Date> = None;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let result = match serde_json::from_str::<Value>(line) {
            Ok(value) => {
                if let Some(parsed) = value
                    .get("today")
                    .and_then(Value::as_str)
                    .and_then(Date::parse)
                {
                    today = Some(parsed);
                }
                let action = value.get("action").and_then(Value::as_str).unwrap_or("");
                let mutating = matches!(action, "add_event" | "cancel_event" | "reset");
                let result = handle(&mut calendar, &value, today);
                if mutating {
                    save(&state, &calendar);
                }
                result
            }
            Err(error) => json!({"ok": false, "error": format!("bad json: {error}")}),
        };
        if writeln!(out, "{result}").is_err() {
            break;
        }
        let _ = out.flush();
    }
    ExitCode::SUCCESS
}

fn event_json(event: &Event) -> Value {
    json!({
        "id": event.id,
        "title": event.title,
        "date": event.date.iso(),
        "weekday": event.date.weekday_name(),
        "time": event.time.map(|time| time.hhmm()),
        "repeat": event.repeat.name(),
    })
}

/// One occurrence of an event, on the date it falls on.
fn occurrence_json(date: Date, event: &Event) -> Value {
    json!({
        "id": event.id,
        "title": event.title,
        "date": date.iso(),
        "weekday": date.weekday_name(),
        "time": event.time.map(|time| time.hhmm()),
        "repeat": event.repeat.name(),
    })
}

fn handle(calendar: &mut Calendar, value: &Value, today: Option<Date>) -> Value {
    let action = value.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "" => match today {
            // A settings line only sets today; it is not an action.
            Some(date) => json!({"ok": true, "today": date.iso(), "weekday": date.weekday_name()}),
            None => json!({"ok": false, "error": "an action is required"}),
        },
        "add_event" => {
            let title = value.get("title").and_then(Value::as_str).unwrap_or("");
            // A weekday is resolved here, against today, so the model never does date arithmetic.
            let resolved = value
                .get("weekday")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .map(|name| match (Date::weekday_from_name(name), today) {
                    (Some(weekday), Some(today)) => Ok(Date::next_weekday(today, weekday)),
                    (Some(_), None) => Err("a weekday needs today, and none was given"),
                    (None, _) => Err("weekday must be a day name such as Wednesday"),
                });
            let date = match resolved {
                Some(Ok(date)) => date,
                Some(Err(error)) => return json!({"ok": false, "error": error}),
                // A monthly rule names a day of the month, a yearly one a month and a day; the store
                // works out the first date from today, as it does for a weekday.
                None if value
                    .get("day_of_month")
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.trim().is_empty()) =>
                {
                    let day = value
                        .get("day_of_month")
                        .and_then(Value::as_str)
                        .and_then(|text| text.trim().parse::<u32>().ok());
                    match (day, today) {
                        (Some(day), Some(today)) => match Calendar::next_monthly(today, day) {
                            Some(date) => date,
                            None => {
                                return json!({"ok": false, "error": "day_of_month must be 1 to 31"})
                            }
                        },
                        _ => return json!({"ok": false, "error": "day_of_month needs today"}),
                    }
                }
                None if value
                    .get("month_day")
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.trim().is_empty()) =>
                {
                    let text = value.get("month_day").and_then(Value::as_str).unwrap_or("");
                    let parsed = text.split_once('-').and_then(|(month, day)| {
                        Some((
                            month.trim().parse::<u32>().ok()?,
                            day.trim().parse::<u32>().ok()?,
                        ))
                    });
                    match (parsed, today) {
                        (Some((month, day)), Some(today)) => {
                            match Calendar::next_yearly(today, month, day) {
                                Some(date) => date,
                                None => {
                                    return json!({"ok": false, "error": "month_day must be MM-DD"})
                                }
                            }
                        }
                        _ => return json!({"ok": false, "error": "month_day must be MM-DD"}),
                    }
                }
                None => match value
                    .get("date")
                    .and_then(Value::as_str)
                    .and_then(Date::parse)
                {
                    Some(date) => date,
                    None => {
                        return json!({"ok": false, "error": "give a date (YYYY-MM-DD) or a weekday"})
                    }
                },
            };
            let time = match value.get("time").and_then(Value::as_str) {
                None | Some("") => None,
                Some(text) => match Time::parse(text) {
                    Some(time) => Some(time),
                    None => return json!({"ok": false, "error": "time must be HH:MM"}),
                },
            };
            let repeat = match Repeat::parse(
                value.get("repeat").and_then(Value::as_str).unwrap_or(""),
            ) {
                Some(repeat) => repeat,
                None => {
                    return json!({"ok": false, "error": "repeat must be daily, weekly or empty"})
                }
            };
            match calendar.add_repeating(title, date, time, repeat) {
                Some(id) => {
                    let event = calendar.events().iter().find(|event| event.id == id);
                    json!({"ok": true, "action": "add_event", "event": event.map(event_json)})
                }
                None => json!({"ok": false, "error": "a title and a valid date are required"}),
            }
        }
        "list_events" => {
            if let Some(text) = value.get("date").and_then(Value::as_str) {
                let Some(date) = Date::parse(text) else {
                    return json!({"ok": false, "error": "date must be YYYY-MM-DD"});
                };
                let events: Vec<Value> = calendar
                    .day(date)
                    .into_iter()
                    .map(|event| occurrence_json(date, event))
                    .collect();
                return json!({
                    "ok": true,
                    "action": "list_events",
                    "date": date.iso(),
                    "weekday": date.weekday_name(),
                    "events": events,
                });
            }
            let Some(from) = value
                .get("from")
                .and_then(Value::as_str)
                .and_then(Date::parse)
            else {
                return json!({"ok": false, "error": "give a date, or a from and a to"});
            };
            let Some(to) = value
                .get("to")
                .and_then(Value::as_str)
                .and_then(Date::parse)
            else {
                return json!({"ok": false, "error": "give a date, or a from and a to"});
            };
            let events: Vec<Value> = calendar
                .range(from, to)
                .into_iter()
                .map(|(date, event)| occurrence_json(date, event))
                .collect();
            json!({
                "ok": true,
                "action": "list_events",
                "from": from.iso(),
                "to": to.iso(),
                "events": events,
            })
        }
        "next_event" => {
            let from = match value.get("after").and_then(Value::as_str) {
                Some(text) => match Date::parse(text) {
                    Some(date) => date,
                    None => return json!({"ok": false, "error": "after must be YYYY-MM-DD"}),
                },
                None => match today {
                    Some(date) => date,
                    None => return json!({"ok": false, "error": "no today given and no after"}),
                },
            };
            let after = value
                .get("after_time")
                .and_then(Value::as_str)
                .and_then(Time::parse);
            match calendar.next(from, after) {
                Some((date, event)) => json!({
                    "ok": true,
                    "action": "next_event",
                    "event": occurrence_json(date, event),
                }),
                None => json!({"ok": true, "action": "next_event", "event": null}),
            }
        }
        "cancel_event" => {
            let Some(id) = value.get("id").and_then(Value::as_u64) else {
                return json!({"ok": false, "error": "id is required"});
            };
            let removed = calendar.cancel(id);
            json!({"ok": removed, "action": "cancel_event", "id": id})
        }
        "span" => {
            let from = value
                .get("from")
                .and_then(Value::as_str)
                .and_then(Date::parse);
            let to = value
                .get("to")
                .and_then(Value::as_str)
                .and_then(Date::parse);
            match (from, to) {
                (Some(from), Some(to)) => json!({
                    "ok": true,
                    "action": "span",
                    "from": from.iso(),
                    "to": to.iso(),
                    "days": Calendar::span(from, to),
                }),
                _ => json!({"ok": false, "error": "from and to must be YYYY-MM-DD"}),
            }
        }
        "events" => {
            let events: Vec<Value> = calendar.events().iter().map(event_json).collect();
            json!({"ok": true, "action": "events", "events": events})
        }
        "reset" => {
            calendar.reset();
            json!({"ok": true, "action": "reset"})
        }
        other => json!({"ok": false, "error": format!("unknown action {other:?}")}),
    }
}
