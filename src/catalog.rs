//! The packages that are active in a system, and what they add up to. Nothing is read or written here.
use crate::base::{BASE, is_base};
use crate::content::{asked, defects};
use crate::engine::{Act, Record, awaiting, judge};
use crate::output::object;
use crate::package::{PRODUCT, Shelf, list, needs, text};
use serde_json::Value;

pub const ACTIVATION: &str = "froga/base:package_activation";

/// The packages that a merged act activates. An approval that is not attested activates a package too.
/// Nobody can approve an activation until the letters, which are in the first act, are approved.
// [impl->feat~C-1449~1]
fn chosen<'a>(record: &'a Record, before: Option<&str>) -> Vec<&'a str> {
    let waiting = awaiting(record);
    let lettered = record.acts.first().is_some_and(|act| !waiting.contains(&act.identity));
    let earlier = record.acts.iter().take_while(|act| before != Some(&act.identity));
    let merged = earlier.filter(|_| lettered).filter(|act| !waiting.contains(&act.identity));
    merged.filter(|act| act.content["type"] == ACTIVATION).map(|act| text(&act.content["package"])).collect()
}

/// The base package is active in every system. The rest keep the order in which they were loaded.
// [impl->feat~C-1449~1] [impl->feat~C-1283~1]
fn among<'a>(shelf: &'a Shelf, chosen: &[&str]) -> Vec<&'a Value> {
    let all = shelf.loaded.iter();
    all.filter(|package| [&[BASE], chosen].concat().contains(&text(&package["id"]))).collect()
}

// [impl->feat~C-569~1]
fn activation(record: &Record, shelf: &Shelf, act: &Act) -> Option<Value> {
    let id = text(&act.content["package"]);
    let refuse = |code: &str| object(&[("code", code.into()), ("act", act.identity.clone().into()), ("package", id.into())]);
    match shelf.refused.get(id) {
        None => {}
        Some(defect) => {
            let mut refusal = refuse("package_not_loaded");
            refusal["defect"] = (*defect).into();
            return Some(refusal);
        }
    }
    let version = &act.content["version"];
    let same = |package: &&Value| [&package["id"], &package["version"]] == [&act.content["package"], version];
    match shelf.loaded.iter().find(same) {
        None => Some(refuse("package_not_carried")),
        Some(package) => {
            let active = [&[BASE], chosen(record, Some(&act.identity)).as_slice()].concat();
            let met = needs(package).iter().all(|id| active.contains(id));
            if met { None } else { Some(refuse("dependency_not_active")) }
        }
    }
}

/// An act has to be of a type that a package declares, and that package has to be active before the act.
// [impl->feat~C-1284~1]
fn typed(record: &Record, shelf: &Shelf, act: &Act) -> Option<Value> {
    let active = among(shelf, &chosen(record, Some(&act.identity)));
    let mut types = active.iter().flat_map(|package| list(package, "types")).filter(|entry| entry["class"] == "act");
    let code = [("code", "act_type_not_active".into()), ("act", act.identity.clone().into()), ("type", act.content["type"].clone())];
    if types.any(|entry| entry["id"] == act.content["type"]) { None } else { Some(object(&code)) }
}

/// An act has to say what the packages that were active before it ask for.
// [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1]
fn complete(record: &Record, shelf: &Shelf, act: &Act) -> Option<Value> {
    let found = defects(&among(shelf, &chosen(record, Some(&act.identity))), shelf, &act.content);
    let code = [("code", "act_content_not_valid".into()), ("act", act.identity.clone().into()), ("defects", found.clone().into())];
    if found.is_empty() { None } else { Some(object(&code)) }
}

/// The first reason not to admit the record, if there is one.
// [impl->feat~C-569~1] [impl->feat~C-1284~1] [impl->feat~C-301~1] [impl->feat~C-1267~1]
pub fn refusal(record: &Record, shelf: &Shelf) -> Option<Value> {
    let mut asked = record.acts.iter().filter(|act| act.content["type"] == ACTIVATION);
    let first = judge(record).map(|code| object(&[("code", code.into())]));
    let second = first.or(asked.find_map(|act| activation(record, shelf, act)));
    let third = second.or(record.acts.iter().find_map(|act| typed(record, shelf, act)));
    third.or(record.acts.iter().find_map(|act| complete(record, shelf, act)))
}

/// The active packages. A record that is not admitted activates none.
// [impl->feat~C-1449~1] [impl->feat~C-1292~1]
pub fn active<'a>(record: &Record, shelf: &'a Shelf) -> Vec<&'a Value> {
    let admitted = refusal(record, shelf).is_none();
    among(shelf, &if admitted { chosen(record, None) } else { Vec::new() })
}

/// Each package by its version, as every answer declares it.
// [impl->feat~C-1292~1] [impl->feat~C-1275~1] [impl->feat~C-493~1]
pub fn summary(active: &[&Value]) -> Value {
    let one = |package: &&Value| {
        object(&[
            ("id", package["id"].clone()),
            ("version", package["version"].clone()),
            ("requires", list(package, "requires").into()),
        ])
    };
    active.iter().map(one).collect()
}

/// A field, and whether an active package asks for it. The rest are optional.
// [impl->feat~C-1265~1] [impl->feat~C-1096~1]
fn described(active: &[&Value], field: &Value) -> Value {
    let optional = !asked(active, field, true);
    object(&[("id", field["id"].clone()), ("shape", field["shape"].clone()), ("optional", optional.into())])
}

/// What a package asks for before its activation: an approved product description with the fact that makes it applicable.
// [impl->feat~C-359~1]
fn needed(package: &Value) -> Value {
    let facts = package.get("applicability").into_iter();
    let one = |fact: &Value| object(&[("type", PRODUCT.into()), ("fact", fact["fact"].clone()), ("equals", fact["equals"].clone())]);
    let first: Value = facts.map(one).collect();
    object(&[("package", package["id"].clone()), ("version", package["version"].clone()), ("needs", first)])
}

/// A type with every field that the active packages give it, in the order of the packages.
// [impl->feat~C-1265~1] [impl->feat~C-1283~1] [impl->feat~C-1284~1]
fn composed(active: &[&Value], kind: &Value) -> Value {
    let fields = active.iter().flat_map(|package| list(package, "fields"));
    let own = fields.filter(|field| field["type"] == kind["id"]).map(|field| described(active, field));
    object(&[("id", kind["id"].clone()), ("class", kind["class"].clone()), ("fields", own.collect())])
}

/// What the active packages declare together, and the packages of this executable that the engine does not load.
// [impl->feat~C-1265~1] [impl->feat~C-1283~1] [impl->feat~C-1284~1] [impl->feat~C-359~1]
pub fn describe(active: &[&Value], shelf: &Shelf) -> Value {
    let types = active.iter().flat_map(|package| list(package, "types")).map(|kind| composed(active, kind));
    let rules = active.iter().flat_map(|package| list(package, "requirement_rules")).cloned();
    let others = shelf.loaded.iter().filter(|package| !is_base(package)).map(needed);
    let refused = shelf.refused.iter().map(|(id, code)| object(&[("package", id.clone().into()), ("defect", (*code).into())]));
    object(&[
        ("types", types.collect()),
        ("requirement_rules", rules.collect()),
        ("activations", others.collect()),
        ("not_loaded", refused.collect()),
    ])
}
