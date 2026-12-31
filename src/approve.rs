//! `froga approve`: sign an act with a key of the person who approves it, before that person merges it.
use crate::catalog::{active, refusal, summary};
use crate::engine::{Act, Record, approver, letters, person, separated};
use crate::forge::{Forge, escape, need, token};
use crate::merge::brought;
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::package::{self, Shelf};
use crate::person_key::{PERSON_KEY, authorized, holder, linked, unsound};
use crate::history::approval;
use crate::proposal::{Pending, pending, sign};
use crate::propose::{fresh, mergeable, place, refused, settled};
use crate::record::{ACT_BRANCH, ACTS, folder, signed, supported};
use crate::sign::{Local, local};
use crate::signature::{ARMOR, fingerprint, proves};
use crate::version::VERSION_CHANGE;
use serde_json::Value;
use std::process::ExitCode;

/// The reason why the signature of this person would not approve the act, if there is one.
// [impl->feat~C-1462~1] [impl->feat~C-16~1] [impl->feat~C-1465~1]
fn unfit(record: &Record, act: &Act, person: &str, key: &str) -> Option<&'static str> {
    match holder(&linked(record, None), key) {
        None => return Some("key_not_linked"),
        Some(holder) => if holder != person { return Some("signer_is_not_the_key_holder") },
    }
    // No letter approves a key. The people that the dossier knows already do, with their own.
    if act.content["type"] == PERSON_KEY {
        return if authorized(record, act, &[key.to_owned()]) { None } else { Some("key_not_authorized") };
    }
    if approver(record, &letters(record, None).raci, act) == person { None } else { Some("approver_not_accountable") }
}

/// The reason why this person would not be the second one, when the organization asks for two.
// [impl->feat~C-1461~1] [impl->feat~C-1462~1]
fn alone(record: &Record, act: &Act, user: &str, opener: &Value) -> Option<&'static str> {
    let opened = object(&[("forge", "github".into()), ("instance", record.repository["instance"].clone()), ("id", opener["id"].clone())]);
    let keyring = letters(record, None).keyring;
    // A program proposes for nobody.
    let reason = match person(&keyring, &record.repository, &opened).filter(|_| opener["type"] != "Bot") {
        None => Some("proposer_not_a_known_person"),
        Some(proposer) => if proposer == user { Some("proposer_is_the_approver") } else { None },
    };
    // No letter approves a key, so nobody has to be apart.
    let lettered = act.content["type"] != PERSON_KEY;
    reason.filter(|_| [separated(record), lettered] == [true, true])
}

/// Whether froga gave this name to an act. In another one, a sign could lead to a different address.
// [impl->feat~C-1462~1]
fn formed(name: &str) -> bool {
    let parts: Vec<&str> = name.split('-').collect();
    let sizes: Vec<usize> = parts.iter().map(|part| part.len()).collect();
    let plain = parts.concat().chars().all(|sign| "0123456789abcdef".contains(sign));
    // Its version is 7, and the next part begins with one of four signs.
    let version = name.chars().nth(14) == Some('7');
    let variant = name.chars().nth(19).is_some_and(|sign| "89ab".contains(sign));
    if [sizes == [8, 4, 4, 4, 12], plain, version, variant] == [true; 4] { true } else { false }
}

/// Whether a commit of the open request is about the act and about nothing else, and has what the act says now. The
/// engine only looks at the signatures of these commits.
// [impl->feat~C-1462~1] [impl->feat~C-619~1] [impl->feat~C-1464~1]
fn about(forge: &Forge, act: &Act, path: &str, commit: &str) -> Result<bool, Stop> {
    let whole = forge.get(&forge.repository(&format!("/commits/{commit}")))?;
    let files = whole["files"].as_array().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    let names: Vec<&Value> = files.iter().flat_map(|file| [&file["filename"], &file["previous_filename"]]).filter(|name| !name.is_null()).collect();
    let message = whole["commit"]["message"].as_str().unwrap_or_default().trim_end() == approval(path);
    let told = if names.is_empty() { message } else { names == [path] };
    let held = forge.read(path, commit)? == act.content;
    Ok([told, held] == [true, true])
}

/// The signatures that people made with SSH in the commits of the open request, each one with the text that it signs.
/// A merge has work of others, and its signature says nothing about the act.
// [impl->feat~C-1462~1] [impl->feat~C-619~1]
fn carried(forge: &Forge, act: &Act, path: &str, pull: &Value) -> Result<Vec<Value>, Stop> {
    let commits = forge.pages(&format!("/pulls/{}/commits?", pull["number"]))?;
    // GitHub stops the list at a limit. What it leaves out cannot be judged.
    if pull["commits"] != commits.len() {
        return Err(unavailable("forge_answer_not_valid"));
    }
    let mut checks = Vec::new();
    for one in commits.iter().filter(|one| one["parents"].as_array().is_some_and(|all| all.len() < 2)) {
        let check = &one["commit"]["verification"];
        let signed = check["signature"].as_str().unwrap_or_default().starts_with(ARMOR);
        if !signed {
            continue;
        }
        if about(forge, act, path, &need(one, "/sha")?)? {
            checks.push(check.clone());
        }
    }
    Ok(checks)
}

/// The person has read one revision, and signs that one or none. Nothing is written until every check has passed.
// [impl->feat~C-1462~1] [impl->feat~C-1463~1] [impl->feat~C-1464~1] [impl->feat~C-4~1]
fn approve(mut forge: Forge, mut record: Record, shelf: &Shelf, folder: &str, revision: &str, key: &Local) -> Result<Value, Stop> {
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    mergeable(&repository)?;
    let absent = || rejected("revision_not_proposed", Vec::new());
    let mut all: Vec<Pending> = pending(forge)?.into_iter().filter(|one| one.revision == revision).collect();
    // The person read one of them, and nobody knows which.
    if all.len() > 1 {
        return Err(rejected("revision_proposed_more_than_once", Vec::new()));
    }
    let found = all.pop().ok_or_else(absent)?;
    if !formed(&found.act) {
        return Err(rejected("not_an_act_of_this_system", Vec::new()));
    }
    let path = format!("{folder}{ACTS}/{}.json", found.act);
    let last = record.acts.last().map(|act| act.identity.clone()).unwrap_or_default();
    let content = forge.read(&path, revision)?;
    // Only the act that changes the version can start from another one.
    supported(folder, content["type"] == VERSION_CHANGE)?;
    record.engine = content["engine_version"].clone();
    record.acts.push(Act { identity: found.act.clone(), content });
    let pull = forge.get(&forge.repository(&format!("/pulls/{}", found.number)))?;
    if pull["head"]["sha"] != revision {
        return Err(absent());
    }
    brought(forge, &record, &pull, folder, &repository)?;
    // The engine takes the acts in the order of their names, and judges this one as the last.
    if found.act <= last {
        return Err(rejected("act_not_after_the_others", Vec::new()));
    }
    let head = forge.get(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    fresh(forge, &record, folder, &need(&head, "/object/sha")?)?;
    match refusal(&record, shelf) {
        None => {}
        Some(reason) => return Err(refused(reason)),
    }
    let act = &record.acts[record.acts.len() - 1];
    let account = forge.user()?;
    let keyring = letters(&record, None).keyring;
    let person = person(&keyring, &record.repository, &account).ok_or_else(|| rejected("approver_without_identity", Vec::new()))?;
    match unfit(&record, act, person, &key.public).or_else(|| alone(&record, act, person, &pull["user"])) {
        None => {}
        Some(code) => return Err(rejected(code, Vec::new())),
    }
    // A signature that froga does not admit would stop the whole dossier after the merge.
    match unsound(&record, act, &carried(forge, act, &path, &pull)?) {
        None => {}
        Some(code) => return Err(rejected(code, Vec::new())),
    }
    let branch = format!("{ACT_BRANCH}{}", found.act);
    let commit = sign(forge, key, &branch, revision, &approval(&path))?;
    Ok(object(&[
        ("state", "signed".into()),
        ("act", found.act.into()),
        ("content", act.content.clone()),
        ("approved_revision", revision.into()),
        ("revision", commit.into()),
        ("branch", branch.into()),
        ("person", person.into()),
        ("fingerprint", fingerprint(&key.public).into()),
        ("proves", proves(&key.public).into()),
        ("pull_request", pull["html_url"].clone()),
    ]))
}

// [impl->feat~C-1462~1] [impl->feat~C-1429~1]
fn attempt(record: Record, shelf: &Shelf, folder: &str, revision: &str, key: &str) -> Result<Value, Stop> {
    if record.acts.is_empty() {
        return Err(rejected("initial_raci_not_recorded", Vec::new()));
    }
    if refusal(&record, shelf).is_some() {
        return Err(rejected("record_not_admitted", Vec::new()));
    }
    settled(&record)?;
    let key = local(key)?;
    let token = token();
    let place = place(&record);
    let needs = [("repository", place.is_some()), ("GITHUB_TOKEN", !token.is_empty())];
    let missing: Vec<String> = needs.iter().filter(|need| !need.1).map(|need| need.0.to_owned()).collect();
    match place.filter(|_| missing.is_empty()) {
        None => Err(requires_person(missing)),
        Some(place) => approve(Forge::new(place, token)?, record, shelf, folder, revision, &key),
    }
}

/// Every answer declares the packages that are active before the act.
// [impl->feat~C-1462~1] [impl->feat~C-1292~1] [impl->feat~C-518~1]
fn prepare(revision: &str, folder: &str, key: &str) -> Result<Value, Stop> {
    supported(folder, true)?;
    let record = signed(folder)?;
    let shelf = package::load();
    let packages = summary(&active(&record, &shelf));
    let mut done = attempt(record, &shelf, folder, revision, key);
    let answer = match &mut done {
        Ok(answer) => answer,
        Err(stop) => &mut stop.answer,
    };
    // Without the right version, this executable cannot say which packages count.
    if answer["reason"] != "engine_version_mismatch" {
        answer["packages"] = packages;
    }
    done
}

/// Whether a word is the whole name of a commit. A part of it could name another one.
// [impl->feat~C-1462~1]
fn whole(word: &str) -> bool {
    let long = [40, 64].contains(&word.len());
    let plain = word.chars().all(|sign| "0123456789abcdef".contains(sign));
    if long && plain { true } else { false }
}

// [impl->feat~C-1462~1] [impl->feat~C-1427~1]
pub fn run(words: &[&str]) -> ExitCode {
    let given = [words.first().is_some_and(|word| whole(word)), words.get(1) == Some(&"--key"), words.len() > 2] == [true; 3];
    match folder(words.get(3..).unwrap_or_default()).filter(|_| given) {
        None => usage(),
        Some(folder) => match prepare(words[0], &folder, words[2]) {
            Ok(answer) => report(answer, 0),
            Err(stop) => report(stop.answer, stop.code),
        },
    }
}
