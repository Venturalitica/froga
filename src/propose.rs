//! `froga propose`: check an act and open the pull request that somebody else will review.
use crate::catalog::{active, refusal, summary};
use crate::content::HEADER;
use crate::engine::{Act, Record, awaiting, filled, people, person};
use crate::forge::{Address, Forge, address, escape, need, server, token};
use crate::identity::Mint;
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::package::{self, Shelf, text};
use crate::proposal::{Proposal, open, pending, readable, shown};
use crate::record::{ACT_BRANCH, ACTS, Configuration, ENGINE, ENGINE_VERSION, FORM_VERSION, KEYRING, MERGES, ORGANIZATION, RACI, REPOSITORY, configuration, folder, load, supported};
use serde_json::Value;
use std::process::ExitCode;

/// GitHub refuses a text of more than 65,536 characters, and by then the branch would be there. This stays well below.
const LONGEST_BODY: usize = 30_000;
/// GitHub stops the list of a folder here and does not say so.
const LONGEST_LIST: usize = 1000;

// [impl->feat~C-1424~1] [impl->feat~C-779~1]
fn refused(mut reason: Value) -> Stop {
    let mut stop = rejected("", Vec::new());
    reason["missing"] = Value::Array(Vec::new());
    // The act does not exist yet, so its identity says nothing.
    reason.as_object_mut().map(|all| all.remove("act"));
    stop.answer["rejection"] = reason;
    stop
}

/// The act that the file asks for, if the engine would admit it at the end of this record.
// [impl->feat~C-1424~1] [impl->feat~C-1267~1] [impl->feat~C-1408~1] [impl->feat~C-1409~1] [impl->feat~C-1410~1]
fn judge(mut record: Record, shelf: &Shelf, data: &Value) -> Result<Record, Stop> {
    if !filled(&data["type"]) {
        return Err(requires_person(Vec::from(["type".to_owned()])));
    }
    if record.acts.is_empty() {
        return Err(rejected("initial_raci_not_recorded", Vec::new()));
    }
    if refusal(&record, shelf).is_some() {
        return Err(rejected("record_not_admitted", Vec::new()));
    }
    // A package whose activation is not recorded yet asks for nothing, and this act would escape its rules.
    if !awaiting(&record).is_empty() {
        return Err(rejected("acts_awaiting_approval", Vec::new()));
    }
    let taken = HEADER.iter().filter(|name| data.get(name).is_some());
    let taken: Vec<Value> = taken.map(|name| object(&[("code", "field_not_known".into()), ("field", (*name).into())])).collect();
    if !taken.is_empty() {
        return Err(refused(object(&[("code", "act_content_not_valid".into()), ("defects", taken.into())])));
    }
    let mut content = data.clone();
    content["form_version"] = FORM_VERSION.into();
    content["engine_version"] = ENGINE_VERSION.into();
    // The order of the acts is the order of their identities.
    let last = record.acts.iter().map(|act| act.identity.as_str()).next_back().unwrap_or_default();
    let identity = Mint::after(last).identity();
    record.acts.push(Act { identity, content });
    match refusal(&record, shelf) {
        None => Ok(record),
        Some(reason) => Err(refused(reason)),
    }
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
    let engine = &forge.read(&format!("{place}{ENGINE}"), revision)?["engine_version"];
    if ![Value::Null, ENGINE_VERSION.into()].contains(engine) {
        return Ok(false);
    }
    let held = [(KEYRING, &record.keyring), (ORGANIZATION, &record.organization), (RACI, &record.raci), (REPOSITORY, &record.repository)];
    let found: Result<Vec<bool>, Stop> =
        held.iter().map(|(name, content)| forge.read(&format!("{place}{name}"), revision).map(|found| found == **content)).collect();
    found.map(|all| !all.contains(&false))
}

/// Whether another act of this system is waiting in an open pull request. It could change what this act has to say.
// [impl->feat~C-1424~1]
fn waiting(forge: &Forge, place: &str) -> Result<bool, Stop> {
    let others = pending(forge)?;
    let found: Result<Vec<bool>, Stop> =
        others.iter().map(|other| forge.has(&format!("{place}{ACTS}/{}.json", other.act), &other.revision)).collect();
    found.map(|all| all.contains(&true))
}

/// The account of the token opens the pull request, so it has to be the one of a person with the R.
// [impl->feat~C-1425~1]
fn proposer(forge: &Forge, record: &Record, kind: &str) -> Result<String, Stop> {
    let user = forge.get("/user")?;
    let number = user["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    let account = object(&[("forge", "github".into()), ("instance", forge.address.instance.clone().into()), ("id", number.into())]);
    match person(record, &account) {
        None => Err(rejected("proposer_without_identity", Vec::new())),
        Some(person) => {
            let responsible = people(&record.raci[kind], "R").iter().any(|one| one == person);
            if responsible { need(&user, "/login") } else { Err(rejected("proposer_not_responsible", Vec::new())) }
        }
    }
}

/// What the person who approves reads. Nothing in the act can end the block that shows it.
// [impl->feat~C-1424~1]
fn body(kind: &str, login: &str, path: &str, content: &str) -> String {
    let long = content.chars().count() > LONGEST_BODY;
    let shown = if long { format!("The act is too long to show it here. Read it in `{path}`.\n") } else { format!("~~~json\n{content}~~~\n") };
    format!("`{login}` proposes this act: `{kind}`.\n\n{shown}")
}

/// Nothing is written until every check has passed.
// [impl->feat~C-1424~1] [impl->feat~C-1425~1] [impl->feat~C-277~1] [impl->feat~C-1427~1]
fn propose(mut forge: Forge, record: &Record, system: &str, place: &str) -> Result<Value, Stop> {
    let act = &record.acts[record.acts.len() - 1];
    let kind = text(&act.content["type"]);
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    let login = proposer(forge, record, kind)?;
    let head = forge.get(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    let parent = need(&head, "/object/sha")?;
    let acts = record.acts.iter().filter(|held| held.identity != act.identity).map(|held| held.identity.clone()).collect();
    let merges = record.merges.iter().map(|merge| text(&merge["request"]).to_owned()).collect();
    for (name, held) in [(ACTS, acts), (MERGES, merges)] {
        if !current(forge, &format!("{place}{name}"), &parent, held)? {
            return Err(rejected("copy_out_of_date", Vec::new()));
        }
    }
    if !same(forge, record, place, &parent)? {
        return Err(rejected("copy_out_of_date", Vec::new()));
    }
    if waiting(forge, place)? {
        return Err(rejected("act_already_proposed", Vec::new()));
    }
    let path = format!("{place}{ACTS}/{}.json", act.identity);
    let content = readable(&act.content);
    let branch = format!("{ACT_BRANCH}{}", act.identity);
    let opened = open(forge, &Proposal {
        title: format!("Propose {kind} of {system}"),
        branch: branch.clone(),
        base,
        parent,
        body: body(kind, &login, &path, &content),
        files: Vec::from([(path, content)]),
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
fn place(record: &Record) -> Option<Address> {
    let server = server();
    let named = std::env::var("GITHUB_REPOSITORY").unwrap_or_default();
    let first = text(&record.acts[0].content["repository"]);
    let url = if named.is_empty() { first.to_owned() } else { format!("{}/{named}", server.trim_end_matches('/')) };
    address(&url, &server)
}

// [impl->feat~C-1424~1] [impl->feat~C-1429~1]
fn attempt(record: Record, shelf: &Shelf, configured: Option<Configuration>, file: &str, folder: &str) -> Result<Value, Stop> {
    let source = std::fs::read_to_string(file).map_err(|_| unavailable("act_file_not_read"))?;
    let data: Value = serde_json::from_str(&source).map_err(|_| unavailable("act_file_not_valid"))?;
    let record = judge(record, shelf, &data)?;
    let kind = text(&data["type"]);
    if people(&record.raci[kind], "A").is_empty() {
        return Err(rejected("act_without_accountable", Vec::new()));
    }
    let token = token();
    let place = place(&record);
    let needs = [("froga.yaml", configured.as_ref().is_some_and(|found| shown(&found.name))), ("repository", place.is_some()), ("GITHUB_TOKEN", !token.is_empty())];
    let missing: Vec<String> = needs.iter().filter(|need| !need.1).map(|need| need.0.to_owned()).collect();
    match configured.zip(place).filter(|_| missing.is_empty()) {
        None => Err(requires_person(missing)),
        Some(ready) => propose(Forge::new(ready.1, token)?, &record, &ready.0.name, folder),
    }
}

/// Every answer declares the packages that are active before the act.
// [impl->feat~C-1424~1] [impl->feat~C-518~1] [impl->feat~C-1292~1]
fn prepare(file: &str, folder: &str) -> Result<Value, Stop> {
    supported(folder)?;
    let configured = configuration(folder)?;
    let record = load(folder)?;
    let shelf = package::load();
    let packages = summary(&active(&record, &shelf));
    let mut done = attempt(record, &shelf, configured, file, folder);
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
    let file = words.first().copied();
    let named = !file.unwrap_or_default().starts_with('-');
    match folder(options).filter(|_| named) {
        None => usage(),
        Some(folder) => {
            let done = file.ok_or_else(|| requires_person(Vec::from(["act.json".to_owned()]))).and_then(|file| prepare(file, &folder));
            match done {
                Ok(answer) => report(answer, 0),
                Err(stop) => report(stop.answer, stop.code),
            }
        }
    }
}
