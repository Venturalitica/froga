//! `froga status`: what the engine says about the system in a folder.
use crate::catalog::{active, describe, refusal, summary};
use crate::classification::{in_force, shown};
use crate::content::description;
use crate::engine;
use crate::output::{Stop, object, report, usage};
use crate::package;
use crate::pending;
use crate::person_key::{keys, signatures};
use crate::record::{configuration, folder, signed, missing, supported};
use serde_json::Value;
use std::process::ExitCode;

// [impl->feat~C-1088~1] [impl->feat~C-1089~1] [impl->feat~C-301~1] [impl->feat~C-493~1] [impl->feat~C-1399~1] [impl->feat~C-1400~1] [impl->feat~C-1292~1] [impl->feat~C-1449~1] [impl->feat~C-1098~1] [impl->feat~C-2~1] [impl->feat~C-56~1] [impl->feat~C-1278~1] [impl->feat~C-1041~1] [impl->feat~C-1450~1] [impl->feat~C-1451~1] [impl->feat~C-1475~1] [impl->feat~C-1476~1]
fn evaluate(folder: &str, detailed: bool) -> Result<(Value, u8), Stop> {
    supported(folder, false)?;
    let configuration = configuration(folder)?;
    let record = signed(folder)?;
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
        answer["catalog"] = describe(&record, &packages, &shelf);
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
            // A merge that is not attested does not approve every act.
            let dismissals = pending::dismissals(&record, &shelf);
            let held = |one: &Value| dismissals.iter().any(|act| [&act["act"], &act["approved"]] == [&one["act"], &Value::from(false)]);
            let (insufficient, approvals): (Vec<Value>, Vec<Value>) = engine::approvals(&record).into_iter().partition(held);
            answer["approvals"] = approvals.into();
            answer["keys"] = keys(&record);
            answer["signatures"] = signatures(&record);
            match description(&record, &packages, &shelf) {
                None => {}
                Some(found) => answer["product_description"] = found,
            }
            let given = in_force(&engine::approved(&record, None), &packages);
            let waiting = pending::waiting(&record, &shelf, None);
            // Each of these is only there if it has something to say. The first two go together.
            if [given.is_empty(), waiting.is_empty()].contains(&false) {
                answer["classifications"] = shown(&given);
                answer["pending_activations"] = pending::shown(&waiting, &shelf);
            }
            let others = [
                ("insufficient_approvals", insufficient),
                ("dismissals", dismissals),
                ("attestation_required", pending::unattested(&record, &shelf)),
            ];
            for (name, list) in others.into_iter().filter(|(_, list)| !list.is_empty()) {
                answer[name] = list.into();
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
