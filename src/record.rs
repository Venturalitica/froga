//! Where the record of a system lives, under the folder of that system.
use crate::base::is_base;
use crate::engine::{Act, Record, approved};
use crate::catalog::{decides, refusal};
use crate::history::{altered, history, past, rewritten};
use crate::output::{Stop, unavailable};
use crate::package;
use crate::version::{ENGINE_VERSION, judged};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{DirEntry, Metadata, symlink_metadata};
use std::io::ErrorKind;
use std::path::Path;

pub const FORM_VERSION: &str = "1.0";
pub const ACT_BRANCH: &str = "froga/act/";
pub const CONFIGURATION: &str = "froga.yaml";
pub const FOLDER: &str = ".froga";
pub const ACTS: &str = ".froga/acts";
pub const ENGINE: &str = ".froga/engine.json";
pub const KEYRING: &str = ".froga/keyring.json";
pub const MERGES: &str = ".froga/merges";
pub const ORGANIZATION: &str = ".froga/organization.json";
pub const RACI: &str = ".froga/raci.json";
pub const REPOSITORY: &str = ".froga/repository.json";

/// Something is there and it could not be read.
pub struct Unreadable;

impl From<Unreadable> for Stop {
    // [impl->feat~C-1088~1] [impl->feat~C-1089~1]
    fn from(_: Unreadable) -> Stop {
        unknown("configuration_not_read")
    }
}

/// Without the record, froga cannot say which packages are active.
// [impl->feat~C-1088~1] [impl->feat~C-518~1]
fn unknown(reason: &str) -> Stop {
    let mut stop = unavailable(reason);
    stop.answer["packages"] = Value::Array(Vec::new());
    stop
}

/// What `froga.yaml` says about the system.
pub struct Configuration {
    pub name: String,
    pub control_plane: bool,
}

/// The folder given with `--system`, ready to go before a path. It never leaves the repository.
// [impl->feat~C-1088~1] [impl->feat~C-1089~1]
pub fn folder(words: &[&str]) -> Option<String> {
    if words.is_empty() {
        return Some(String::new());
    }
    let named = words.len() == 2;
    let path = words.last().copied().unwrap_or_default().trim_end_matches('/');
    let inside = path.split('/').all(|part| !["", ".", ".."].contains(&part));
    let flagged = words[0] == "--system";
    if named && inside && flagged { Some(format!("{path}/")) } else { None }
}

/// What is at a path of this repository. A link, or a file in place of a folder, could lead out of it.
// [impl->feat~C-1088~1] [impl->feat~C-1089~1]
fn present(path: &str) -> Result<Option<Metadata>, Unreadable> {
    let folders = Path::new(path).ancestors().skip(1);
    if folders.filter_map(|folder| symlink_metadata(folder).ok()).any(|data| !data.is_dir()) {
        return Err(Unreadable);
    }
    match symlink_metadata(path) {
        Ok(data) => Ok(Some(data)),
        Err(error) => {
            // Do not mistake a read failure for an absent file.
            if error.kind() == ErrorKind::NotFound { Ok(None) } else { Err(Unreadable) }
        }
    }
}

// [impl->feat~C-1088~1] [impl->feat~C-1089~1]
fn read(path: &str) -> Result<Option<String>, Unreadable> {
    match present(path)? {
        None => Ok(None),
        Some(data) => {
            if data.is_file() {
                std::fs::read_to_string(path).map(Some).map_err(|_| Unreadable)
            } else {
                Err(Unreadable)
            }
        }
    }
}

// [impl->feat~C-1088~1]
fn state(path: &str) -> Result<Value, Unreadable> {
    match read(path)? {
        None => Ok(Value::Null),
        Some(text) => serde_json::from_str(&text).map_err(|_| Unreadable),
    }
}

/// Plain text means the same here and in YAML when it has none of its signs.
// [impl->feat~C-1089~1]
fn plain(value: &str) -> &str {
    let begins = value.starts_with(char::is_alphanumeric);
    let unmarked = !value.contains(['#', ':']);
    if begins && unmarked { value } else { "" }
}

/// The value of a key, or nothing if no line has it.
// One key per line is all this file holds; use a YAML parser when it holds more.
// [impl->feat~C-1089~1] [impl->feat~C-1399~1]
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| line.strip_prefix(key)).map(str::trim)
}

/// A name in double quotes is read as JSON.
// [impl->feat~C-1089~1] [impl->feat~C-1399~1]
pub fn configuration(folder: &str) -> Result<Option<Configuration>, Unreadable> {
    match read(&format!("{folder}{CONFIGURATION}"))? {
        None => Ok(None),
        Some(text) => {
            let given = value(&text, "system:").unwrap_or_default();
            let name = if given.starts_with('"') { serde_json::from_str(given).unwrap_or_default() } else { plain(given).to_owned() };
            // Another way to write this key must not pass for its absence. The name of a system can hold any text.
            let others = text.lines().filter(|line| !line.starts_with("system:"));
            let written = others.filter(|line| line.contains("control_plane")).count();
            let declared = value(&text, "control_plane:");
            let clear = [None, Some("true"), Some("false")].contains(&declared);
            let once = written == usize::from(declared.is_some());
            let named = !name.is_empty();
            if named && clear && once { Ok(Some(Configuration { name, control_plane: declared == Some("true") })) } else { Err(Unreadable) }
        }
    }
}

/// Stop if the record fixes a version of the engine that is not the one in this executable. Only the act that changes
/// the version can start from another one, and this engine has to know how to judge it.
// [impl->feat~C-518~1] [impl->feat~C-718~1] [impl->feat~C-529~1] [impl->feat~C-678~1]
pub fn supported(folder: &str, changing: bool) -> Result<(), Stop> {
    let engine = state(&format!("{folder}{ENGINE}"))?;
    if engine.is_null() {
        return Ok(());
    }
    let fixed = engine["engine_version"].as_str().ok_or(Unreadable)?;
    let from = [changing, judged(fixed)] == [true, true];
    if [from, fixed == ENGINE_VERSION].contains(&true) {
        return Ok(());
    }
    let mut stop = unknown("engine_version_mismatch");
    stop.answer["engine_version"] = fixed.into();
    Err(stop)
}

/// The JSON files of a folder by their names, in the order of the names.
// [impl->feat~C-1088~1]
fn inside(place: &str, data: &Metadata) -> Result<Vec<(String, Value)>, Unreadable> {
    let entries: std::io::Result<Vec<DirEntry>> = std::fs::read_dir(place).and_then(Iterator::collect);
    let entries = entries.ok().filter(|_| data.is_dir()).ok_or(Unreadable)?;
    let all = entries.iter().map(|entry| entry.file_name().to_string_lossy().into_owned());
    let mut names: Vec<String> = all.filter_map(|name| name.strip_suffix(".json").map(str::to_owned)).collect();
    names.sort();
    names.into_iter().map(|name| state(&format!("{place}/{name}.json")).map(|content| (name, content))).collect()
}

// [impl->feat~C-1088~1]
fn listed(place: &str) -> Result<Vec<(String, Value)>, Unreadable> {
    present(place).and_then(|found| found.map_or(Ok(Vec::new()), |data| inside(place, &data)))
}

// Identities sort by the time they were made, so their order is the order of the acts.
// [impl->feat~C-1088~1] [impl->feat~C-301~1] [impl->feat~C-278~1]
pub fn load(folder: &str) -> Result<Record, Unreadable> {
    let acts = listed(&format!("{folder}{ACTS}"))?;
    let merges = listed(&format!("{folder}{MERGES}"))?;
    let files: Result<Vec<Value>, Unreadable> =
        [KEYRING, ORGANIZATION, RACI, REPOSITORY, ENGINE].iter().map(|name| state(&format!("{folder}{name}"))).collect();
    let files = files?;
    Ok(built(acts, merges, &files))
}

/// A record from its files. The last ones are the accounts, the organization, the letters, the repository and the engine.
// [impl->feat~C-1088~1] [impl->feat~C-301~1] [impl->feat~C-278~1]
fn built(acts: Vec<(String, Value)>, merges: Vec<(String, Value)>, files: &[Value]) -> Record {
    Record {
        acts: acts.into_iter().map(|(identity, content)| Act { identity, content }).collect(),
        removed: Vec::new(),
        altered: Vec::new(),
        engine: files[4]["engine_version"].clone(),
        history: BTreeMap::new(),
        merges: merges.into_iter().map(|(_, merge)| merge).collect(),
        keyring: files[0].clone(),
        organization: files[1].clone(),
        raci: files[2].clone(),
        repository: files[3].clone(),
    }
}

/// The record as it was in one revision, without the commits of its acts.
// [impl->feat~C-354~1]
fn earlier(folder: &str, revision: &str) -> Record {
    let state = [KEYRING, ORGANIZATION, RACI, REPOSITORY, ENGINE].map(|name| format!("{folder}{name}"));
    let within = |path: &str, place: &str| {
        let name = path.strip_prefix(&format!("{folder}{place}/")).and_then(|name| name.strip_suffix(".json"));
        name.filter(|name| !name.contains('/')).map(str::to_owned)
    };
    // The same files that froga reads now. Another one says nothing.
    let known = |path: &str| [state.iter().any(|name| name == path), within(path, ACTS).is_some(), within(path, MERGES).is_some()].contains(&true);
    let all = past(revision, &format!("{folder}{FOLDER}/"), known);
    let inside = |place: &str| all.iter().filter_map(|(path, content)| within(path, place).map(|name| (name, content.clone()))).collect();
    let files = state.each_ref().map(|name| all.get(name).cloned().unwrap_or_default());
    built(inside(ACTS), inside(MERGES), &files)
}

/// The acts about packages that somebody took out of the record, or left without their merge record, when the engine
/// admitted them. To undo an act that the engine did not admit is the way to repair the record.
// [impl->feat~C-354~1]
fn taken(folder: &str, record: &Record) -> Result<Vec<String>, Stop> {
    let shelf = package::load();
    let held: Vec<&str> = approved(record, None).into_iter().map(|act| act.identity.as_str()).collect();
    let mut places: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (revision, path) in [ACTS, MERGES].into_iter().flat_map(|place| rewritten(&format!("{folder}{place}/"))) {
        places.entry(revision).or_default().push(path);
    }
    let mut found = Vec::new();
    for (revision, paths) in places {
        let mut before = earlier(folder, &revision);
        let names: BTreeSet<&str> = paths.iter().filter_map(|path| path.rsplit('/').next()).filter_map(|name| name.strip_suffix(".json")).collect();
        let touched = before.merges.iter().filter(|merge| [&merge["request"], &merge["node_id"]].into_iter().any(|name| names.contains(package::text(name))));
        let acts = touched.map(|merge| package::text(&merge["node_id"]).to_owned());
        // Somebody can take a record out and write it again with another name.
        let lost: Vec<String> = acts.filter(|act| !held.contains(&act.as_str())).filter(|act| decides(&before, &shelf, act)).collect();
        if !lost.is_empty() {
            before.history = history(folder, &before.acts, &before.merges).map_err(unknown)?;
            found.extend(lost.into_iter().filter(|_| refusal(&before, &shelf).is_none()));
        }
    }
    found.sort();
    Ok(found)
}

/// The record with the commits of its acts, to judge who signed each one.
// [impl->feat~C-11~1] [impl->feat~C-619~1] [impl->feat~C-354~1]
pub fn signed(folder: &str) -> Result<Record, Stop> {
    let mut record = load(folder)?;
    record.altered = altered(folder, &record.acts, &record.merges);
    record.removed = taken(folder, &record)?;
    let found = history(folder, &record.acts, &record.merges);
    record.history = found.map_err(unknown)?;
    Ok(record)
}

/// What the base package still asks for before the system can be worked on.
// [impl->feat~C-493~1] [impl->feat~C-1459~1] [impl->feat~C-1275~1]
pub fn missing(configured: bool, assigned: bool) -> Vec<&'static str> {
    let shelf = package::load();
    let lettered = shelf.loaded.iter().filter(|one| is_base(one)).any(|base| package::list(base, "requires").contains(&"raci".into()));
    let present = [(CONFIGURATION, configured), ("initial_raci", assigned)];
    let needed = [(CONFIGURATION, true), ("initial_raci", lettered)];
    let asked = needed.iter().filter(|need| need.1).map(|need| need.0);
    asked.filter(|name| !present.contains(&(*name, true))).collect()
}
