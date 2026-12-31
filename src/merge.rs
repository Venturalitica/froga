//! `froga record`: write down who merged the pull request of an act. It runs in the CI of the repository.
use crate::catalog::{active, summary};
use crate::engine::{RACI_ASSIGNMENT, Record};
use crate::forge::{Forge, address, escape, need, server, token};
use crate::output::{Stop, object, rejected, report, requires_person, unavailable, usage};
use crate::package::{self, text};
use crate::person_key::PERSON_KEY;
use crate::proposal::{Proposal, open};
use crate::record::{ACT_BRANCH, ACTS, ENGINE, FOLDER, MERGES, configuration, folder, load, supported};
use crate::version::{VERSION_CHANGE, first_rules};
use serde_json::Value;
use std::process::ExitCode;

const RECORD_BRANCH: &str = "froga/att/";

// [impl->feat~C-1422~1]
fn number(word: &str) -> bool {
    let digits = word.chars().all(|sign| sign.is_ascii_digit());
    let begins = word.starts_with(|sign| sign != '0');
    if digits && begins { true } else { false }
}

/// Whether a file of a pull request leaves alone what the record already says. A renamed file has two names. Only an act
/// that changes the version of the engine rewrites the file that fixes it.
// [impl->feat~C-1422~1] [impl->feat~C-278~1] [impl->feat~C-530~1]
fn harmless(file: &Value, place: &str, own: &str, changing: bool) -> bool {
    let names = [&file["filename"], &file["previous_filename"]].map(|name| name.as_str().unwrap_or_default());
    // Another system of the same repository has a record too.
    let outside = !names.iter().any(|name| name.split('/').any(|part| part == FOLDER));
    // Only the first act brings other files with it, and all of them are of its own record.
    let within = [own.ends_with('/'), names[0].starts_with(own)] == [true, true];
    let expected = [within, names[0] == own].contains(&true);
    let added = [file["status"] == "added", expected] == [true, true];
    let merges = names[0].starts_with(&format!("{place}{MERGES}/"));
    if merges {
        return false;
    }
    let fixed = names[0] == format!("{place}{ENGINE}");
    let moved = [changing, fixed, file["status"] == "modified"] == [true; 3];
    [outside, added, moved].contains(&true)
}

/// The act that a merged pull request brought to the default branch.
// The name of a branch proves nothing: the request itself has to add the file of the act.
// [impl->feat~C-1422~1] [impl->feat~C-278~1]
pub fn brought(forge: &Forge, record: &Record, pull: &Value, place: &str, repository: &Value) -> Result<String, Stop> {
    let act = pull["head"]["ref"].as_str().unwrap_or_default().strip_prefix(ACT_BRANCH).unwrap_or_default().to_owned();
    let home = repository["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    let here = pull["head"]["repo"]["id"] == home;
    let landed = pull["base"]["ref"] == repository["default_branch"];
    let held = record.acts.iter().find(|held| held.identity == act);
    let known = held.is_some();
    let first = record.acts.first().is_some_and(|held| held.identity == act);
    let changing = held.is_some_and(|held| held.content["type"] == VERSION_CHANGE);
    if here && landed && known {
        let path = format!("{place}{ACTS}/{act}.json");
        let files = forge.pages(&format!("/pulls/{}/files?", pull["number"]))?;
        let own = if first { format!("{place}{FOLDER}/") } else { path.clone() };
        // GitHub stops the list at a limit. What it leaves out cannot be judged.
        if pull["changed_files"] != files.len() {
            return Err(unavailable("forge_answer_not_valid"));
        }
        if !files.iter().all(|file| harmless(file, place, &own, changing)) {
            return Err(rejected("act_changes_the_record", Vec::new()));
        }
        if files.iter().any(|file| file["filename"] == path.as_str()) {
            return Ok(act);
        }
    }
    Err(rejected("not_an_act_of_this_system", Vec::new()))
}

/// An account as the forge gives it, and whether it belongs to a program.
// [impl->feat~C-1422~1] [impl->feat~C-1430~1] [impl->feat~C-1460~1]
fn account(forge: &Forge, user: &Value) -> Result<Value, Stop> {
    let agent = match user["type"].as_str().unwrap_or_default() {
        "Bot" => Ok(true),
        "User" => Ok(false),
        _ => Err(unavailable("forge_answer_not_valid")),
    };
    let number = user["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
    Ok(object(&[
        ("forge", "github".into()),
        ("instance", forge.address.instance.clone().into()),
        ("id", number.into()),
        ("login", need(user, "/login")?.into()),
        ("agent", agent?.into()),
    ]))
}

/// GitHub puts this account in the place of every account that no longer exists.
const DELETED: &str = "ghost";

// [impl->feat~C-1432~1]
fn reviewed(parameters: &Value) -> bool {
    parameters["required_approving_review_count"].as_u64().unwrap_or_default() > 0
}

/// What GitHub asks for before a merge into the default branch, as far as this token can see. GitHub does not let the
/// account that opened a request approve it, so a review that it asks for comes from another account.
// [impl->feat~C-1432~1] [impl->feat~C-1433~1]
fn protections(forge: &Forge, repository: &Value, base: &str) -> Result<Value, Stop> {
    let mut found = Vec::new();
    let rules = forge.seen(&forge.repository(&format!("/rules/branches/{}?per_page=100", escape(base))))?;
    let mut asked = rules.as_array().into_iter().flatten().filter(|rule| rule["type"] == "pull_request");
    let ruled = asked.any(|rule| reviewed(&rule["parameters"]));
    // The older way to protect a branch. The token of the CI is not allowed to read it.
    let older = if ruled { Value::Null } else { forge.seen(&forge.repository(&format!("/branches/{}/protection", escape(base))))? };
    let formerly = reviewed(&older["required_pull_request_reviews"]);
    if ruled || formerly {
        found.push("review_by_another_account");
    }
    // Only an organization can ask for the second factor, and only its owners can see it.
    let organized = repository["owner"]["type"] == "Organization";
    let organization = if organized { forge.seen(&format!("/orgs/{}", escape(&forge.address.owner)))? } else { Value::Null };
    if organization["two_factor_requirement_enabled"] == true {
        found.push("second_factor");
    }
    Ok(found.into())
}

/// Whether a merge record says the same. The name of an account can change, and its number cannot. A record of an
/// earlier version says less.
// [impl->feat~C-1422~1] [impl->feat~C-1460~1]
fn same(kept: &Value, merge: &Value) -> bool {
    let places = ["/forge_account/forge", "/forge_account/instance", "/forge_account/id", "/merged_head", "/node_id", "/request"];
    let later = ["/forge_account/agent", "/merged_at"];
    // GitHub can forget who opened the request.
    let opened = ["/opened_by/id", "/opened_by/agent"].iter().all(|place| {
        let (before, now) = (kept.pointer(place), merge.pointer(place));
        [before.is_none(), now.is_none(), before == now].contains(&true)
    });
    let equal = places.iter().all(|place| kept.pointer(place) == merge.pointer(place));
    let told = later.iter().all(|place| [None, merge.pointer(place)].contains(&kept.pointer(place)));
    if equal && told && opened { true } else { false }
}

/// Whether an assignment, or a key, links a name to the account of somebody else. The person who approved it read the names, and
/// the engine goes by the numbers.
// [impl->feat~C-72~1] [impl->feat~C-6~1] [impl->feat~C-2~1]
fn misnamed(forge: &Forge, record: &Record, act: &str) -> Result<bool, Stop> {
    let assignments = record.acts.iter().enumerate().filter(|(_, held)| held.content["type"] == RACI_ASSIGNMENT);
    let brought = assignments.filter(|(_, held)| held.identity == act);
    let brought = brought.map(|(order, held)| if order == 0 { &record.keyring } else { &held.content["accounts"] });
    let people = brought.filter_map(Value::as_object).flat_map(|people| people.values());
    let accounts = people.filter_map(|entry| entry["accounts"].as_array()).flatten();
    let key = record.acts.iter().filter(|held| [held.identity == act, held.content["type"] == PERSON_KEY] == [true, true]);
    let accounts = accounts.chain(key.map(|held| &held.content["account"]));
    let same: Result<Vec<bool>, Stop> = accounts
        .map(|account| forge.account(text(&account["login"])).map(|found| found.is_some_and(|found| found["id"] == account["id"])))
        .collect();
    same.map(|all| all.contains(&false))
}

/// Whether the merge kept the commits of the act. Squash and rebase write others, and the signatures stay out. The first
/// version admitted them, so its acts can still get their record.
// [impl->feat~C-279~1]
fn kept(forge: &Forge, record: &Record, pull: &Value, act: &str) -> Result<bool, Stop> {
    let head = &pull["head"]["sha"];
    let landed = need(pull, "/merge_commit_sha")?;
    let earlier = record.acts.iter().any(|held| [held.identity == act, first_rules(held)] == [true, true]);
    if [earlier, *head == landed.as_str()].contains(&true) {
        return Ok(true);
    }
    let merge = forge.get(&forge.repository(&format!("/git/commits/{landed}")))?;
    Ok(merge["parents"].as_array().into_iter().flatten().any(|parent| parent["sha"] == *head))
}

/// Everything is read again from the forge. The event that starts the CI only says where to look.
// [impl->feat~C-1422~1] [impl->feat~C-278~1] [impl->feat~C-1460~1] [impl->feat~C-1430~1] [impl->feat~C-1432~1]
fn settle(mut forge: Forge, record: &Record, number: &str, place: &str) -> Result<Value, Stop> {
    let repository = forge.open()?;
    let forge = &forge;
    let base = need(&repository, "/default_branch")?;
    let pull = forge.find(&forge.repository(&format!("/pulls/{number}")))?.unwrap_or_default();
    if pull["merged"] != true {
        return Err(rejected("pull_request_not_merged", Vec::new()));
    }
    let act = brought(forge, record, &pull, place, &repository)?;
    let login = need(&pull, "/merged_by/login")?;
    let mut merge = object(&[
        ("forge_account", account(forge, &pull["merged_by"])?),
        ("merged_at", need(&pull, "/merged_at")?.into()),
        ("merged_head", need(&pull, "/head/sha")?.into()),
        ("node_id", act.clone().into()),
        ("request", number.into()),
    ]);
    // GitHub gives no account when the one that opened the request no longer exists.
    let gone = [pull["user"].is_null(), pull["user"]["login"] == DELETED].contains(&true);
    if !gone {
        merge["opened_by"] = account(forge, &pull["user"])?;
    }
    let head = forge.get(&forge.repository(&format!("/git/ref/heads/{}", escape(&base))))?;
    let parent = need(&head, "/object/sha")?;
    let path = format!("{place}{MERGES}/{number}.json");
    let mut answer = object(&[("state", "recorded".into()), ("act", act.clone().into())]);
    if forge.has(&path, &parent)? {
        // The copy in this folder is the one to compare: a file that somebody else wrote is not a record.
        let equal = record.merges.iter().any(|kept| same(kept, &merge));
        return if equal { Ok(answer) } else { Err(rejected("merge_record_differs", Vec::new())) };
    }
    let branch = format!("{RECORD_BRANCH}{number}");
    if forge.find(&forge.repository(&format!("/git/ref/heads/{branch}")))?.is_some() {
        return Err(rejected("record_branch_exists", Vec::new()).on_branch(&branch));
    }
    if !kept(forge, record, &pull, &act)? {
        return Err(rejected("act_commits_not_merged", Vec::new()));
    }
    if misnamed(forge, record, &act)? {
        return Err(rejected("account_does_not_match", Vec::new()));
    }
    merge["protections"] = protections(forge, &repository, &base)?;
    let opened = open(forge, &Proposal {
        key: None,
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
    supported(place, false)?;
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
