//! `froga propose`: check an act and open the pull request that somebody else will review.
use crate::catalog::{active, deactivates, refusal, summary};
use crate::content::HEADER;
use crate::engine::{Act, Letters, RACI_ASSIGNMENT, Record, awaiting, filled, letters, person, separated, without_time};
use crate::forge::{Address, Forge, address, escape, need, server, token};
use crate::identity::Mint;
use crate::init;
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::package::{self, Shelf, text};
use crate::pending::DISMISSAL;
use crate::person_key::PERSON_KEY;
use crate::proposal::{Proposal, open, pending, readable, shown};
use crate::record::{ACT_BRANCH, ACTS, Configuration, ENGINE, FORM_VERSION, KEYRING, MERGES, ORGANIZATION, RACI, REPOSITORY, configuration, folder, signed, supported};
use crate::sign::{self, Local};
use crate::signature;
use crate::version::{ENGINE_VERSION, VERSION_CHANGE, WITHOUT_TIME, changes, holders, in_force};
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::ExitCode;

/// GitHub refuses a text of more than 65,536 characters, and by then the branch would be there. This stays well below.
const LONGEST_BODY: usize = 30_000;
/// GitHub stops the list of a folder here and does not say so.
const LONGEST_LIST: usize = 1000;

// [impl->feat~C-1424~1] [impl->feat~C-779~1]
pub fn refused(mut reason: Value) -> Stop {
    let mut stop = rejected("", Vec::new());
    reason["missing"] = Value::Array(Vec::new());
    stop.answer["rejection"] = reason;
    stop
}

/// Whether the record can take another act.
// [impl->feat~C-1424~1] [impl->feat~C-154~1] [impl->feat~C-709~1] [impl->feat~C-529~1]
fn ready(record: &Record, shelf: &Shelf, data: &Value) -> Result<(), Stop> {
    if !filled(&data["type"]) {
        return Err(requires_person(Vec::from(["type".to_owned()])));
    }
    if record.acts.is_empty() {
        return Err(rejected("initial_raci_not_recorded", Vec::new()));
    }
    match refusal(record, shelf) {
        None => {}
        // `froga status` gives the reason, except when the record still fixes another version.
        Some(reason) => return Err(if data["type"] == VERSION_CHANGE { refused(reason) } else { rejected("record_not_admitted", Vec::new()) }),
    }
    settled(record)
}

/// Stops while an act has no merge record in this copy. A package whose activation is not recorded yet asks for nothing,
/// and the next act would escape its rules.
// [impl->feat~C-1424~1] [impl->feat~C-1449~1] [impl->feat~C-1462~1]
pub fn settled(record: &Record) -> Result<(), Stop> {
    let waiting = awaiting(record);
    if waiting.is_empty() {
        return Ok(());
    }
    Err(refused(object(&[("code", "acts_awaiting_approval".into()), ("awaiting", waiting.into())])))
}

// [impl->feat~C-1424~1] [impl->feat~C-1267~1]
fn not_valid(defects: Vec<Value>) -> Stop {
    refused(object(&[("code", "act_content_not_valid".into()), ("defects", defects.into())]))
}

/// The act that the file asks for, if the engine would admit it at the end of this record.
// [impl->feat~C-154~1] [impl->feat~C-709~1] [impl->feat~C-1424~1] [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1] [impl->feat~C-529~1] [impl->feat~C-678~1]
fn judge(mut record: Record, shelf: &Shelf, data: &Value, identity: String) -> Result<Record, Stop> {
    let taken = HEADER.iter().chain(&[WITHOUT_TIME]).filter(|name| data.get(name).is_some());
    let taken: Vec<Value> = taken.map(|name| object(&[("code", "field_not_known".into()), ("field", (*name).into())])).collect();
    if !taken.is_empty() {
        return Err(not_valid(taken));
    }
    let mut content = data.clone();
    content["form_version"] = FORM_VERSION.into();
    content["engine_version"] = ENGINE_VERSION.into();
    let kept = without_time(&record);
    if [data["type"] == VERSION_CHANGE, kept.is_empty()] == [true, false] {
        content[WITHOUT_TIME] = kept.into();
    }
    record.acts.push(Act { identity, content });
    // The act that changes the version also rewrites the file that fixes it.
    record.engine = ENGINE_VERSION.into();
    match refusal(&record, shelf) {
        None => Ok(record),
        Some(reason) => {
            let mut reason = reason;
            // The act does not exist yet, so its identity says nothing.
            reason.as_object_mut().map(|all| all.remove("act"));
            Err(refused(reason))
        }
    }
}

/// The file names accounts, and the act names people. Whoever has no identity yet gets one with this act.
// [impl->feat~C-17~1] [impl->feat~C-72~1]
fn identify(forge: &Forge, mint: &mut Mint, record: &Record, data: &Value) -> Result<Value, Stop> {
    let keyring = letters(record, None).keyring;
    let mut done = data.clone();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let mut numbers: BTreeMap<u64, String> = BTreeMap::new();
    let mut brought = object(&[]);
    for (kind, letters) in data["raci"].as_object().into_iter().flatten() {
        for (letter, accounts) in letters.as_object().into_iter().flatten() {
            let mut list = Vec::new();
            for login in accounts.as_array().into_iter().flatten().map(text) {
                if !names.contains_key(login) {
                    let account = forge.account(login)?.ok_or_else(|| {
                        refused(object(&[("code", "account_not_found".into()), ("account", login.into())]))
                    })?;
                    let number = account["id"].as_u64().unwrap_or_default();
                    let held = person(&keyring, &record.repository, &account).map(str::to_owned);
                    let known = held.or_else(|| numbers.get(&number).cloned());
                    let identity = known.unwrap_or_else(|| {
                        let identity = mint.identity();
                        brought[&identity] = object(&[("accounts", [account].into_iter().collect())]);
                        identity
                    });
                    numbers.insert(number, identity.clone());
                    names.insert(login.to_owned(), identity);
                }
                list.push(Value::from(names[login].clone()));
            }
            done["raci"][kind][letter] = list.into();
        }
    }
    if brought != object(&[]) {
        done["accounts"] = brought;
    }
    Ok(done)
}

/// The letters as the person who approves can read them: by account, because an identity says nothing to anybody.
// [impl->feat~C-17~1] [impl->feat~C-1424~1]
fn table(raci: &Value) -> String {
    let mut out = "These letters replace all the previous ones.\n\n| Act | Letter | GitHub accounts |\n|---|---|---|\n".to_owned();
    for (kind, letters) in raci.as_object().into_iter().flatten() {
        for (letter, accounts) in letters.as_object().into_iter().flatten() {
            let list: Vec<String> = accounts.as_array().into_iter().flatten().map(|login| format!("`{}`", text(login))).collect();
            out.push_str(&format!("| `{kind}` | {letter} | {} |\n", list.join(", ")));
        }
    }
    out.push('\n');
    out
}

/// What the person who approves a change of version reads before the act.
// [impl->feat~C-529~1] [impl->feat~C-1424~1]
fn change(from: &Value) -> String {
    format!("This act changes the engine version of the system from `{}` to `{ENGINE_VERSION}`.\n\n", text(from))
}

/// What the person who approves an act that takes a package away reads before the act.
// [impl->feat~C-1424~1]
fn taken(act: &Act) -> String {
    let package = text(&act.content["package"]);
    if deactivates(act) {
        return format!("This act takes the package `{package}` out of the active ones.\n\n");
    }
    if act.content["type"] == DISMISSAL { format!("This act dismisses the activation of the package `{package}`.\n\n") } else { String::new() }
}

/// What the person who approves a key has to compare with what its person says, outside GitHub.
// [impl->feat~C-2~1] [impl->feat~C-1424~1]
fn linked(key: &str) -> String {
    format!("This act links a key to a person. Ask that person for the fingerprint of the key, outside GitHub, and compare it: `{}`.\n\n", signature::fingerprint(key))
}

/// Whether the copy in this folder has the same files as the default branch in a folder of the record.
// [impl->feat~C-1424~1]
fn current(forge: &Forge, place: &str, revision: &str, held: Vec<String>) -> Result<bool, Stop> {
    let found = forge.at(place, revision)?;
    let entries: Vec<&Value> = found.iter().filter_map(Value::as_array).flatten().collect();
    if entries.len() >= LONGEST_LIST {
        return Err(unavailable("forge_answer_not_valid"));
    }
    let names = entries.iter().map(|entry| text(&entry["name"])).filter_map(|name| name.strip_suffix(".json"));
    let mut names: Vec<String> = names.map(str::to_owned).collect();
    let mut held = held;
    names.sort();
    held.sort();
    Ok(names == held)
}

/// Whether the default branch says the same as this folder about the letters, the accounts and the engine.
// [impl->feat~C-1424~1] [impl->feat~C-1425~1]
fn same(forge: &Forge, record: &Record, place: &str, revision: &str) -> Result<bool, Stop> {
    let last = record.acts.len() - 1;
    let engine = &forge.read(&format!("{place}{ENGINE}"), revision)?["engine_version"];
    if engine != in_force(record, Some(&record.acts[last])) {
        return Ok(false);
    }
    let held = [(KEYRING, &record.keyring), (ORGANIZATION, &record.organization), (RACI, &record.raci), (REPOSITORY, &record.repository)];
    let found: Result<Vec<bool>, Stop> =
        held.iter().map(|(name, content)| forge.read(&format!("{place}{name}"), revision).map(|found| found == **content)).collect();
    if found?.contains(&false) {
        return Ok(false);
    }
    // The last act is the one to propose.
    let later = record.acts[..last].iter().skip(1).filter(|act| changes(act));
    let found: Result<Vec<bool>, Stop> =
        later.map(|act| forge.read(&format!("{place}{ACTS}/{}.json", act.identity), revision).map(|found| found == act.content)).collect();
    found.map(|all| !all.contains(&false))
}

/// Stop if this folder and the default branch do not say the same. The last act of the record is not there yet.
// [impl->feat~C-1424~1] [impl->feat~C-1462~1]
pub fn fresh(forge: &Forge, record: &Record, place: &str, revision: &str) -> Result<(), Stop> {
    let acts = record.acts[..record.acts.len() - 1].iter().map(|held| held.identity.clone()).collect();
    let merges = record.merges.iter().map(|merge| text(&merge["request"]).to_owned()).collect();
    for (name, held) in [(ACTS, acts), (MERGES, merges)] {
        if !current(forge, &format!("{place}{name}"), revision, held)? {
            return Err(rejected("copy_out_of_date", Vec::new()));
        }
    }
    if same(forge, record, place, revision)? { Ok(()) } else { Err(rejected("copy_out_of_date", Vec::new())) }
}

/// Stop before anybody signs an act that nobody could merge with its commits.
// [impl->feat~C-279~1]
pub fn mergeable(repository: &Value) -> Result<(), Stop> {
    // GitHub only says it to somebody who can write in the repository.
    if repository["allow_merge_commit"] == false { Err(rejected("merge_commits_not_allowed", Vec::new())) } else { Ok(()) }
}

/// Whether another act of this system is waiting in an open pull request. It could change what this act has to say.
// [impl->feat~C-1424~1]
fn waiting(forge: &Forge, place: &str) -> Result<bool, Stop> {
    let others = pending(forge)?;
    let found: Result<Vec<bool>, Stop> =
        others.iter().map(|other| forge.has(&format!("{place}{ACTS}/{}.json", other.act), &other.revision)).collect();
    found.map(|all| all.contains(&true))
}

/// The account of the token opens the pull request, so it has to be the one of a person with the R. If the
/// organization keeps the two apart, it cannot be the person who has to approve.
// [impl->feat~C-1425~1] [impl->feat~C-1461~1] [impl->feat~C-1477~1]
fn proposer(forge: &Forge, record: &Record, now: &Letters, kind: &str) -> Result<String, Stop> {
    let account = forge.user()?;
    match person(&now.keyring, &record.repository, &account) {
        None => Err(rejected("proposer_without_identity", Vec::new())),
        Some(person) => {
            let holds = |letter: &str| holders(&now.raci, kind, letter).iter().any(|one| one == person);
            // Each person proposes their own key.
            if [holds("R"), kind == PERSON_KEY] == [false, false] {
                return Err(rejected("proposer_not_responsible", Vec::new()));
            }
            let accountable = holds("A");
            let separated = [separated(record), kind != PERSON_KEY] == [true, true];
            if accountable && separated { Err(rejected("proposer_is_the_approver", Vec::new())) } else { need(&account, "/login") }
        }
    }
}

/// The key of the person who asks, once GitHub says that it is one of the keys that the account signs with.
// [impl->feat~C-2~1] [impl->feat~C-1424~1] [impl->feat~C-1425~1]
fn own_key(forge: &Forge, now: &Letters, record: &Record, key: &str) -> Result<Value, Stop> {
    let user = forge.get("/user")?;
    let login = need(&user, "/login")?;
    let account = forge.account(&login)?.ok_or_else(|| rejected("proposer_without_identity", Vec::new()))?;
    let person = person(&now.keyring, &record.repository, &account).ok_or_else(|| rejected("proposer_without_identity", Vec::new()))?;
    let found = forge.get(&format!("/users/{login}/ssh_signing_keys?per_page=100"))?;
    if !found.as_array().into_iter().flatten().any(|one| signature::key(text(&one["key"])).as_deref() == Ok(key)) {
        return Err(rejected("key_not_in_the_account", Vec::new()));
    }
    Ok(object(&[("type", PERSON_KEY.into()), ("person", person.into()), ("key", key.into()), ("account", account)]))
}

/// What the person who approves reads. Nothing in the act can end the block that shows it.
// [impl->feat~C-1424~1]
fn body(kind: &str, login: &str, path: &str, content: &str, table: &str) -> String {
    let letters = table.chars().count();
    let long = content.chars().count() + letters > LONGEST_BODY;
    let shown = if long { format!("The act is too long to show it here. Read it in `{path}`.\n") } else { format!("~~~json\n{content}~~~\n") };
    let table = if letters > LONGEST_BODY { "" } else { table };
    format!("`{login}` proposes this act: `{kind}`.\n\n{table}{shown}")
}

/// Nothing is written until every check has passed.
// [impl->feat~C-1424~1] [impl->feat~C-1425~1] [impl->feat~C-277~1] [impl->feat~C-1427~1] [impl->feat~C-529~1]
fn propose(mut forge: Forge, record: &Record, system: &str, place: &str, table: &str, key: Option<Local>) -> Result<Value, Stop> {
    let act = &record.acts[record.acts.len() - 1];
    let kind = text(&act.content["type"]);
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    let login = proposer(forge, record, &letters(record, None), kind)?;
    let head = forge.get(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    let parent = need(&head, "/object/sha")?;
    mergeable(&repository)?;
    fresh(forge, record, place, &parent)?;
    if waiting(forge, place)? {
        return Err(rejected("act_already_proposed", Vec::new()));
    }
    let path = format!("{place}{ACTS}/{}.json", act.identity);
    let content = readable(&act.content);
    let branch = format!("{ACT_BRANCH}{}", act.identity);
    let mut files = Vec::from([(path.clone(), content.clone())]);
    if kind == VERSION_CHANGE {
        files.push((format!("{place}{ENGINE}"), object(&[("engine_version", ENGINE_VERSION.into())]).to_string()));
    }
    let opened = open(forge, &Proposal {
        key,
        title: format!("Propose {kind} of {system}"),
        branch: branch.clone(),
        base,
        parent,
        body: body(kind, &login, &path, &content, table),
        files,
    })?;
    Ok(object(&[
        ("state", "proposed".into()),
        ("act", act.identity.clone().into()),
        ("branch", branch.into()),
        ("revision", opened.commit.into()),
        ("pull_request", opened.pull["html_url"].clone()),
    ]))
}

/// The repository that the first act names, or the one in `GITHUB_REPOSITORY` if it has moved since.
// [impl->feat~C-1429~1]
pub fn place(record: &Record) -> Option<Address> {
    let server = server();
    let named = std::env::var("GITHUB_REPOSITORY").unwrap_or_default();
    let first = text(&record.acts[0].content["repository"]);
    let url = if named.is_empty() { first.to_owned() } else { format!("{}/{named}", server.trim_end_matches('/')) };
    address(&url, &server)
}

// [impl->feat~C-1424~1] [impl->feat~C-1429~1] [impl->feat~C-1477~1]
fn attempt(record: Record, shelf: &Shelf, configured: Option<Configuration>, data: Value, folder: &str, key: Option<&str>) -> Result<Value, Stop> {
    ready(&record, shelf, &data)?;
    let kind = text(&data["type"]);
    let assignment = kind == RACI_ASSIGNMENT;
    let shapeless = !init::letters(&data["raci"]);
    if assignment && shapeless {
        return Err(not_valid(Vec::from([object(&[("code", "field_not_valid".into()), ("field", "raci".into())])])));
    }
    // froga writes the accounts itself, with what the forge says of each one.
    let given = data.get("accounts").is_some();
    if assignment && given {
        return Err(not_valid(Vec::from([object(&[("code", "field_not_known".into()), ("field", "accounts".into())])])));
    }
    let linking = kind == PERSON_KEY;
    // froga writes everything else in this act: who the person is, the key and the account that has it.
    let written = data.as_object().into_iter().flatten().filter(|(name, _)| *name != "type");
    let written: Vec<Value> = written.map(|(name, _)| object(&[("code", "field_not_known".into()), ("field", name.clone().into())])).collect();
    if [linking, !written.is_empty()] == [true, true] {
        return Err(not_valid(written));
    }
    if linking != key.is_some() {
        return Err(if linking { requires_person(Vec::from(["--key".to_owned()])) } else { unavailable("key_not_used") });
    }
    let local = key.map(sign::local).transpose()?;
    // The order of the acts is the order of their identities.
    let last = record.acts.iter().map(|act| act.identity.as_str()).next_back().unwrap_or_default();
    let mut mint = Mint::after(last);
    // The act of an assignment and the one of a key need the forge, to know whose each account is.
    let from = record.engine.clone();
    let asking = [assignment, linking].contains(&true);
    let record = if asking { record } else { judge(record, shelf, &data, mint.identity())? };
    let unled = holders(&letters(&record, None).raci, kind, "A").is_empty();
    if [unled, linking] == [true, false] {
        return Err(rejected("act_without_accountable", Vec::new()));
    }
    let token = token();
    let place = place(&record);
    let needs = [("froga.yaml", configured.as_ref().is_some_and(|found| shown(&found.name))), ("repository", place.is_some()), ("GITHUB_TOKEN", !token.is_empty())];
    let missing: Vec<String> = needs.iter().filter(|need| !need.1).map(|need| need.0.to_owned()).collect();
    match configured.zip(place).filter(|_| missing.is_empty()) {
        None => Err(requires_person(missing)),
        Some(ready) => {
            let forge = Forge::new(ready.1, token)?;
            if !asking {
                let last = &record.acts[record.acts.len() - 1];
                let note = if kind == VERSION_CHANGE { change(&from) } else { taken(last) };
                return propose(forge, &record, &ready.0.name, folder, &note, None);
            }
            let note = local.as_ref().map(|local| linked(&local.public)).unwrap_or_else(|| table(&data["raci"]));
            let data = match &local {
                None => identify(&forge, &mut mint, &record, &data)?,
                Some(local) => own_key(&forge, &letters(&record, None), &record, &local.public)?,
            };
            propose(forge, &judge(record, shelf, &data, mint.identity())?, &ready.0.name, folder, &note, local)
        }
    }
}

// [impl->feat~C-1424~1] [impl->feat~C-1429~1]
fn given(file: &str) -> Result<Value, Stop> {
    let source = std::fs::read_to_string(file).map_err(|_| unavailable("act_file_not_read"))?;
    serde_json::from_str(&source).map_err(|_| unavailable("act_file_not_valid"))
}

/// Every answer declares the packages that are active before the act.
// [impl->feat~C-1424~1] [impl->feat~C-518~1] [impl->feat~C-1292~1] [impl->feat~C-529~1]
fn prepare(file: &str, folder: &str, key: Option<&str>) -> Result<Value, Stop> {
    let data = given(file);
    // Without a file nobody knows which act was meant, and the file is what has to be corrected.
    supported(folder, data.as_ref().map_or(true, |data| data["type"] == VERSION_CHANGE))?;
    let configured = configuration(folder)?;
    let record = signed(folder)?;
    let shelf = package::load();
    let packages = summary(&active(&record, &shelf));
    let mut done = data.and_then(|data| attempt(record, &shelf, configured, data, folder, key));
    let answer = match &mut done {
        Ok(answer) => answer,
        Err(stop) => &mut stop.answer,
    };
    answer["packages"] = packages;
    done
}

// [impl->feat~C-1424~1] [impl->feat~C-1427~1] [impl->feat~C-1429~1]
pub fn run(words: &[&str]) -> ExitCode {
    let options = words.get(1..).unwrap_or_default();
    let (key, options) = match options.first().copied().unwrap_or_default() {
        "--key" => (options.get(1).copied(), options.get(2..).unwrap_or(&["--key"])),
        _ => (None, options),
    };
    let file = words.first().copied();
    let named = !file.unwrap_or_default().starts_with('-');
    match folder(options).filter(|_| named) {
        None => usage(),
        Some(folder) => {
            let done = file.ok_or_else(|| requires_person(Vec::from(["act.json".to_owned()]))).and_then(|file| prepare(file, &folder, key));
            match done {
                Ok(answer) => report(answer, 0),
                Err(stop) => report(stop.answer, stop.code),
            }
        }
    }
}
