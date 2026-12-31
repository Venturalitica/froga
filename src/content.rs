//! What an act says, compared with what the packages ask for. Nothing is read or written here.
use crate::catalog::ACTIVATION;
use crate::classification::{CLASS, classifier, declares};
use crate::engine::{Act, RACI_ASSIGNMENT, Record, approved, filled};
use crate::output::object;
use crate::package::{PRODUCT, Shelf, list, text};
use crate::pending::DISMISSAL;
use crate::person_key::PERSON_KEY;
use crate::version::{VERSION_CHANGE, WITHOUT_TIME};
use serde_json::Value;

/// What froga itself writes in every act.
pub const HEADER: [&str; 2] = ["form_version", "engine_version"];

/// Whether what a product description says meets a condition. A fact that it does not state meets none, and what has
/// no condition is always met.
// [impl->feat~C-1311~1] [impl->feat~C-154~1] [impl->feat~C-343~1]
pub fn met(condition: &Value, description: &Value) -> bool {
    [condition.is_null(), description[text(&condition["fact"])] == condition["equals"]].contains(&true)
}

/// Whether an active package asks for a field. A rule names its field, or asks for each fact that a condition reads.
/// Without a product description, a rule that only applies under a condition counts too.
// [impl->feat~C-1311~1] [impl->feat~C-1265~1] [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1]
pub fn asked(active: &[&Value], field: &Value, description: Option<&Value>) -> bool {
    let rules = || active.iter().flat_map(|package| list(package, "requirement_rules"));
    let read = rules().any(|rule| rule["condition"]["fact"] == field["id"]);
    let named = |rule: &Value| {
        let facts = rule["fields"] == "condition_facts";
        if read && facts { field["id"].clone() } else { rule["field"].clone() }
    };
    let mut counted = rules().filter(|rule| description.is_none_or(|said| met(&rule["condition"], said)));
    let required = field["required"] == true;
    let ruled = counted.any(|rule| [&rule["type"], &named(rule)] == [&field["type"], &field["id"]]);
    if required || ruled { true } else { false }
}

/// The fields that an act of a type can have. A product description can also state the fact that makes a package
/// applicable before that package is active: its activation needs that fact approved first.
// [impl->feat~C-1410~1] [impl->feat~C-359~1]
fn fields<'a>(active: &[&'a Value], shelf: &'a Shelf, kind: &Value) -> Vec<&'a Value> {
    let facts: Vec<&Value> = shelf.loaded.iter().map(|package| &package["applicability"]["fact"]).collect();
    let owned = |package: &Value| active.iter().any(|one| one["id"] == package["id"]);
    let all = shelf.loaded.iter().flat_map(|package| list(package, "fields").iter().map(move |field| (package, field)));
    let own = all.filter(|(_, field)| field["type"] == *kind);
    let fact = |field: &Value| [field["type"] == PRODUCT, facts.contains(&&field["id"])] == [true, true];
    own.filter(|(package, field)| [owned(package), fact(field)].contains(&true)).map(|(_, field)| field).collect()
}

/// An entry has a name of its own, so that another act can point at it, and a text.
// [impl->feat~C-1094~1] [impl->feat~C-1409~1]
fn itemized(entries: &[Value]) -> bool {
    let formed = entries.iter().all(|entry| {
        let whole = entry.as_object().is_some_and(|all| all.len() == 2);
        let written = [&entry["id"], &entry["text"]].iter().all(|part| filled(part));
        if whole && written { true } else { false }
    });
    let alone = entries.iter().all(|entry| entries.iter().filter(|other| other["id"] == entry["id"]).count() == 1);
    if formed && alone { true } else { false }
}

/// Nothing, or something with nothing in it.
// [impl->feat~C-1408~1] [impl->feat~C-1409~1]
fn empty(value: &Value) -> bool {
    let blank = value.as_str().is_some_and(|text| !text.contains(char::is_alphanumeric));
    let bare = value.as_array().is_some_and(Vec::is_empty);
    [value.is_null(), blank, bare].contains(&true)
}

/// What is wrong with the value of a field, if anything is.
// [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1]
fn wrong(field: &Value, value: &Value, needed: bool) -> Option<&'static str> {
    let absent = empty(value);
    if absent && needed {
        return Some("field_missing");
    }
    if value.is_null() {
        return None;
    }
    let shaped = match text(&field["shape"]) {
        "text" => filled(value),
        "boolean" => value.is_boolean(),
        _ => value.as_array().is_some_and(|entries| itemized(entries)),
    };
    let written = !absent;
    if shaped && written { None } else { Some("field_not_valid") }
}

/// What is wrong with the class of a classification, if anything is.
// [impl->feat~C-357~1] [impl->feat~C-360~1]
fn wrong_class(package: &Value, class: &Value) -> Option<&'static str> {
    let shape = object(&[("shape", "text".into())]);
    let unknown = !declares(package, class);
    wrong(&shape, class, true).or(unknown.then_some("regulatory_class_not_declared"))
}

/// One reason for each field that is absent, is not valid or does not belong to this type of act. The product description
/// decides which conditions are met.
// [impl->feat~C-1311~1] [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1] [impl->feat~C-779~1] [impl->feat~C-357~1] [impl->feat~C-360~1] [impl->feat~C-1370~1]
pub fn defects(active: &[&Value], shelf: &Shelf, content: &Value, description: &Value) -> Vec<Value> {
    let kind = &content["type"];
    let fields = fields(active, shelf, kind);
    let defect = |code: &str, field: &str| object(&[("code", code.into()), ("field", field.into())]);
    let judged = fields.iter().filter_map(|field| {
        let id = text(&field["id"]);
        wrong(field, &content[id], asked(active, field, Some(description))).map(|code| defect(code, id))
    });
    let package = classifier(active, kind);
    let classed = package.and_then(|package| wrong_class(package, &content[CLASS])).map(|code| defect(code, CLASS));
    // The members that froga reads itself: a dismissal has its package and its reason, and an activation can be the opposite.
    let read: &[(&str, &str, bool)] = match text(kind) {
        DISMISSAL => &[("package", "text", true), ("reason", "text", true)],
        ACTIVATION => &[("active", "boolean", false)],
        _ => &[],
    };
    let told = read.iter().filter_map(|(name, shape, needed)| {
        wrong(&object(&[("shape", (*shape).into())]), &content[*name], *needed).map(|code| defect(code, name))
    });
    let own: &[&str] = match text(kind) {
        RACI_ASSIGNMENT => &["type", "repository", "raci", "accounts"],
        ACTIVATION => &["type", "package", "version", "active"],
        DISMISSAL => &["type", "package", "reason"],
        PERSON_KEY => &["type", "person", "key", "account"],
        VERSION_CHANGE => &["type", WITHOUT_TIME],
        _ => if package.is_some() { &["type", CLASS] } else { &["type"] },
    };
    let known = |name: &str| [own.contains(&name), HEADER.contains(&name), fields.iter().any(|field| field["id"] == name)].contains(&true);
    let names = content.as_object().into_iter().flatten().map(|(name, _)| name.as_str());
    classed.into_iter().chain(told).chain(judged).chain(names.filter(|name| !known(name)).map(|name| defect("field_not_known", name))).collect()
}

/// The last approved product description before an act, or the last of all.
// [impl->feat~C-1094~1] [impl->feat~C-1311~1] [impl->feat~C-343~1]
pub fn described<'a>(record: &'a Record, before: Option<&Act>) -> Option<&'a Act> {
    approved(record, before).into_iter().filter(|act| act.content["type"] == PRODUCT).next_back()
}

/// The last approved product description, with each fact that the active packages know and whether it was gathered.
// [impl->feat~C-1094~1] [impl->feat~C-1098~1] [impl->feat~C-1099~1]
pub fn description(record: &Record, active: &[&Value], shelf: &Shelf) -> Option<Value> {
    let last = described(record, None)?;
    let fact = |field: &&Value| {
        let value = &last.content[text(&field["id"])];
        let mut fact = object(&[("id", field["id"].clone()), ("state", "not_gathered".into())]);
        if !value.is_null() {
            fact["state"] = "gathered".into();
            fact["value"] = value.clone();
        }
        fact
    };
    // A fact of a package that is not active is only there if the description states it.
    let asked = |field: &&&Value| {
        let stated = !last.content[text(&field["id"])].is_null();
        let owned = active.iter().any(|package| list(package, "fields").contains(field));
        [stated, owned].contains(&true)
    };
    let facts: Value = fields(active, shelf, &PRODUCT.into()).iter().filter(asked).map(fact).collect();
    Some(object(&[("act", last.identity.clone().into()), ("facts", facts)]))
}
