//! The packages that are active in a system, and what they add up to. Nothing is read or written here.
use crate::base::{BASE, is_base};
use crate::classification::{classifier, declared as classes};
use crate::content::{asked, defects, described, met};
use crate::engine::{Act, Record, approved, awaiting, judge, unordered};
use crate::output::object;
use crate::package::{PRODUCT, Shelf, classifies, list, needs, text};
use crate::pending::{self, DISMISSAL};
use crate::person_key;
use crate::signature::profile;
use crate::version::{self, first_base};
use serde_json::Value;

pub const ACTIVATION: &str = "froga/base:package_activation";

/// Whether an act takes a package out of the active ones. It is an activation with a plain no.
// [impl->feat~C-354~1] [impl->feat~C-1450~1]
pub fn deactivates(act: &Act) -> bool {
    [act.content["type"] == ACTIVATION, act.content["active"] == false] == [true, true]
}

/// The packages that the merged acts leave active, before an act or now. An approval that is not attested counts too.
/// Nothing else activates or deactivates a package.
// [impl->feat~C-1449~1] [impl->feat~C-354~1]
pub fn chosen<'a>(record: &'a Record, before: Option<&Act>) -> Vec<&'a str> {
    let mut active = Vec::new();
    for act in approved(record, before).into_iter().filter(|act| act.content["type"] == ACTIVATION) {
        let id = text(&act.content["package"]);
        active.retain(|one| *one != id);
        active.extend([id].into_iter().filter(|_| !deactivates(act)));
    }
    active
}

/// The base package is active in every system. The rest keep the order in which they were loaded.
// [impl->feat~C-1449~1] [impl->feat~C-1283~1]
pub fn among<'a>(shelf: &'a Shelf, chosen: &[&str]) -> Vec<&'a Value> {
    let all = shelf.loaded.iter();
    all.filter(|package| [&[BASE], chosen].concat().contains(&text(&package["id"]))).collect()
}

/// The package, and every package that it builds on, directly or through another one. The first ones build on nothing.
// [impl->feat~C-154~1] [impl->feat~C-343~1]
pub fn chain<'a>(shelf: &'a Shelf, package: &'a Value) -> Vec<&'a Value> {
    let mut wanted = Vec::from([text(&package["id"])]);
    let mut chain = Vec::new();
    // A package is loaded after the ones that it builds on.
    for one in shelf.loaded.iter().rev() {
        if wanted.contains(&text(&one["id"])) {
            wanted.extend(needs(one));
            chain.insert(0, one);
        }
    }
    chain
}

/// The last act before another one that nobody approved yet, among the ones that match.
// [impl->feat~C-709~1] [impl->feat~C-711~1]
fn pending<'a>(record: &'a Record, before: &Act, matches: impl Fn(&Act) -> bool) -> Option<&'a str> {
    let waiting = awaiting(record);
    let earlier = record.acts.iter().take_while(|act| act.identity != before.identity);
    earlier.filter(|act| waiting.contains(&act.identity)).filter(|act| matches(act)).last().map(|act| act.identity.as_str())
}

/// What an act needs first and does not have: each package of the chain active, and the fact that makes it applicable in
/// the last approved product description. An activation does not need its own package active, and other acts do.
// [impl->feat~C-154~1] [impl->feat~C-343~1] [impl->feat~C-709~1] [impl->feat~C-711~1]
fn lacking(record: &Record, shelf: &Shelf, act: &Act, package: &Value) -> Vec<Value> {
    let active = [&[BASE], chosen(record, Some(act)).as_slice()].concat();
    let last = described(record, Some(act));
    let said = last.map(|held| &held.content).unwrap_or(&Value::Null);
    let mut found = Vec::new();
    for one in chain(shelf, package) {
        let fact = &one["applicability"];
        if !met(fact, said) {
            // A description that only waits for its approval can have the fact.
            let waiting = pending(record, act, |held| {
                let useful = [last.is_none(), met(fact, &held.content)].contains(&true);
                [held.content["type"] == PRODUCT, useful] == [true, true]
            });
            let described = [waiting.is_none(), last.is_some()] == [true, true];
            let lacks = if described { "result" } else { "approval" };
            found.push(object(&[
                ("type", PRODUCT.into()),
                ("act", waiting.or(last.map(|held| held.identity.as_str())).into()),
                ("fact", fact["fact"].clone()),
                ("equals", fact["equals"].clone()),
                ("lacks", lacks.into()),
            ]));
        }
        let id = &one["id"];
        let itself = [&act.content["type"], &act.content["package"]] == [&Value::from(ACTIVATION), id];
        let present = active.contains(&text(id));
        if ![itself, present].contains(&true) {
            let waiting = pending(record, act, |held| [&held.content["type"], &held.content["package"]] == [&Value::from(ACTIVATION), id]);
            found.push(object(&[("type", ACTIVATION.into()), ("act", waiting.into()), ("package", id.clone()), ("lacks", "approval".into())]));
        }
    }
    let first = &record.acts[0];
    let lettered = !awaiting(record).contains(&first.identity);
    if [lettered, found.is_empty()].contains(&true) {
        return found;
    }
    // Without the letters nothing is approved, whatever the later merge records say.
    Vec::from([object(&[("type", first.content["type"].clone()), ("act", first.identity.clone().into()), ("lacks", "approval".into())])])
}

/// The refusal of an act that names every step that is missing, if one is.
// [impl->feat~C-154~1] [impl->feat~C-343~1] [impl->feat~C-709~1] [impl->feat~C-711~1] [impl->feat~C-358~1]
fn early(record: &Record, shelf: &Shelf, act: &Act, package: &Value) -> Option<Value> {
    let lacking = lacking(record, shelf, act, package);
    if lacking.is_empty() {
        return None;
    }
    Some(object(&[
        ("code", "earlier_step_missing".into()),
        ("act", act.identity.clone().into()),
        ("package", package["id"].clone()),
        ("needs", lacking.into()),
    ]))
}

/// The reason not to take a package out of the active ones, if there is one: it is not there, or another active package
/// builds on it.
// [impl->feat~C-1276~1] [impl->feat~C-354~1]
fn deactivation(record: &Record, shelf: &Shelf, act: &Act, package: &Value) -> Option<Value> {
    let active = among(shelf, &chosen(record, Some(act)));
    let refuse = |code: &str| object(&[("code", code.into()), ("act", act.identity.clone().into()), ("package", package["id"].clone())]);
    if is_base(package) {
        return Some(refuse("package_always_active"));
    }
    if !active.contains(&package) {
        return Some(refuse("package_not_active"));
    }
    let above = active.iter().filter(|one| needs(one).contains(&text(&package["id"]))).map(|one| one["id"].clone());
    let above: Vec<Value> = above.collect();
    if above.is_empty() {
        return None;
    }
    let mut refusal = refuse("package_still_needed");
    refusal["needed_by"] = above.into();
    Some(refusal)
}

// [impl->feat~C-569~1] [impl->feat~C-154~1] [impl->feat~C-343~1] [impl->feat~C-709~1] [impl->feat~C-711~1] [impl->feat~C-1276~1]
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
    if first_base(act) {
        return None;
    }
    let version = &act.content["version"];
    let same = |package: &&Value| [&package["id"], &package["version"]] == [&act.content["package"], version];
    match shelf.loaded.iter().find(same) {
        None => Some(refuse("package_not_carried")),
        Some(package) => if deactivates(act) { deactivation(record, shelf, act, package) } else { early(record, shelf, act, package) },
    }
}

/// An act has to be of a type that a package declares, and that package has to be active before the act. If this
/// executable has the package, the refusal names the steps that lead to it. A classification also needs an approved
/// product description to which the legislation applies.
// [impl->feat~C-154~1] [impl->feat~C-343~1] [impl->feat~C-709~1] [impl->feat~C-711~1] [impl->feat~C-1284~1] [impl->feat~C-358~1]
fn typed(record: &Record, shelf: &Shelf, act: &Act) -> Option<Value> {
    let active = among(shelf, &chosen(record, Some(act)));
    let declares = |package: &Value| {
        let mut types = list(package, "types").iter().filter(|entry| entry["class"] == "act");
        types.any(|entry| entry["id"] == act.content["type"])
    };
    if active.iter().any(|package| declares(package)) {
        return classifier(&active, &act.content["type"]).and_then(|package| early(record, shelf, act, package));
    }
    let owner = shelf.loaded.iter().filter(|package| declares(package));
    let needs: Vec<Value> = owner.flat_map(|package| lacking(record, shelf, act, package)).collect();
    Some(object(&[
        ("code", "act_type_not_active".into()),
        ("act", act.identity.clone().into()),
        ("type", act.content["type"].clone()),
        ("needs", needs.into()),
    ]))
}

/// An act has to say what the packages that were active before it ask for. A product description decides the conditions
/// for itself, because it is the approved one as soon as it is merged.
// [impl->feat~C-1311~1] [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1]
fn complete(record: &Record, shelf: &Shelf, act: &Act) -> Option<Value> {
    let own = act.content["type"] == PRODUCT;
    let last = if own { Some(act) } else { described(record, Some(act)) };
    let said = last.map(|held| &held.content).unwrap_or(&Value::Null);
    let found = defects(&among(shelf, &chosen(record, Some(act))), shelf, &act.content, said);
    let code = [("code", "act_content_not_valid".into()), ("act", act.identity.clone().into()), ("defects", found.clone().into())];
    if found.is_empty() { None } else { Some(object(&code)) }
}

/// What somebody did to the record without an act: they took out an approved act about packages, or changed an act after
/// its merge.
// [impl->feat~C-354~1]
fn touched(record: &Record) -> Option<Value> {
    let removed = record.removed.first().map(|act| object(&[("code", "approved_act_removed".into()), ("act", act.clone().into())]));
    let altered = record.altered.first().map(|act| object(&[("code", "act_changed_after_its_merge".into()), ("act", act.clone().into())]));
    removed.or(altered)
}

/// Whether the last word depends on an order that the merge records do not give: between two product descriptions, between
/// two classifications of one legislation, or between the acts about packages once one of them takes a package away.
// [impl->feat~C-1041~1] [impl->feat~C-1450~1]
fn undated(record: &Record, shelf: &Shelf) -> bool {
    let acts = approved(record, None);
    let of = |kinds: &[&Value]| -> Vec<&Act> { acts.iter().copied().filter(|act| kinds.contains(&&act.content["type"])).collect() };
    let laws: Vec<&Value> = shelf.loaded.iter().filter(|package| classifies(package)).map(|law| &law["types"][0]["id"]).collect();
    let (product, activation, dismissal) = (Value::from(PRODUCT), Value::from(ACTIVATION), Value::from(DISMISSAL));
    let kinds = [&product].into_iter().chain(laws.iter().copied());
    let alone = kinds.into_iter().any(|kind| unordered(record, &of(&[kind])));
    let takes = acts.iter().any(|act| [deactivates(act), act.content["type"] == DISMISSAL].contains(&true));
    let together = unordered(record, &of(&[&[&activation, &dismissal], laws.as_slice()].concat()));
    [alone, [takes, together] == [true, true]].contains(&true)
}

/// Whether a record has the approval of an act about packages: it activates one or takes it away, or it gives a class.
// [impl->feat~C-354~1]
pub fn decides(record: &Record, shelf: &Shelf, identity: &str) -> bool {
    let all: Vec<&Value> = shelf.loaded.iter().collect();
    let held = approved(record, None).into_iter().find(|act| act.identity == identity);
    held.is_some_and(|act| {
        let kind = &act.content["type"];
        [kind == ACTIVATION, kind == DISMISSAL, classifier(&all, kind).is_some()].contains(&true)
    })
}

/// The first reason not to admit the record, if there is one.
// [impl->feat~C-569~1] [impl->feat~C-1284~1] [impl->feat~C-301~1] [impl->feat~C-1267~1] [impl->feat~C-527~1] [impl->feat~C-530~1] [impl->feat~C-665~1] [impl->feat~C-678~1] [impl->feat~C-619~1] [impl->feat~C-1041~1] [impl->feat~C-354~1]
pub fn refusal(record: &Record, shelf: &Shelf) -> Option<Value> {
    let mut asked = record.acts.iter().filter(|act| act.content["type"] == ACTIVATION);
    let known = version::unknown(record).or_else(|| judge(record).map(|code| object(&[("code", code.into())])));
    let first = known.or_else(|| version::refusal(record)).or_else(|| touched(record));
    let first = first.or_else(|| undated(record, shelf).then(|| object(&[("code", "merge_time_not_recorded".into())])));
    let second = first.or(asked.find_map(|act| activation(record, shelf, act)));
    let third = second.or(record.acts.iter().find_map(|act| typed(record, shelf, act)));
    let fourth = third.or(record.acts.iter().find_map(|act| complete(record, shelf, act)));
    let fifth = fourth.or_else(|| pending::refusal(record, shelf));
    fifth.or_else(|| person_key::refusal(record))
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
fn declared(active: &[&Value], field: &Value) -> Value {
    let optional = !asked(active, field, None);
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
    let own = fields.filter(|field| field["type"] == kind["id"]).map(|field| declared(active, field));
    object(&[("id", kind["id"].clone()), ("class", kind["class"].clone()), ("fields", own.collect())])
}

/// A requirement rule, and whether it applies to the product as the last approved description describes it.
// [impl->feat~C-1311~1]
fn applied(rule: &Value, description: &Value) -> Value {
    let mut rule = rule.clone();
    rule["applies"] = met(&rule["condition"], description).into();
    rule
}

/// What the active packages declare together, and the packages of this executable that the engine does not load.
// [impl->feat~C-1311~1] [impl->feat~C-1265~1] [impl->feat~C-1283~1] [impl->feat~C-1284~1] [impl->feat~C-359~1] [impl->feat~C-510~1] [impl->feat~C-361~1]
pub fn describe(record: &Record, active: &[&Value], shelf: &Shelf) -> Value {
    let last = described(record, None);
    let said = last.map(|held| &held.content).unwrap_or(&Value::Null);
    let types = active.iter().flat_map(|package| list(package, "types")).map(|kind| composed(active, kind));
    let rules = active.iter().flat_map(|package| list(package, "requirement_rules")).map(|rule| applied(rule, said));
    let others = shelf.loaded.iter().filter(|package| !is_base(package)).map(needed);
    let refused = shelf.refused.iter().map(|(id, code)| object(&[("package", id.clone().into()), ("defect", (*code).into())]));
    object(&[
        ("types", types.collect()),
        ("requirement_rules", rules.collect()),
        ("activations", others.collect()),
        ("classifications", classes(shelf, needed)),
        ("signature_algorithms", profile()),
        ("not_loaded", refused.collect()),
    ])
}
