//! Decide which packages the engine loads, and in which order. Nothing is read or written here.
use crate::base::{BASE, SOURCES, is_base};
use serde_json::Value;
use std::collections::BTreeMap;

const PACKAGE: &[&str] = &[
    "id", "version", "license", "requires_usage_license", "requires_attested_approval", "requires", "kind",
    "depends_on", "types", "fields", "requirement_rules", "covers_maps",
    "applicability", "regulated_product_legislation", "regulatory_classes",
];
const CLASS: &[&str] = &["id", "text", "citation", "pending_activations"];
/// What a field holds: words, yes or no, or a list of entries with a name each.
const SHAPES: &[&str] = &["text", "boolean", "items"];
/// The only type whose fields can be the fact of a condition.
pub const PRODUCT: &str = "froga/base:product_description";
const RULE: &[&str] = &["id", "type", "field", "fields", "origin", "reason", "legal_force", "citation", "condition"];

/// The packages in dependency order, and the reason for each one that is not loaded.
pub struct Shelf {
    pub loaded: Vec<Value>,
    pub refused: BTreeMap<String, &'static str>,
}

// [impl->feat~C-1265~1] [impl->feat~C-1284~1]
pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// The entries of a member that holds a list. An absent member holds none.
// [impl->feat~C-1265~1] [impl->feat~C-1284~1]
pub fn list<'a>(package: &'a Value, member: &str) -> &'a [Value] {
    package[member].as_array().map(Vec::as_slice).unwrap_or_default()
}

/// The packages that this one builds on. All of them build on the base package.
// [impl->feat~C-1277~1] [impl->feat~C-1283~1]
pub fn needs(package: &Value) -> Vec<&str> {
    let declared = list(package, "depends_on").iter().map(text);
    let base = [BASE].into_iter().filter(|_| !is_base(package));
    base.chain(declared).collect()
}

/// Whether a package brings the regulatory classes of a legislation.
// [impl->feat~C-361~1] [impl->feat~C-1454~1]
pub fn classifies(package: &Value) -> bool {
    package["kind"] == "classification"
}

/// Only the members that the engine can read. It must not drop in silence what a package asks for.
// [impl->feat~C-1288~1]
fn known(entry: &Value, members: &[&str]) -> bool {
    entry.as_object().is_some_and(|all| all.keys().all(|name| members.contains(&name.as_str())))
}

/// The build checks that a package says whether it needs a usage license. The engine loads it in both cases.
// [impl->feat~C-1288~1]
fn formed(package: &Value) -> bool {
    let kinds = if is_base(package) { [None; 3] } else { [Some("guidance"), Some("standard"), Some("classification")] };
    let kind = kinds.contains(&package["kind"].as_str());
    let lists = ["depends_on", "types", "fields", "requirement_rules", "covers_maps", "requires", "regulatory_classes"];
    let listed = lists.iter().all(|member| [package[*member].is_null(), package[*member].is_array()].contains(&true));
    let types = list(package, "types").iter().all(|entry| known(entry, &["id", "class"]));
    let classes = list(package, "types").iter().all(|entry| ["act", "node"].contains(&text(&entry["class"])));
    let fields = list(package, "fields").iter().all(|entry| known(entry, if is_base(package) { &["type", "id", "shape", "required"] } else { &["type", "id", "shape"] }));
    let shapes = list(package, "fields").iter().all(|entry| SHAPES.contains(&text(&entry["shape"])));
    let rules = list(package, "requirement_rules").iter().all(|entry| known(entry, RULE));
    // Only the base package asks for things that every system needs.
    let unasked = list(package, "requires").is_empty();
    let asked = [is_base(package), unasked].contains(&true);
    // The engine cannot leave out unattested approvals yet, so it does not load a package that needs attested ones.
    let unattested = package["requires_attested_approval"] == false;
    // Only standards map their clauses to another package, and the engine cannot read those maps yet.
    let mapped = !list(package, "covers_maps").is_empty();
    let unread = package["kind"] != "guidance";
    let maps = if mapped && unread { false } else { true };
    // Only a classification package has classes.
    let classed = ["regulated_product_legislation", "regulatory_classes"].iter().any(|member| package.get(member).is_some());
    let owned = [classifies(package), !classed].contains(&true);
    [known(package, PACKAGE), owned, kind, listed, types, classes, fields, shapes, rules, maps, asked, unattested].iter().all(|good| *good)
}

/// Whether each entry has a name of its own after the name of its package.
// [impl->feat~C-1282~1] [impl->feat~C-1284~1]
fn prefixed(package: &Value, member: &str) -> bool {
    let prefix = format!("{}:", text(&package["id"]));
    let names = list(package, member).iter().map(|entry| text(&entry["id"]).strip_prefix(&prefix));
    names.into_iter().all(|name| name.is_some_and(|name| !name.is_empty()))
}

// [impl->feat~C-1284~1]
fn unrepeated(package: &Value) -> bool {
    ["types", "fields", "requirement_rules", "regulatory_classes"].iter().all(|member| {
        let entries = list(package, member);
        // Two types can have the same field. A type or a requirement rule has its name to itself.
        let shared = *member == "fields";
        let scope = |entry: &Value| if shared { entry["type"].clone() } else { Value::Null };
        let named: Vec<(Value, &Value)> = entries.iter().map(|entry| (scope(entry), &entry["id"])).collect();
        named.iter().all(|one| named.iter().filter(|other| *other == one).count() == 1)
    })
}

/// The package itself and the ones that it declares it builds on.
// [impl->feat~C-1277~1]
fn reach<'a>(package: &'a Value, shelf: &'a Shelf) -> Vec<&'a Value> {
    let needed = needs(package);
    let others = shelf.loaded.iter().filter(|other| needed.contains(&text(&other["id"])));
    others.chain([package]).collect()
}

// [impl->feat~C-1299~1] [impl->feat~C-1332~1]
fn told(rules: &[Value], member: &str, required: bool) -> bool {
    let mut due = rules.iter().filter(|rule| [required, rule.get(member).is_some()].contains(&true));
    due.all(|rule| !text(&rule[member]).trim().is_empty())
}

/// One fact of the product description and the value it must have. That is the only condition the engine can read.
// [impl->feat~C-1310~1]
fn readable(condition: &Value, fields: &[&Value]) -> bool {
    let value = &condition["equals"];
    let written = !text(value).is_empty();
    let valued = [value.is_boolean(), written].contains(&true);
    let shape = Value::from(if value.is_boolean() { "boolean" } else { "text" });
    let shaped = known(condition, &["fact", "equals"]);
    let mut facts = fields.iter().filter(|field| field["type"] == PRODUCT);
    let fact = facts.any(|field| [&field["id"], &field["shape"]] == [&condition["fact"], &shape]);
    [shaped, fact, valued].iter().all(|good| *good)
}

/// The condition of a rule, and the fact that a package needs to be activated, if they are there, are written in the same way.
// [impl->feat~C-1310~1]
fn clear(entry: &Value, member: &str, fields: &[&Value]) -> bool {
    entry.get(member).is_none_or(|condition| readable(condition, fields))
}

/// A rule asks for one field of its type, or for every fact that a condition of an active package reads.
// [impl->feat~C-1277~1]
fn aimed(rule: &Value, fields: &[&Value]) -> bool {
    let one = fields.iter().any(|field| [&field["type"], &field["id"]] == [&rule["type"], &rule["field"]]);
    let facts = [&rule["fields"], &rule["type"]] == ["condition_facts", PRODUCT];
    if rule.get("fields").is_some() { [facts, rule.get("field").is_none()] == [true, true] } else { one }
}

/// Whether a text has the form of the identifier of a package, which the build also asks for: `froga/base`.
// [impl->feat~C-361~1]
fn identifies(id: &str) -> bool {
    let parts: Vec<&str> = id.split('/').collect();
    let written = |part: &&str| {
        let plain = part.chars().all(|sign| [sign.is_ascii_lowercase(), sign.is_ascii_digit(), sign == '-'].contains(&true));
        [plain, !part.is_empty()] == [true, true]
    };
    [parts.len() == 2, parts.iter().all(written)] == [true, true]
}

/// A class has a text, the citation that supports it and the packages that it leads to. A class that leads to none says
/// so with an empty list.
// [impl->feat~C-361~1]
fn classed(package: &Value) -> bool {
    let classes = list(package, "regulatory_classes");
    let whole = classes.iter().all(|class| {
        let written = [&class["text"], &class["citation"]].iter().all(|part| !text(part).trim().is_empty());
        let leads = class["pending_activations"].as_array().is_some_and(|all| {
            let alone = |id: &Value| all.iter().filter(|other| *other == id).count() == 1;
            all.iter().all(|id| [identifies(text(id)), alone(id)] == [true, true])
        });
        [known(class, CLASS), written, leads] == [true, true, true]
    });
    [whole, !classes.is_empty()] == [true, true]
}

/// The first reason not to load a package, if there is one.
// [impl->feat~C-1277~1] [impl->feat~C-1282~1] [impl->feat~C-1299~1] [impl->feat~C-1310~1] [impl->feat~C-1332~1] [impl->feat~C-1457~1] [impl->feat~C-1454~1] [impl->feat~C-361~1]
fn defect(package: &Value, shelf: &Shelf) -> Option<&'static str> {
    let reach = reach(package, shelf);
    let types: Vec<&Value> = reach.iter().flat_map(|one| list(one, "types")).map(|entry| &entry["id"]).collect();
    let fields: Vec<&Value> = reach.iter().flat_map(|one| list(one, "fields")).collect();
    let rules = list(package, "requirement_rules");
    let forces = ["mandatory", "guidance"];
    let guidance = package["kind"] == "guidance";
    let mapped = !list(package, "covers_maps").is_empty();
    // What only a classification package has to meet.
    let other = !classifies(package);
    let single = [list(package, "types").len() == 1, package["types"][0]["class"] == "act"] == [true, true];
    let checks = [
        ("form_not_known", formed(package)),
        ("guidance_with_covers_map", if guidance && mapped { false } else { true }),
        ("regulated_legislation_not_declared", [other, package["regulated_product_legislation"].is_boolean()].contains(&true)),
        ("classification_with_requirement_rules", [other, rules.is_empty()].contains(&true)),
        ("classification_without_one_act_type", [other, single].contains(&true)),
        ("regulatory_class_not_valid", [other, classed(package)].contains(&true)),
        ("class_without_prefix", prefixed(package, "regulatory_classes")),
        ("type_without_prefix", prefixed(package, "types")),
        ("field_without_prefix", prefixed(package, "fields")),
        ("rule_without_prefix", prefixed(package, "requirement_rules")),
        ("repeated_definition", unrepeated(package)),
        ("type_not_in_dependencies", list(package, "fields").iter().all(|field| types.contains(&&field["type"]))),
        ("rule_field_not_known", rules.iter().all(|rule| aimed(rule, &fields))),
        ("rule_without_origin", told(rules, "origin", guidance)),
        ("rule_without_reason", told(rules, "reason", guidance)),
        ("rule_without_legal_force", rules.iter().all(|rule| forces.contains(&text(&rule["legal_force"])))),
        ("rule_without_citation", told(rules, "citation", true)),
        ("condition_not_known", rules.iter().all(|rule| clear(rule, "condition", &fields))),
        ("applicability_not_known", clear(package, "applicability", &fields)),
        ("applicability_not_declared", [is_base(package), guidance, package.get("applicability").is_some()].contains(&true)),
    ];
    checks.iter().find(|check| !check.1).map(|check| check.0)
}

// [impl->feat~C-1283~1]
fn ready(package: &Value, shelf: &Shelf) -> bool {
    needs(package).iter().all(|id| shelf.loaded.iter().any(|other| other["id"] == *id))
}

/// Take, each time, the first package by name whose dependencies are loaded. The order of the sources does not matter.
// [impl->feat~C-1283~1] [impl->feat~C-1265~1] [impl->feat~C-1284~1]
pub fn load() -> Shelf {
    let sources = SOURCES.iter().map(|source| serde_json::from_str(source).unwrap_or_default());
    let mut waiting: BTreeMap<String, Value> = sources.map(|package: Value| (text(&package["id"]).to_owned(), package)).collect();
    let mut shelf = Shelf { loaded: Vec::new(), refused: BTreeMap::new() };
    for _ in SOURCES {
        let next = waiting.iter().find(|entry| ready(entry.1, &shelf)).map(|entry| entry.0.clone());
        let id = next.unwrap_or_default();
        match waiting.remove(&id) {
            None => {}
            Some(package) => match defect(&package, &shelf) {
                None => shelf.loaded.push(package),
                Some(code) => {
                    shelf.refused.insert(id, code);
                }
            },
        }
    }
    shelf.refused.extend(waiting.into_keys().map(|id| (id, "dependency_not_loaded")));
    shelf
}
