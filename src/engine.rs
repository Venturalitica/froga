//! Decide whether the record of a system is admitted. Nothing is read or written here.
use crate::output::object;
use serde_json::Value;

pub const RACI_ASSIGNMENT: &str = "froga/base:raci_assignment";

/// One act of the record, by its identity.
pub struct Act {
    pub identity: String,
    pub content: Value,
}

/// The record of one system: its acts, oldest first, and the state they leave.
pub struct Record {
    pub acts: Vec<Act>,
    pub merges: Vec<Value>,
    pub keyring: Value,
    pub organization: Value,
    pub raci: Value,
    pub repository: Value,
}

// [impl->feat~C-72~1]
fn hosted(account: &Value, repository: &Value) -> bool {
    ["forge", "instance"].iter().all(|field| {
        let given = repository[field].is_string();
        let same = account[field] == repository[field];
        if given && same { true } else { false }
    })
}

/// Only an account of the forge that hosts the repository can approve there.
// [impl->feat~C-72~1]
fn has_account(record: &Record, person: &Value) -> bool {
    let accounts = record.keyring[person.as_str().unwrap_or_default()]["accounts"].as_array();
    let numbered = accounts.into_iter().flatten().filter(|account| account["id"].is_u64());
    numbered.into_iter().any(|account| hosted(account, &record.repository))
}

// [impl->feat~C-301~1] [impl->feat~C-1429~1]
pub fn filled(value: &Value) -> bool {
    !value.as_str().unwrap_or_default().trim().is_empty()
}

// [impl->feat~C-301~1] [impl->feat~C-1429~1]
fn listed(letter: &str, people: &Value) -> bool {
    let known = ["R", "A", "C", "I"].contains(&letter);
    let named = people.as_array().is_some_and(|list| list.iter().all(filled));
    if known && named { true } else { false }
}

/// Only the four letters, each with a list of people.
// [impl->feat~C-301~1] [impl->feat~C-1429~1]
pub fn lettered(letters: &Value) -> bool {
    letters.as_object().is_some_and(|all| all.iter().all(|(letter, people)| listed(letter, people)))
}

/// Whether somebody has this letter for the assignment of letters itself.
// [impl->feat~C-301~1] [impl->feat~C-1429~1]
pub fn assigned(raci: &Value, letter: &str) -> bool {
    raci[RACI_ASSIGNMENT][letter].as_array().is_some_and(|list| !list.is_empty())
}

// [impl->feat~C-301~1]
fn complete(raci: &Value) -> bool {
    let formed = raci.as_object().is_some_and(|types| types.values().all(lettered));
    let proposer = assigned(raci, "R");
    let approver = assigned(raci, "A");
    if formed && proposer && approver { true } else { false }
}

// [impl->feat~C-23~1] [impl->feat~C-72~1] [impl->feat~C-1425~1]
pub fn people<'a>(letters: &'a Value, letter: &str) -> &'a [Value] {
    letters[letter].as_array().map(Vec::as_slice).unwrap_or_default()
}

// [impl->feat~C-23~1] [impl->feat~C-72~1]
fn check_letters(record: &Record, letters: &Value) -> Option<&'static str> {
    let accountable = people(letters, "A");
    if accountable.iter().any(|person| *person != accountable[0]) {
        return Some("more_than_one_accountable");
    }
    for letter in ["R", "A", "C", "I"] {
        if !people(letters, letter).iter().all(|person| has_account(record, person)) {
            return Some("letter_without_forge_account");
        }
    }
    None
}

/// The reason why the record is not admitted, if there is one.
// [impl->feat~C-301~1] [impl->feat~C-23~1] [impl->feat~C-72~1] [impl->feat~C-191~1]
pub fn refusal(record: &Record) -> Option<&'static str> {
    if !record.acts.first().is_some_and(|act| act.content["type"] == RACI_ASSIGNMENT) {
        return Some("first_act_is_not_a_raci_assignment");
    }
    if !record.acts.iter().all(|act| filled(&act.content["type"])) {
        return Some("act_without_type");
    }
    // The letters that a later assignment had before it are not kept yet, so nobody could say who had to approve it.
    if record.acts.iter().skip(1).any(|act| act.content["type"] == RACI_ASSIGNMENT) {
        return Some("raci_change_not_supported");
    }
    if !has_account(record, &record.organization["owner"]) {
        return Some("owner_without_forge_account");
    }
    let types = record.raci.as_object().into_iter().flatten();
    let found = types.map(|(_, letters)| check_letters(record, letters)).find(Option::is_some).flatten();
    if complete(&record.raci) { found } else { found.or(Some("raci_not_valid")) }
}

// [impl->feat~C-6~1] [impl->feat~C-278~1]
fn formed(merge: &Value) -> bool {
    let account = &merge["forge_account"];
    let texts = [&merge["merged_head"], &merge["node_id"], &merge["request"], &account["login"]];
    let written = texts.iter().all(|text| filled(text));
    let numbered = account["id"].is_u64();
    if written && numbered { true } else { false }
}

/// The person that the keyring links to an account.
// [impl->feat~C-6~1] [impl->feat~C-1425~1]
pub fn person<'a>(record: &'a Record, account: &Value) -> Option<&'a str> {
    let same = |known: &Value| ["forge", "instance", "id"].iter().all(|field| known[field] == account[field]);
    let linked = |entry: &Value| entry["accounts"].as_array().is_some_and(|all| all.iter().any(same));
    let people = record.keyring.as_object().into_iter().flatten();
    let mut found = people.filter(|_| hosted(account, &record.repository)).filter(|entry| linked(entry.1));
    found.next().map(|entry| entry.0.as_str())
}

/// Before the first act there are no letters: the owner of the organization approves it.
// [impl->feat~C-278~1] [impl->feat~C-6~1]
fn approver<'a>(record: &'a Record, act: &Act) -> &'a Value {
    let first = record.acts[0].identity == act.identity;
    let kind = act.content["type"].as_str().unwrap_or_default();
    if first { &record.organization["owner"] } else { &record.raci[kind]["A"][0] }
}

// [impl->feat~C-278~1]
fn merges<'a>(record: &'a Record, act: &Act) -> Vec<&'a Value> {
    record.merges.iter().filter(|merge| merge["node_id"] == act.identity.as_str()).collect()
}

/// The acts that no merge record approves yet.
// [impl->feat~C-278~1]
pub fn awaiting(record: &Record) -> Vec<String> {
    let pending = record.acts.iter().filter(|act| merges(record, act).is_empty());
    pending.map(|act| act.identity.clone()).collect()
}

// [impl->feat~C-278~1] [impl->feat~C-6~1]
fn wrongly_merged(record: &Record, act: &Act) -> Option<&'static str> {
    let merges = merges(record, act);
    // Nothing says which of two merges came last, so neither can stand for the act.
    if merges.len() > 1 {
        return Some("act_merged_more_than_once");
    }
    let merge = merges.first()?;
    match person(record, &merge["forge_account"]) {
        None => Some("merged_by_unlinked_account"),
        Some(person) => if approver(record, act) == person { None } else { Some("merged_without_accountable") },
    }
}

/// The reason why the merges do not approve the acts, if there is one.
// [impl->feat~C-278~1] [impl->feat~C-6~1]
fn merge_refusal(record: &Record) -> Option<&'static str> {
    if !record.merges.iter().all(formed) {
        return Some("merge_record_not_valid");
    }
    if !record.merges.iter().all(|merge| record.acts.iter().any(|act| merge["node_id"] == act.identity.as_str())) {
        return Some("merged_act_missing");
    }
    record.acts.iter().find_map(|act| wrongly_merged(record, act))
}

/// Every merge of every act. A merge record carries no sealed attestation, so none is attested.
// [impl->feat~C-1400~1] [impl->feat~C-6~1]
pub fn approvals(record: &Record) -> Vec<Value> {
    let approval = |merge: &Value| {
        let account = &merge["forge_account"];
        object(&[
            ("act", merge["node_id"].clone()),
            ("request", merge["request"].clone()),
            ("merged_head", merge["merged_head"].clone()),
            ("account", object(&[("id", account["id"].clone()), ("login", account["login"].clone())])),
            ("person", person(record, account).into()),
            ("attested", false.into()),
        ])
    };
    record.acts.iter().flat_map(|act| merges(record, act)).map(approval).collect()
}

/// The first reason not to admit the record. Without acts, the merges are the only thing to judge.
// [impl->feat~C-301~1] [impl->feat~C-278~1]
pub fn judge(record: &Record) -> Option<&'static str> {
    if record.acts.is_empty() { merge_refusal(record) } else { refusal(record).or(merge_refusal(record)) }
}
