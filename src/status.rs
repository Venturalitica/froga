//! `froga status`: what the engine says about the system in a folder.
use crate::catalog::{active, describe, refusal, summary};
use crate::content::description;
use crate::engine;
use crate::output::{Stop, object, report, usage};
use crate::package;
use crate::record::{configuration, folder, load, missing, supported};
use serde_json::Value;
use std::process::ExitCode;

// [impl->feat~C-1088~1] [impl->feat~C-1089~1] [impl->feat~C-301~1] [impl->feat~C-493~1] [impl->feat~C-1399~1] [impl->feat~C-1400~1] [impl->feat~C-1292~1] [impl->feat~C-1449~1] [impl->feat~C-1098~1]
fn evaluate(folder: &str, detailed: bool) -> Result<(Value, u8), Stop> {
    supported(folder)?;
    let configuration = configuration(folder)?;
    let record = load(folder)?;
    let shelf = package::load();
    let packages = active(&record, &shelf);
    let configured = configuration.is_some();
    let empty = record.acts.is_empty();
    let unmerged = record.merges.is_empty();
    let begun = !empty;
    let untouched = if empty && unmerged { true } else { false };
    let lettered = !record.raci.is_null();
    let assigned = if begun && lettered { true } else { false };
    let missing = missing(configured, assigned);
    let mut answer = object(&[("missing", missing.into()), ("packages", summary(&packages))]);
    if detailed {
        answer["catalog"] = describe(&packages, &shelf);
    }
    match configuration {
        None => {}
        Some(found) => {
            answer["system"] = found.name.into();
            answer["control_plane"] = found.control_plane.into();
        }
    }
    if untouched {
        answer["state"] = if configured { "incomplete" } else { "unconfigured" }.into();
        return Ok((answer, 0));
    }
    match refusal(&record, &shelf) {
        Some(reason) => {
            answer["state"] = "not_admitted".into();
            answer["rejection"] = reason;
            Ok((answer, 1))
        }
        None => {
            let awaiting = engine::awaiting(&record);
            let state = if awaiting.is_empty() { "recorded" } else { "awaiting_approval" };
            answer["state"] = if configured { state } else { "incomplete" }.into();
            answer["awaiting"] = awaiting.into();
            answer["approvals"] = engine::approvals(&record).into();
            match description(&record, &packages, &shelf) {
                None => {}
                Some(found) => answer["product_description"] = found,
            }
            Ok((answer, 0))
        }
    }
}

// [impl->feat~C-493~1]
pub fn run(words: &[&str]) -> ExitCode {
    let detailed = words.first() == Some(&"--catalog");
    match folder(&words[usize::from(detailed)..]) {
        None => usage(),
        Some(folder) => match evaluate(&folder, detailed) {
            Ok(done) => report(done.0, done.1),
            Err(stop) => report(stop.answer, stop.code),
        },
    }
}
