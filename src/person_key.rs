//! The keys of the people of a system, and the acts that link each one to its person. Nothing is read or written here.
use crate::engine::{Act, RACI_ASSIGNMENT, Record, Step, letters, merged, merger, person};
use crate::output::object;
use crate::package::text;
use crate::signature::{fingerprint, key, proves, signer};
use crate::version::first_rules;
use serde_json::Value;

pub const PERSON_KEY: &str = "froga/base:person_key";

/// The acts that linked a key before another act entered the default branch. Without an act, all of them.
// [impl->feat~C-11~1]
pub fn linked<'a>(record: &'a Record, before: Option<&Act>) -> Vec<&'a Act> {
    merged(record, PERSON_KEY, before)
}

/// The person that a key belongs to.
// [impl->feat~C-16~1] [impl->feat~C-56~1]
pub fn holder<'a>(keys: &[&'a Act], key: &str) -> Option<&'a Value> {
    keys.iter().find(|act| act.content["key"] == key).map(|act| &act.content["person"])
}

/// The keys of the system, with the account that each one came from.
// [impl->feat~C-2~1]
pub fn keys(record: &Record) -> Value {
    let one = |act: &&Act| {
        let account = &act.content["account"];
        object(&[
            ("person", act.content["person"].clone()),
            ("fingerprint", fingerprint(text(&act.content["key"])).into()),
            ("account", object(&[("id", account["id"].clone()), ("login", account["login"].clone())])),
            ("act", act.identity.clone().into()),
        ])
    };
    linked(record, None).iter().map(one).collect()
}

/// The person who approved the letters that first named somebody.
// [impl->feat~C-622~1]
fn sponsor(record: &Record, person: &str) -> Option<String> {
    let later = merged(record, RACI_ASSIGNMENT, None).into_iter().find(|act| act.content["accounts"].get(person).is_some());
    merger(record, later.unwrap_or(&record.acts[0]))
}

/// Whether somebody who can do it signed that this key is of its person. The owner is the first one to have a key, so
/// nobody else can sign for it: in its place, the account of the owner has to merge the act.
// [impl->feat~C-621~1] [impl->feat~C-622~1]
pub fn authorized(record: &Record, act: &Act, signers: &[String]) -> bool {
    let person = &act.content["person"];
    let owner = &record.organization["owner"];
    let keys = linked(record, Some(act));
    let has = |who: &Value| keys.iter().any(|held| held.content["person"] == *who);
    let begins = [person == owner, !has(owner)] == [true, true];
    if begins {
        // Until the merge, nobody knows which account does it.
        return merger(record, act).is_none_or(|merger| *owner == merger);
    }
    // Whoever has a key already uses it for the next one.
    let other = if has(person) { person.clone() } else { sponsor(record, text(person)).into() };
    signers.iter().filter_map(|key| holder(&keys, key)).any(|who| [owner, &other].contains(&who))
}

/// The reason not to admit the act that links a key to a person, if there is one.
// [impl->feat~C-2~1] [impl->feat~C-16~1] [impl->feat~C-619~1] [impl->feat~C-621~1] [impl->feat~C-622~1] [impl->feat~C-510~1]
fn link(record: &Record, act: &Act) -> Option<&'static str> {
    let written = text(&act.content["key"]);
    let checked = key(written);
    let account = &act.content["account"];
    let known = letters(record, Some(act)).keyring;
    let named = person(&known, &record.repository, account);
    let formed = [named.is_some(), named == act.content["person"].as_str(), !text(&account["login"]).is_empty()] == [true; 3];
    if checked.is_err() {
        return checked.err();
    }
    if [formed, checked == Ok(written.to_owned())] != [true, true] {
        return Some("key_act_not_valid");
    }
    match holder(&linked(record, Some(act)), written) {
        None => {}
        Some(holder) => return Some(if *holder == act.content["person"] { "key_already_linked" } else { "signer_is_not_the_key_holder" }),
    }
    let merged = merger(record, act).is_some();
    // Not every command reads the history, and an act that nobody proposed yet has none.
    let steps = record.history.get(&act.identity)?;
    if steps.is_empty() {
        return if merged { Some("act_commits_not_found") } else { None };
    }
    let signers: Vec<String> = signers(record, act).into_iter().flatten().collect();
    if !signers.iter().any(|key| key == written) {
        return Some("key_not_proven");
    }
    if authorized(record, act, &signers) { signed(record, act) } else { Some("key_not_authorized") }
}

/// The keys that signed what an act says now, or the reasons not to admit their signatures.
// [impl->feat~C-619~1] [impl->feat~C-511~1] [impl->feat~C-56~1]
fn signers(record: &Record, act: &Act) -> Vec<Result<String, &'static str>> {
    let steps = record.history.get(&act.identity).map(Vec::as_slice).unwrap_or_default();
    // A commit from before the last change of the act signs something else.
    steps.iter().filter(|step| step.content == act.content).filter_map(Step::signer).collect()
}

/// The reason not to admit one signature of an act: it is not valid, or its key was not in the record at that moment.
// [impl->feat~C-11~1] [impl->feat~C-56~1] [impl->feat~C-511~1]
fn strange(record: &Record, act: &Act, signer: Result<String, &'static str>) -> Option<&'static str> {
    match signer {
        Err(code) => Some(code),
        Ok(key) => {
            let known = holder(&linked(record, None), &key).is_some();
            let late = if known { "act_before_its_key" } else { "key_not_attributable" };
            // The act that links a key has the signature of that key too.
            let own = act.content["key"] == key.as_str();
            if [holder(&linked(record, Some(act)), &key).is_some(), own].contains(&true) { None } else { Some(late) }
        }
    }
}

/// The reason not to admit an act for the signatures that its open request has already, as the forge gives them. The
/// copy of the person does not have those commits. Each check has a signature and the text that it signs.
// [impl->feat~C-1462~1] [impl->feat~C-11~1] [impl->feat~C-619~1]
pub fn unsound(record: &Record, act: &Act, checks: &[Value]) -> Option<&'static str> {
    let signers: Vec<_> = checks.iter().map(|check| signer(text(&check["signature"]), text(&check["payload"]).as_bytes())).collect();
    let linking = act.content["type"] == PERSON_KEY;
    let proven = signers.iter().flatten().any(|key| act.content["key"] == key.as_str());
    let missing = if [linking, proven] == [true, false] { Some("key_not_proven") } else { None };
    signers.into_iter().find_map(|signer| strange(record, act, signer)).or(missing)
}

/// The reason not to admit an act because of its own signatures, if it has them. Nobody has to sign it.
/// While the system has no key, no signature is checked.
// [impl->feat~C-11~1] [impl->feat~C-56~1] [impl->feat~C-511~1] [impl->feat~C-279~1]
fn signed(record: &Record, act: &Act) -> Option<&'static str> {
    let keys = linked(record, Some(act));
    let steps = record.history.get(&act.identity)?;
    // Squash and rebase leave out the commits that somebody signed. The first version let them pass.
    if [steps.is_empty(), merger(record, act).is_some(), !first_rules(act)] == [true; 3] {
        return Some("act_commits_not_found");
    }
    if keys.is_empty() {
        return None;
    }
    signers(record, act).into_iter().find_map(|signer| strange(record, act, signer))
}

/// The first reason not to admit an act for its keys or its signatures, if there is one.
// [impl->feat~C-11~1] [impl->feat~C-16~1] [impl->feat~C-56~1] [impl->feat~C-511~1] [impl->feat~C-619~1]
pub fn refusal(record: &Record) -> Option<Value> {
    let one = |act: &Act| {
        let code = if act.content["type"] == PERSON_KEY { link(record, act) } else { signed(record, act) };
        code.map(|code| object(&[("code", code.into()), ("act", act.identity.clone().into())]))
    };
    record.acts.iter().find_map(one)
}

/// The signature with which a person approved an act in their own computer. Only the last commit of the branch counts,
/// if it changes nothing and has a key of the person who merged. Any other approval has no signature of that person.
// [impl->feat~C-1463~1] [impl->feat~C-1464~1] [impl->feat~C-1465~1] [impl->feat~C-1466~1] [impl->feat~C-563~1]
pub fn personal(record: &Record, act: &Act) -> Value {
    let steps = record.history.get(&act.identity);
    let last = steps.and_then(|steps| steps.last()).filter(|step| step.empty);
    let key = last.and_then(Step::signer).and_then(Result::ok);
    let keys = linked(record, Some(act));
    let own = key.filter(|key| holder(&keys, key).and_then(Value::as_str).map(str::to_owned) == merger(record, act));
    match own {
        None => object(&[("state", "unsigned".into())]),
        Some(key) => object(&[
            ("state", "signed".into()),
            ("fingerprint", fingerprint(&key).into()),
            ("proves", proves(&key).into()),
        ]),
    }
}

/// Who signed each act, by the keys that the system had at that moment. A key that it did not have is of nobody known.
// [impl->feat~C-56~1] [impl->feat~C-11~1] [impl->feat~C-563~1]
pub fn signatures(record: &Record) -> Value {
    let one = |act: &Act, key: String| {
        let keys = linked(record, Some(act));
        // The act that links a key is signed with that key too.
        let own = Some(&act.content["person"]).filter(|_| act.content["key"] == key.as_str());
        let person = holder(&keys, &key).or(own).cloned().unwrap_or_default();
        let attribution = if person.is_null() { "not_attributable" } else { "attributable" };
        object(&[
            ("act", act.identity.clone().into()),
            ("fingerprint", fingerprint(&key).into()),
            ("person", person),
            ("attribution", attribution.into()),
            ("proves", proves(&key).into()),
        ])
    };
    let each = record.acts.iter().flat_map(|act| signers(record, act).into_iter().flatten().map(move |key| (act, key)));
    each.map(|(act, key)| one(act, key)).collect()
}

impl Step {
    /// The key that signed the commit, or the reason not to admit its signature. Nothing if nobody signed it.
    // [impl->feat~C-619~1] [impl->feat~C-511~1]
    fn signer(&self) -> Option<Result<String, &'static str>> {
        self.signature.as_ref().map(|armored| signer(armored, &self.payload))
    }
}
