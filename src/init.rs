//! `froga init`: propose the first act of a system, the assignment of its RACI letters.
use crate::engine::{Act, RACI_ASSIGNMENT, Record, assigned, filled, lettered, person, refusal, separated};
use crate::forge::{Address, Forge, address, escape, need, server, token};
use crate::identity::Mint;
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::proposal::{Proposal, open, pending, shown};
use crate::propose::mergeable;
use crate::record::{self, ACT_BRANCH, FORM_VERSION, folder, missing};
use crate::version::ENGINE_VERSION;
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::ExitCode;

/// Something under each name, and every name fit to be shown.
// [impl->feat~C-1429~1]
fn named(value: &Value) -> bool {
    value.as_object().is_some_and(|all| all.keys().all(|name| shown(name)))
}

// [impl->feat~C-1429~1] [impl->feat~C-17~1]
pub fn letters(raci: &Value) -> bool {
    let clear = named(raci);
    let formed = raci.as_object().into_iter().flatten().all(|(_, letters)| lettered(letters));
    if clear && formed { true } else { false }
}

/// Every piece of data that is absent or is not valid, by its place in the file.
// [impl->feat~C-1429~1] [impl->feat~C-552~1]
fn absent(data: &Value) -> Vec<String> {
    let checks = [
        ("system", shown(&text(&data["system"]))),
        ("organization.owner", filled(&data["organization"]["owner"])),
        ("organization.segregation_of_duties", data["organization"]["segregation_of_duties"].is_boolean()),
        ("people", named(&data["people"])),
        ("raci", letters(&data["raci"])),
        ("raci.froga/base:raci_assignment.R", assigned(&data["raci"], "R")),
        ("raci.froga/base:raci_assignment.A", assigned(&data["raci"], "A")),
    ];
    checks.iter().filter(|check| !check.1).map(|check| check.0.to_owned()).collect()
}

/// Whether a file or a link is in the place of a folder. Writing under it would delete it.
// [impl->feat~C-1458~1]
fn blocked(forge: &Forge, folder: &str, revision: &str) -> Result<bool, Stop> {
    let ends = folder.match_indices('/').map(|(end, _)| &folder[..end]);
    let found: Result<Vec<Option<Value>>, Stop> = ends.map(|place| forge.at(place, revision)).collect();
    found.map(|list| list.iter().flatten().any(|content| !content.is_array()))
}

/// Whether an open pull request already proposes the letters of this system.
// [impl->feat~C-1458~1]
fn proposed(forge: &Forge, folder: &str) -> Result<bool, Stop> {
    let heads = pending(forge)?;
    let found: Result<Vec<bool>, Stop> = heads.iter().map(|head| forge.has(&format!("{folder}{}", record::RACI), &head.revision)).collect();
    found.map(|list| list.contains(&true))
}

// [impl->feat~C-191~1]
fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

/// Froga identities by name, and the accounts the forge knows for each identity.
struct People {
    names: BTreeMap<String, String>,
    keyring: Value,
}

/// Look up each account. Two names with one account are one person.
// [impl->feat~C-72~1]
fn identify(forge: &Forge, mint: &mut Mint, people: &Value) -> Result<People, Stop> {
    let mut known = People { names: BTreeMap::new(), keyring: object(&[]) };
    let mut accounts: BTreeMap<u64, String> = BTreeMap::new();
    for (name, person) in people.as_object().into_iter().flatten() {
        match forge.account(&text(&person["account"]))? {
            None => {}
            Some(linked) => {
                let number = linked["id"].as_u64().unwrap_or_default();
                let identity = accounts.entry(number).or_insert_with(|| mint.identity()).clone();
                known.keyring[&identity] = object(&[("accounts", [linked].into_iter().collect())]);
                known.names.insert(name.clone(), identity);
            }
        }
    }
    Ok(known)
}

impl People {
    /// A person without an account stays as an empty identity, which the engine does not admit.
    // [impl->feat~C-72~1]
    fn identity(&self, name: &Value) -> Value {
        self.names.get(&text(name)).cloned().unwrap_or_default().into()
    }

    // [impl->feat~C-191~1]
    fn raci(&self, raci: &Value) -> Value {
        let mut all = object(&[]);
        for (act, letters) in raci.as_object().into_iter().flatten() {
            for (letter, people) in letters.as_object().into_iter().flatten() {
                let list = people.as_array().into_iter().flatten();
                all[act][letter] = list.map(|name| self.identity(name)).collect();
            }
        }
        all
    }
}

/// The state that the first act leaves, and the act itself.
// [impl->feat~C-191~1] [impl->feat~C-552~1]
fn compose(data: &Value, identity: &str, people: People, address: &Address) -> Record {
    let organization = &data["organization"];
    let act = object(&[
        ("type", RACI_ASSIGNMENT.into()),
        ("form_version", FORM_VERSION.into()),
        ("engine_version", ENGINE_VERSION.into()),
        ("repository", format!("{}/{}/{}", address.instance, address.owner, address.name).into()),
    ]);
    Record {
        acts: Vec::from([Act { identity: identity.to_owned(), content: act }]),
        engine: ENGINE_VERSION.into(),
        history: BTreeMap::new(),
        merges: Vec::new(),
        removed: Vec::new(),
        altered: Vec::new(),
        organization: object(&[
            ("owner", people.identity(&organization["owner"])),
            ("segregation_of_duties", organization["segregation_of_duties"].clone()),
        ]),
        raci: people.raci(&data["raci"]),
        keyring: people.keyring,
        repository: object(&[("forge", "github".into()), ("instance", address.instance.clone().into())]),
    }
}

// [impl->feat~C-191~1] [impl->feat~C-552~1]
fn files(folder: &str, system: &Value, record: &Record) -> Vec<(String, String)> {
    let engine = object(&[("engine_version", ENGINE_VERSION.into())]);
    let contents = [
        (record::CONFIGURATION.to_owned(), format!("system: {system}\n")),
        (format!("{}/{}.json", record::ACTS, record.acts[0].identity), record.acts[0].content.to_string()),
        (record::ENGINE.to_owned(), engine.to_string()),
        (record::KEYRING.to_owned(), record.keyring.to_string()),
        (record::ORGANIZATION.to_owned(), record.organization.to_string()),
        (record::RACI.to_owned(), record.raci.to_string()),
        (record::REPOSITORY.to_owned(), record.repository.to_string()),
    ];
    contents.into_iter().map(|(name, content)| (format!("{folder}{name}"), content)).collect()
}

/// What the owner reads before approving. Quotes keep a name or an account from notifying anybody.
// [impl->feat~C-191~1]
fn summary(data: &Value, people: &People) -> String {
    let organization = &data["organization"];
    let apart = if organization["segregation_of_duties"] == true { "yes" } else { "no" };
    let mut out = format!("Owner of the organization: `{}`\n\n", text(&organization["owner"]));
    out.push_str(&format!("Segregation of duties: {apart}\n\n| Person | GitHub account |\n|---|---|\n"));
    for (name, identity) in &people.names {
        let account = text(&people.keyring[identity]["accounts"][0]["login"]);
        out.push_str(&format!("| `{name}` | `{account}` |\n"));
    }
    out.push_str("\n| Act | Letter | People |\n|---|---|---|\n");
    for (act, letters) in data["raci"].as_object().into_iter().flatten() {
        for (letter, people) in letters.as_object().into_iter().flatten() {
            let list: Vec<String> = people.as_array().into_iter().flatten().map(|name| format!("`{}`", text(name))).collect();
            out.push_str(&format!("| `{act}` | {letter} | {} |\n", list.join(", ")));
        }
    }
    out
}

/// The account of the token opens the request that the owner merges. If the organization keeps the two apart, it has
/// to be the one of another person of the file. Otherwise nobody could approve the first act.
// [impl->feat~C-1461~1]
fn alone(forge: &Forge, record: &Record) -> Result<Option<&'static str>, Stop> {
    if !separated(record) {
        return Ok(None);
    }
    let account = forge.user()?;
    Ok(match person(&record.keyring, &record.repository, &account) {
        None => Some("proposer_without_identity"),
        Some(person) => if record.organization["owner"] == person { Some("proposer_is_the_approver") } else { None },
    })
}

/// Nothing is written until every check has passed.
// [impl->feat~C-191~1] [impl->feat~C-277~1] [impl->feat~C-282~1] [impl->feat~C-1458~1] [impl->feat~C-1459~1]
fn propose(mut forge: Forge, data: &Value, folder: &str) -> Result<Value, Stop> {
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    let head = forge.find(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    let head = head.ok_or_else(|| requires_person(Vec::from(["first_commit".to_owned()])))?;
    let parent = need(&head, "/object/sha")?;
    let present: Result<Vec<bool>, Stop> =
        [record::CONFIGURATION, record::RACI, record::FOLDER].iter().map(|name| forge.has(&format!("{folder}{name}"), &parent)).collect();
    let present = present?;
    let missing = missing(present[0], present[1]);
    if present[1] {
        return Err(rejected("raci_exists", missing));
    }
    if present[0] {
        return Err(rejected("configuration_exists", missing));
    }
    if present[2] {
        return Err(rejected("record_exists", missing));
    }
    if blocked(forge, folder, &parent)? {
        return Err(rejected("system_folder_is_not_a_folder", missing));
    }
    if proposed(forge, folder)? {
        return Err(rejected("initial_raci_proposed", missing));
    }
    mergeable(&repository)?;
    let mut mint = Mint::new();
    let act = mint.identity();
    let people = identify(forge, &mut mint, &data["people"])?;
    let known = data["people"].as_object().is_some_and(|all| all.len() == people.names.len());
    let body = summary(data, &people);
    let record = compose(data, &act, people, &forge.address);
    // Without this, the pull request would leave out a person of the file without saying so.
    let unknown = if known { None } else { Some("person_without_forge_account") };
    let refused = refusal(&record).or(unknown);
    let alone = if refused.is_none() { alone(forge, &record)? } else { None };
    match refused.or(alone) {
        None => write(forge, &act, Proposal {
            key: None,
            title: format!("Assign the initial RACI of {}", text(&data["system"])),
            branch: format!("{ACT_BRANCH}{act}"),
            base,
            parent,
            body,
            files: files(folder, &data["system"], &record),
        }),
        Some(code) => Err(rejected(code, missing)),
    }
}

/// One pull request, with a single act.
// [impl->feat~C-191~1] [impl->feat~C-277~1] [impl->feat~C-282~1]
fn write(forge: &Forge, act: &str, proposal: Proposal) -> Result<Value, Stop> {
    let opened = open(forge, &proposal)?;
    Ok(object(&[
        ("state", "proposed".into()),
        ("act", act.into()),
        ("branch", proposal.branch.into()),
        ("pull_request", opened.pull["html_url"].clone()),
    ]))
}

// [impl->feat~C-1429~1] [impl->feat~C-552~1]
fn prepare(file: &str, folder: &str) -> Result<Value, Stop> {
    let source = std::fs::read_to_string(file).map_err(|_| unavailable("init_file_not_read"))?;
    let data: Value = serde_json::from_str(&source).map_err(|_| unavailable("init_file_not_valid"))?;
    let token = token();
    let place = address(&text(&data["repository"]), &server());
    let mut missing = absent(&data);
    if place.is_none() {
        missing.insert(0, "repository".to_owned());
    }
    if token.is_empty() {
        missing.push("GITHUB_TOKEN".to_owned());
    }
    match place.filter(|_| missing.is_empty()) {
        None => Err(requires_person(missing)),
        Some(place) => propose(Forge::new(place, token)?, &data, folder),
    }
}

// [impl->feat~C-1427~1] [impl->feat~C-1429~1]
pub fn run(words: &[&str]) -> ExitCode {
    let options = words.get(1..).unwrap_or_default();
    let file = words.first().copied();
    let named = !file.unwrap_or_default().starts_with('-');
    match folder(options).filter(|_| named) {
        None => usage(),
        Some(folder) => {
            let done = file.ok_or_else(|| requires_person(Vec::from(["init.json".to_owned()]))).and_then(|file| prepare(file, &folder));
            match done {
                Ok(answer) => report(answer, 0),
                Err(stop) => report(stop.answer, stop.code),
            }
        }
    }
}
