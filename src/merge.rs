//! `froga record`: write down who merged the pull request of an act. It runs in the CI of the repository.
use crate::catalog::{active, summary};
use crate::engine::Record;
use crate::forge::{Forge, address, escape, need, server, token};
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::package;
use crate::proposal::{Proposal, open};
use crate::record::{ACT_BRANCH, ACTS, FOLDER, MERGES, configuration, folder, load, supported};
use serde_json::Value;
use std::process::ExitCode;

const RECORD_BRANCH: &str = "froga/att/";

// [impl->feat~C-1422~1]
fn number(word: &str) -> bool {
    let digits = word.chars().all(|sign| sign.is_ascii_digit());
    let begins = word.starts_with(|sign| sign != '0');
    if digits && begins { true } else { false }
}

/// Whether a file of a pull request leaves alone what the record already says. A renamed file has two names.
// [impl->feat~C-1422~1] [impl->feat~C-278~1]
fn harmless(file: &Value, place: &str) -> bool {
    let names = [&file["filename"], &file["previous_filename"]].map(|name| name.as_str().unwrap_or_default());
    let outside = !names.iter().any(|name| name.starts_with(&format!("{place}{FOLDER}/")));
    let added = file["status"] == "added";
    let merges = names[0].starts_with(&format!("{place}{MERGES}/"));
    if merges {
        return false;
    }
    if outside || added { true } else { false }
}

/// The act that a merged pull request brought to the default branch.
// The name of a branch proves nothing: the request itself has to add the file of the act.
// [impl->feat~C-1422~1] [impl->feat~C-278~1]
fn act(forge: &Forge, record: &Record, pull: &Value, place: &str, repository: &Value) -> Result<String, Stop> {
    let act = pull["head"]["ref"].as_str().unwrap_or_default().strip_prefix(ACT_BRANCH).unwrap_or_default().to_owned();
    let home = repository["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    let here = pull["head"]["repo"]["id"] == home;
    let landed = pull["base"]["ref"] == repository["default_branch"];
    let known = record.acts.iter().any(|held| held.identity == act);
    if here && landed && known {
        let path = format!("{place}{ACTS}/{act}.json");
        let files = forge.pages(&format!("/pulls/{}/files?", pull["number"]))?;
        // GitHub stops the list at a limit. What it leaves out cannot be judged.
        if pull["changed_files"] != files.len() {
            return Err(unavailable("forge_answer_not_valid"));
        }
        if !files.iter().all(|file| harmless(file, place)) {
            return Err(rejected("act_changes_the_record", Vec::new()));
        }
        if files.iter().any(|file| file["filename"] == path.as_str()) {
            return Ok(act);
        }
    }
    Err(rejected("not_an_act_of_this_system", Vec::new()))
}

/// Whether a merge record says the same. The name of an account can change, and its number cannot.
// [impl->feat~C-1422~1]
fn same(kept: &Value, merge: &Value) -> bool {
    let places = ["/forge_account/forge", "/forge_account/instance", "/forge_account/id", "/merged_head", "/node_id", "/request"];
    places.iter().all(|place| kept.pointer(place) == merge.pointer(place))
}

/// Everything is read again from the forge. The event that starts the CI only says where to look.
// [impl->feat~C-1422~1] [impl->feat~C-278~1]
fn settle(mut forge: Forge, record: &Record, number: &str, place: &str) -> Result<Value, Stop> {
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    let pull = forge.find(&forge.repository(&format!("/pulls/{number}")))?.unwrap_or_default();
    if pull["merged"] != true {
        return Err(rejected("pull_request_not_merged", Vec::new()));
    }
    let act = act(forge, record, &pull, place, &repository)?;
    let login = need(&pull, "/merged_by/login")?;
    let account = pull["merged_by"]["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    let merge = object(&[
        ("forge_account", object(&[
            ("forge", "github".into()),
            ("instance", forge.address.instance.clone().into()),
            ("id", account.into()),
            ("login", login.clone().into()),
        ])),
        ("merged_head", need(&pull, "/head/sha")?.into()),
        ("node_id", act.clone().into()),
        ("request", number.into()),
    ]);
    let head = forge.get(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    let parent = need(&head, "/object/sha")?;
    let path = format!("{place}{MERGES}/{number}.json");
    let mut answer = object(&[("state", "recorded".into()), ("act", act.into())]);
    if forge.has(&path, &parent)? {
        // The copy in this folder is the one to compare: a file that somebody else wrote is not a record.
        let equal = record.merges.iter().any(|kept| same(kept, &merge));
        return if equal { Ok(answer) } else { Err(rejected("merge_record_differs", Vec::new())) };
    }
    let branch = format!("{RECORD_BRANCH}{number}");
    if forge.find(&forge.repository(&format!("/git/ref/heads/{branch}")))?.is_some() {
        return Err(rejected("record_branch_exists", Vec::new()).on_branch(&branch));
    }
    let opened = open(forge, &Proposal {
        title: format!("Record the merge of pull request {number}"),
        branch: branch.clone(),
        base,
        parent,
        body: format!("`{login}` merged pull request {number}. This adds the record of that merge.\n"),
        files: Vec::from([(path, merge.to_string())]),
    })?;
    answer["branch"] = branch.clone().into();
    answer["pull_request"] = opened.pull["html_url"].clone();
    for way in ways(&repository) {
        if forge.merge(&opened.pull["number"], &opened.commit, way).map_err(|stop| stop.on_branch(&branch))? {
            return Ok(answer);
        }
    }
    // The rules of the repository can ask for a person here. The request stays open for them.
    let mut stop = requires_person(Vec::from(["merge_of_the_record".to_owned()])).on_branch(&branch);
    stop.answer["pull_request"] = answer["pull_request"].clone();
    Err(stop)
}

/// The ways to merge that the repository does not rule out. The rules of a branch can still refuse one of them.
// [impl->feat~C-1422~1]
fn ways(repository: &Value) -> Vec<&'static str> {
    let all = [("allow_merge_commit", "merge"), ("allow_squash_merge", "squash"), ("allow_rebase_merge", "rebase")];
    all.iter().filter(|way| repository[way.0] != false).map(|way| way.1).collect()
}

/// Every answer declares the packages that are active before the merge is recorded.
// [impl->feat~C-1422~1] [impl->feat~C-518~1] [impl->feat~C-1399~1] [impl->feat~C-1292~1]
fn prepare(number: &str, place: &str) -> Result<Value, Stop> {
    supported(place)?;
    let configured = configuration(place)?;
    let record = load(place)?;
    let packages = summary(&active(&record, &package::load()));
    let watched = configured.is_some_and(|found| found.control_plane);
    let mut done = attempt(&record, watched, number, place);
    let answer = match &mut done {
        Ok(answer) => answer,
        Err(stop) => &mut stop.answer,
    };
    answer["packages"] = packages;
    done
}

// [impl->feat~C-1422~1] [impl->feat~C-1429~1] [impl->feat~C-1399~1]
fn attempt(record: &Record, watched: bool, number: &str, place: &str) -> Result<Value, Stop> {
    if watched {
        return Err(rejected("control_plane_records_merges", Vec::new()));
    }
    let server = server();
    let repository = std::env::var("GITHUB_REPOSITORY").unwrap_or_default();
    let found = address(&format!("{}/{repository}", server.trim_end_matches('/')), &server);
    let token = token();
    let mut missing = Vec::new();
    if found.is_none() {
        missing.push("GITHUB_REPOSITORY".to_owned());
    }
    if token.is_empty() {
        missing.push("GITHUB_TOKEN".to_owned());
    }
    match found.filter(|_| missing.is_empty()) {
        None => Err(requires_person(missing)),
        Some(found) => settle(Forge::new(found, token)?, record, number, place),
    }
}

// [impl->feat~C-1422~1] [impl->feat~C-1427~1]
pub fn run(words: &[&str]) -> ExitCode {
    let request = words.first().copied().unwrap_or_default();
    match folder(words.get(1..).unwrap_or_default()).filter(|_| number(request)) {
        None => usage(),
        Some(place) => match prepare(request, &place) {
            Ok(answer) => report(answer, 0),
            Err(stop) => report(stop.answer, stop.code),
        },
    }
}
