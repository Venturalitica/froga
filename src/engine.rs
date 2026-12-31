//! Decide whether the record of a system is admitted. Nothing is read or written here.
use crate::output::object;
use crate::package::list;
use crate::person_key::{PERSON_KEY, personal};
use crate::version::{VERSION_CHANGE, WITHOUT_TIME, changes, first_rules, holders};
use serde_json::Value;
use std::collections::BTreeMap;

pub const RACI_ASSIGNMENT: &str = "froga/base:raci_assignment";

/// One act of the record, by its identity.
pub struct Act {
    pub identity: String,
    pub content: Value,
}

/// One commit of the branch of an act: what the act said, what was signed and the signature, if somebody
/// signed the act there.
pub struct Step {
    pub content: Value,
    pub payload: Vec<u8>,
    pub signature: Option<String>,
    pub merge: bool,
    /// Whether the commit leaves every file as it was.
    pub empty: bool,
    /// The commit that it follows.
    pub before: String,
}

/// The record of one system: its acts, oldest first, and the state they leave.
pub struct Record {
    pub acts: Vec<Act>,
    /// The version of the engine that the system fixes.
    pub engine: Value,
    /// The commits that brought each act, oldest first. Empty if the copy does not have them.
    pub history: BTreeMap<String, Vec<Step>>,
    pub merges: Vec<Value>,
    /// The acts about packages that somebody took out of the record, and the acts that somebody changed after their merge.
    pub removed: Vec<String>,
    pub altered: Vec<String>,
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

/// The letters of a system and the accounts of its people at one moment.
pub struct Letters {
    pub raci: Value,
    pub keyring: Value,
}

/// Only an account of the forge that hosts the repository can approve there.
// [impl->feat~C-72~1]
fn has_account(keyring: &Value, repository: &Value, person: &Value) -> bool {
    let accounts = keyring[person.as_str().unwrap_or_default()]["accounts"].as_array();
    let numbered = accounts.into_iter().flatten().filter(|account| account["id"].is_u64());
    numbered.into_iter().any(|account| hosted(account, repository))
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
fn check_letters(keyring: &Value, repository: &Value, letters: &Value) -> Option<&'static str> {
    let accountable = people(letters, "A");
    if accountable.iter().any(|person| *person != accountable[0]) {
        return Some("more_than_one_accountable");
    }
    for letter in ["R", "A", "C", "I"] {
        if !people(letters, letter).iter().all(|person| has_account(keyring, repository, person)) {
            return Some("letter_without_forge_account");
        }
    }
    None
}

/// The keyring with the accounts that an assignment brings.
// [impl->feat~C-72~1] [impl->feat~C-15~1]
fn joined(keyring: &Value, act: &Act) -> Value {
    let mut all = keyring.as_object().cloned().unwrap_or_default();
    let brought = act.content["accounts"].as_object().into_iter().flatten();
    all.extend(brought.map(|(person, entry)| (person.clone(), entry.clone())));
    Value::Object(all)
}

/// Whether the accounts of an assignment are of people that the record did not have. Nobody can take the account or
/// the identity of somebody else.
// [impl->feat~C-72~1] [impl->feat~C-6~1]
fn new_people(keyring: &Value, repository: &Value, act: &Act) -> bool {
    let mut known = keyring.as_object().cloned().unwrap_or_default();
    let brought = &act.content["accounts"];
    let mut clear = [brought.is_null(), brought.is_object()].contains(&true);
    for (identity, entry) in brought.as_object().into_iter().flatten() {
        let accounts = entry["accounts"].as_array().map(Vec::as_slice).unwrap_or_default();
        let held = Value::Object(known.clone());
        let taken = accounts.iter().any(|account| person(&held, repository, account).is_some());
        let usable = has_account(&joined(&held, act), repository, &identity.as_str().into());
        // One account for each person, with its name: whoever approves reads the name.
        let single = accounts.len() == 1;
        let named = accounts.iter().all(account_formed);
        clear = [clear, usable, single, named, !taken, !known.contains_key(identity)] == [true; 6];
        known.insert(identity.clone(), entry.clone());
    }
    clear
}

/// When an act entered the default branch, or nothing if it has not. A record without a time goes before the ones
/// that have it.
// [impl->feat~C-6~1] [impl->feat~C-17~1]
fn moment<'a>(record: &'a Record, act: &'a Act) -> Option<(&'a str, &'a str)> {
    let merge = merges(record, act).into_iter().next()?;
    Some((merge["merged_at"].as_str().unwrap_or_default(), &act.identity))
}

/// The merged acts of a type, after the first act of the record, in the order in which they entered the default branch.
/// With an act, only the ones that entered before it.
// [impl->feat~C-17~1] [impl->feat~C-6~1] [impl->feat~C-665~1]
pub fn merged<'a>(record: &'a Record, kind: &str, before: Option<&Act>) -> Vec<&'a Act> {
    let limit = before.and_then(|act| moment(record, act));
    let later = record.acts.iter().skip(1).filter(|act| act.content["type"] == kind);
    let merged = later.filter_map(|act| moment(record, act).map(|entered| (entered, act)));
    let mut earlier: Vec<_> = merged.filter(|(entered, _)| limit.is_none_or(|limit| *entered < limit)).collect();
    earlier.sort_by_key(|(entered, _)| *entered);
    earlier.into_iter().map(|(_, act)| act).collect()
}

/// The letters and the accounts before an act entered the default branch. Without an act, the ones of now.
/// The first assignment has them in files of their own. Each later one has all of its letters, and the accounts it adds.
// [impl->feat~C-17~1] [impl->feat~C-6~1]
pub fn letters(record: &Record, before: Option<&Act>) -> Letters {
    let mut now = Letters { raci: record.raci.clone(), keyring: record.keyring.clone() };
    for act in merged(record, RACI_ASSIGNMENT, before) {
        now = Letters { raci: act.content["raci"].clone(), keyring: joined(&now.keyring, act) };
    }
    now
}

/// Whether the letters leave nobody who can propose the next ones: with the two duties apart, the person who has to
/// approve a change of letters cannot propose it.
// [impl->feat~C-1461~1] [impl->feat~C-17~1] [impl->feat~C-22~1]
fn locked(record: &Record, raci: &Value) -> bool {
    let accountable = people(&raci[RACI_ASSIGNMENT], "A");
    let alone = people(&raci[RACI_ASSIGNMENT], "R").iter().all(|person| accountable.contains(person));
    let apart = separated(record);
    if apart && alone { true } else { false }
}

/// The reason not to admit the letters that an assignment gives, if there is one.
// [impl->feat~C-301~1] [impl->feat~C-23~1] [impl->feat~C-72~1] [impl->feat~C-1461~1] [impl->feat~C-678~1]
fn check_assignment(record: &Record, act: &Act, raci: &Value, keyring: &Value) -> Option<&'static str> {
    let types = raci.as_object().into_iter().flatten();
    let found = types.map(|(_, letters)| check_letters(keyring, &record.repository, letters)).find(Option::is_some).flatten();
    let whole = if complete(raci) { None } else { Some("raci_not_valid") };
    let locked = [!first_rules(act), locked(record, raci)] == [true, true];
    found.or(whole).or(locked.then_some("nobody_can_change_the_letters"))
}

// [impl->feat~C-17~1] [impl->feat~C-72~1] [impl->feat~C-23~1] [impl->feat~C-678~1]
fn check_later(record: &Record, act: &Act) -> Option<&'static str> {
    if first_rules(act) {
        return Some("raci_change_not_supported");
    }
    let before = letters(record, Some(act)).keyring;
    if !new_people(&before, &record.repository, act) {
        return Some("accounts_not_valid");
    }
    check_assignment(record, act, &act.content["raci"], &joined(&before, act))
}

/// The reason why the record is not admitted, if there is one.
// [impl->feat~C-301~1] [impl->feat~C-23~1] [impl->feat~C-72~1] [impl->feat~C-191~1] [impl->feat~C-17~1]
pub fn refusal(record: &Record) -> Option<&'static str> {
    if !record.acts.first().is_some_and(|act| act.content["type"] == RACI_ASSIGNMENT) {
        return Some("first_act_is_not_a_raci_assignment");
    }
    if !record.acts.iter().all(|act| filled(&act.content["type"])) {
        return Some("act_without_type");
    }
    // Letters in the first act too would leave two answers to who has them.
    if ["raci", "accounts"].iter().any(|field| !record.acts[0].content[field].is_null()) {
        return Some("raci_not_valid");
    }
    if !has_account(&record.keyring, &record.repository, &record.organization["owner"]) {
        return Some("owner_without_forge_account");
    }
    let mut later = record.acts.iter().skip(1).filter(|act| act.content["type"] == RACI_ASSIGNMENT);
    check_assignment(record, &record.acts[0], &record.raci, &record.keyring).or_else(|| later.find_map(|act| check_later(record, act)))
}

/// The number that never changes, and the name at that moment.
// [impl->feat~C-6~1] [impl->feat~C-1460~1] [impl->feat~C-1430~1]
fn account_formed(account: &Value) -> bool {
    let named = filled(&account["login"]);
    let numbered = account["id"].is_u64();
    let told = [account["agent"].is_null(), account["agent"].is_boolean()].contains(&true);
    if named && numbered && told { true } else { false }
}

/// Times are compared as text, so all of them have the form that GitHub gives: `2026-12-28T14:14:40Z`.
// [impl->feat~C-6~1]
fn timed(time: &Value) -> bool {
    let text = time.as_str().unwrap_or_default();
    let shape: String = text.chars().map(|sign| if sign.is_ascii_digit() { '0' } else { sign }).collect();
    shape == "0000-00-00T00:00:00Z"
}

/// Earlier versions did not write who opened the request, nor when it was merged.
// [impl->feat~C-6~1] [impl->feat~C-278~1] [impl->feat~C-1460~1]
fn formed(merge: &Value) -> bool {
    let texts = [&merge["merged_head"], &merge["node_id"], &merge["request"]];
    let written = texts.iter().all(|text| filled(text));
    let opener = &merge["opened_by"];
    let opened = [opener.is_null(), account_formed(opener)].contains(&true);
    let time = &merge["merged_at"];
    let dated = [time.is_null(), timed(time)].contains(&true);
    let merged = account_formed(&merge["forge_account"]);
    if written && opened && dated && merged { true } else { false }
}

/// The person that the keyring links to an account.
// [impl->feat~C-6~1] [impl->feat~C-1425~1]
pub fn person<'a>(keyring: &'a Value, repository: &Value, account: &Value) -> Option<&'a str> {
    let same = |known: &Value| ["forge", "instance", "id"].iter().all(|field| known[field] == account[field]);
    let linked = |entry: &Value| entry["accounts"].as_array().is_some_and(|all| all.iter().any(same));
    let people = keyring.as_object().into_iter().flatten();
    let mut found = people.filter(|_| hosted(account, repository)).filter(|entry| linked(entry.1));
    found.next().map(|entry| entry.0.as_str())
}

/// The person who merged an act, as the record knew the accounts at that moment.
// [impl->feat~C-622~1] [impl->feat~C-6~1]
pub fn merger(record: &Record, act: &Act) -> Option<String> {
    let account = &merges(record, act).first()?["forge_account"];
    let held = letters(record, Some(act)).keyring;
    person(&held, &record.repository, account).map(str::to_owned)
}

/// Before the first act there are no letters: the owner of the organization approves it.
// [impl->feat~C-278~1] [impl->feat~C-6~1] [impl->feat~C-1477~1]
pub fn approver<'a>(record: &'a Record, raci: &'a Value, act: &Act) -> &'a Value {
    let first = record.acts[0].identity == act.identity;
    let kind = act.content["type"].as_str().unwrap_or_default();
    if first { &record.organization["owner"] } else { holders(raci, kind, "A").first().unwrap_or(&Value::Null) }
}

// [impl->feat~C-278~1]
fn merges<'a>(record: &'a Record, act: &Act) -> Vec<&'a Value> {
    record.merges.iter().filter(|merge| merge["node_id"] == act.identity.as_str()).collect()
}

/// The approved acts that entered the default branch before one act, or all of them, in the order in which they entered.
/// An act that nobody merged yet comes after all of them. Nobody can approve another act until the letters, which are in
/// the first one, are approved.
// [impl->feat~C-278~1] [impl->feat~C-343~1] [impl->feat~C-1041~1]
pub fn approved<'a>(record: &'a Record, before: Option<&Act>) -> Vec<&'a Act> {
    let limit = before.and_then(|act| moment(record, act));
    let lettered = record.acts.first().is_some_and(|act| moment(record, act).is_some());
    let entered = record.acts.iter().filter(|_| lettered).filter_map(|act| moment(record, act).map(|entered| (entered, act)));
    let mut earlier: Vec<_> = entered.filter(|(entered, _)| limit.is_none_or(|limit| *entered < limit)).collect();
    earlier.sort_by_key(|(entered, _)| *entered);
    earlier.into_iter().map(|(_, act)| act).collect()
}

/// Whether a merge record of one of these acts lacks its time, so that nobody knows which of them came last. The first
/// version did not write it, and its acts keep the order of their identities.
// [impl->feat~C-1041~1] [impl->feat~C-678~1]
pub fn unordered(record: &Record, acts: &[&Act]) -> bool {
    let timeless = without_time(record);
    let missing = acts.iter().filter(|act| !first_rules(act)).any(|act| timeless.contains(&act.identity.as_str().into()));
    [acts.len() > 1, missing] == [true, true]
}

/// The acts that no merge record approves yet.
// [impl->feat~C-278~1]
pub fn awaiting(record: &Record) -> Vec<String> {
    let pending = record.acts.iter().filter(|act| merges(record, act).is_empty());
    pending.map(|act| act.identity.clone()).collect()
}

/// Whether the organization asks for one person to propose and another to approve. Only a plain no is a no.
// [impl->feat~C-1461~1] [impl->feat~C-22~1]
pub fn separated(record: &Record) -> bool {
    record.organization["segregation_of_duties"] != false
}

/// Whether one person opened and merged the request, or nothing if the record does not say which person opened it:
/// an account that nobody has in the record, or that a program uses, does not name anybody.
// [impl->feat~C-579~1] [impl->feat~C-1461~1]
fn self_approved(record: &Record, keyring: &Value, merge: &Value) -> Option<bool> {
    let opener = &merge["opened_by"];
    let proposer = person(keyring, &record.repository, opener).filter(|_| opener["agent"] != true)?;
    Some(person(keyring, &record.repository, &merge["forge_account"]) == Some(proposer))
}

// [impl->feat~C-1461~1]
fn not_separated(record: &Record, keyring: &Value, merge: &Value) -> Option<&'static str> {
    let reason = match self_approved(record, keyring, merge) {
        None => if merge["opened_by"].is_null() { Some("proposer_not_recorded") } else { Some("proposer_not_a_known_person") },
        Some(same) => if same { Some("merged_by_its_proposer") } else { None },
    };
    reason.filter(|_| separated(record))
}

/// The approved acts whose merge records give no time. The first version did not write it.
// [impl->feat~C-665~1] [impl->feat~C-6~1]
pub fn without_time(record: &Record) -> Vec<Value> {
    let missing = record.acts.iter().filter(|act| merges(record, act).iter().any(|merge| merge["merged_at"].is_null()));
    missing.map(|act| act.identity.clone().into()).collect()
}

/// Whether a merge record lacks the time that says which letters and which version were in force. Before the first
/// change of letters it makes no difference. A change of version names the acts that it keeps without a time: with any
/// other one, nobody knows whether it came before.
// [impl->feat~C-17~1] [impl->feat~C-6~1] [impl->feat~C-665~1]
fn undated(record: &Record, act: &Act, merge: &Value) -> bool {
    let later = record.acts.iter().skip(1).filter(|held| !merges(record, held).is_empty()).filter(|held| changes(held));
    let kept = |held: &Act| list(&held.content, WITHOUT_TIME).contains(&act.identity.as_str().into());
    let mut apart = later.map(|held| if held.content["type"] == VERSION_CHANGE { !kept(held) } else { held.identity <= act.identity });
    let changed = apart.any(|apart| apart);
    let missing = merge["merged_at"].is_null();
    if changed && missing { true } else { false }
}

// [impl->feat~C-278~1] [impl->feat~C-6~1] [impl->feat~C-17~1] [impl->feat~C-1431~1] [impl->feat~C-1461~1] [impl->feat~C-676~1] [impl->feat~C-678~1]
fn wrongly_merged(record: &Record, act: &Act) -> Option<&'static str> {
    let merges = merges(record, act);
    // Nothing says which of two merges came last, so neither can stand for the act.
    if merges.len() > 1 {
        return Some("act_merged_more_than_once");
    }
    let merge = merges.first()?;
    let before = letters(record, Some(act));
    let account = &merge["forge_account"];
    let earlier = first_rules(act);
    let program = account["agent"] == true;
    if [program, earlier] == [true, false] {
        return Some("merged_by_agent_account");
    }
    match person(&before.keyring, &record.repository, account) {
        None => Some("merged_by_unlinked_account"),
        Some(person) => {
            // No letter approves a key. The signatures of the act do, whoever merges it.
            let unlettered = act.content["type"] == PERSON_KEY;
            let accountable = [unlettered, approver(record, &before.raci, act) == person].contains(&true);
            let free = [unlettered, earlier].contains(&true);
            let apart = not_separated(record, &before.keyring, merge).filter(|_| !free);
            if accountable { apart } else { Some("merged_without_accountable") }
        }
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
    // Without a time, no act can be judged: a change of letters could come before it or after it.
    if record.acts.iter().any(|act| merges(record, act).into_iter().any(|merge| undated(record, act, merge))) {
        return Some("merge_time_not_recorded");
    }
    record.acts.iter().find_map(|act| wrongly_merged(record, act))
}

/// The number and the name of an account, and the person that the record links to it.
// [impl->feat~C-15~1] [impl->feat~C-6~1]
fn identified(record: &Record, keyring: &Value, account: &Value) -> Value {
    object(&[
        ("id", account["id"].clone()),
        ("login", account["login"].clone()),
        ("person", person(keyring, &record.repository, account).into()),
    ])
}

/// Every merge of every act. A merge record carries no sealed attestation, so none is attested.
// [impl->feat~C-1400~1] [impl->feat~C-6~1] [impl->feat~C-15~1] [impl->feat~C-579~1] [impl->feat~C-1466~1]
pub fn approvals(record: &Record) -> Vec<Value> {
    let approval = |(act, merge): (&Act, &Value)| {
        let account = &merge["forge_account"];
        let keyring = &letters(record, Some(act)).keyring;
        let opener = Some(&merge["opened_by"]).filter(|opener| !opener.is_null());
        let opener = opener.map(|opener| identified(record, keyring, opener));
        object(&[
            ("act", merge["node_id"].clone()),
            ("request", merge["request"].clone()),
            ("merged_head", merge["merged_head"].clone()),
            ("account", object(&[("id", account["id"].clone()), ("login", account["login"].clone())])),
            ("person", person(keyring, &record.repository, account).into()),
            ("opened_by", opener.into()),
            ("self_approved", self_approved(record, keyring, merge).into()),
            ("personal_signature", personal(record, act)),
            ("attested", false.into()),
        ])
    };
    let each = record.acts.iter().flat_map(|act| merges(record, act).into_iter().map(move |merge| (act, merge)));
    each.map(approval).collect()
}

/// The first reason not to admit the record. Without acts, the merges are the only thing to judge.
// [impl->feat~C-301~1] [impl->feat~C-278~1]
pub fn judge(record: &Record) -> Option<&'static str> {
    if record.acts.is_empty() { merge_refusal(record) } else { refusal(record).or(merge_refusal(record)) }
}
