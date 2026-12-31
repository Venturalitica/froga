//! The commits that brought each act, as git keeps them. A signature is on the bytes of a commit.
use crate::engine::{Act, Step};
use crate::person_key::PERSON_KEY;
use crate::record::ACTS;
use crate::signature::ARMOR;
use ring::digest::{SHA1_FOR_LEGACY_USE_ONLY, SHA256, digest};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

/// A command of git. It does not ask the network, and it shows each object as it was made. The copy can come from somebody
/// that nobody trusts, and its settings can name programs: froga asks only what git answers without one. No command here
/// looks at the files of the folder, because an attribute can put a program between a file and git.
// [impl->feat~C-11~1] [impl->feat~C-619~1]
fn quiet(words: &[&str]) -> Command {
    let mut command = Command::new("git");
    // An older git does not know the second name, and the last one stops it: no way to reach another repository is allowed.
    command.args(["-c", "core.fsmonitor=false", "-c", "core.commitGraph=false"]).args(words);
    command.env("GIT_NO_REPLACE_OBJECTS", "1").env("GIT_NO_LAZY_FETCH", "1").env("GIT_ALLOW_PROTOCOL", "");
    // Git refuses to read a name as it is written if one of these says something else.
    for name in ["GIT_GLOB_PATHSPECS", "GIT_ICASE_PATHSPECS"] {
        command.env_remove(name);
    }
    command
}

// [impl->feat~C-11~1] [impl->feat~C-619~1]
fn git(words: &[&str]) -> Option<Vec<u8>> {
    quiet(words).output().ok().filter(|done| done.status.success()).map(|done| done.stdout)
}

// [impl->feat~C-11~1]
fn lines(words: &[&str]) -> Result<Vec<String>, &'static str> {
    let answer = git(words).ok_or("history_not_read")?;
    Ok(String::from_utf8_lossy(&answer).lines().map(str::to_owned).collect())
}

/// One commit: its files, the commits that it follows, what was signed and the signature.
struct Commit {
    tree: String,
    parents: Vec<String>,
    payload: Vec<u8>,
    signature: String,
}

/// Git signs a commit without its signature, and puts the signature in the header: each line after the first one
/// begins with a space. A commit can have one signature for each kind of name. The one that counts is for the kind of
/// this repository.
// [impl->feat~C-619~1] [impl->feat~C-511~1]
fn parse(raw: &[u8], long: bool) -> Commit {
    let label = if long { "gpgsig-sha256 " } else { "gpgsig " };
    let end = raw.windows(2).position(|pair| pair == b"\n\n").unwrap_or(raw.len());
    let (header, message) = raw.split_at(end);
    let mut commit = Commit { tree: String::new(), parents: Vec::new(), payload: Vec::new(), signature: String::new() };
    let (mut signing, mut ours) = (false, false);
    for line in header.split(|byte| *byte == b'\n') {
        let text = String::from_utf8_lossy(line);
        let more = [signing, text.starts_with(' ')] == [true, true];
        let begins = text.strip_prefix(label);
        ours = [[more, ours] == [true, true], begins.is_some()].contains(&true);
        signing = [more, text.starts_with("gpgsig")].contains(&true);
        if ours {
            commit.signature.push_str(begins.unwrap_or(&text).trim_start());
            commit.signature.push('\n');
        }
        if !signing {
            commit.payload.extend_from_slice(line);
            commit.payload.push(b'\n');
            commit.parents.extend(text.strip_prefix("parent ").map(str::to_owned));
            commit.tree.push_str(text.strip_prefix("tree ").unwrap_or_default());
        }
    }
    commit.payload.extend_from_slice(message.strip_prefix(b"\n").unwrap_or_default());
    commit
}

/// What a commit says to approve the act of this file.
// [impl->feat~C-1462~1] [impl->feat~C-1464~1]
pub fn approval(path: &str) -> String {
    format!("Approve {path}")
}

/// Whether the names of this repository are SHA-256.
// [impl->feat~C-1467~1]
fn long(name: &str) -> bool {
    name.len() == 64
}

/// The name that git gives to an object, made from what the object holds.
// [impl->feat~C-1467~1]
fn named(kind: &str, held: &[u8], long: bool) -> String {
    let whole = [format!("{kind} {}\0", held.len()).as_bytes(), held].concat();
    let algorithm = if long { &SHA256 } else { &SHA1_FOR_LEGACY_USE_ONLY };
    hexadecimal(digest(algorithm, &whole).as_ref())
}

/// The objects that froga has read. Git does not notice that somebody changed what an object holds and left its name,
/// so froga makes each name again, and keeps only the objects that have the right one.
struct Objects(BTreeMap<String, Vec<u8>>);

impl Objects {
    /// Every commit in one step, because a program for each one is slow. This only saves time: what is missing here is
    /// read later, one by one.
    // [impl->feat~C-1467~1] [impl->feat~C-11~1]
    fn ahead() -> Objects {
        let mut all = Objects(BTreeMap::new());
        let listed = quiet(&["rev-list", "HEAD", "--"]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        for mut child in listed.into_iter() {
            for names in child.stdout.take().into_iter() {
                let read = quiet(&["cat-file", "--batch"]).stdin(names).output();
                all.0.extend(read.into_iter().flat_map(|done| held(&done.stdout)));
            }
            child.wait().ok();
        }
        all
    }

    // [impl->feat~C-1467~1] [impl->feat~C-11~1]
    fn read(&mut self, kind: &str, name: &str) -> Result<Vec<u8>, &'static str> {
        let known = self.0.get(name).cloned();
        let held = known.or_else(|| git(&["cat-file", kind, name])).ok_or("history_not_read")?;
        if named(kind, &held, long(name)) == name {
            self.0.insert(name.to_owned(), held.clone());
            Ok(held)
        } else {
            Err("history_altered")
        }
    }
}

/// The objects in an answer of git: a line with the name, the kind and the length, and then what the object holds. The
/// line of an object that git does not have gives no length, and nothing follows.
// [impl->feat~C-1467~1] [impl->feat~C-11~1] [impl->feat~C-354~1]
fn held(answer: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut all = Vec::new();
    let mut rest = answer;
    while !rest.is_empty() {
        let end = rest.iter().position(|byte| *byte == b'\n').unwrap_or_default();
        let label = signs(&rest[..end]);
        let size: Option<usize> = label.rsplit(' ').next().unwrap_or_default().parse().ok();
        let after = &rest[end + 1..];
        let (held, next) = after.split_at(after.len().min(size.unwrap_or_default()));
        all.push((label.split(' ').next().unwrap_or_default().to_owned(), held.to_vec()));
        // One more line ends what an object holds.
        rest = next.get(usize::from(size.is_some())..).unwrap_or_default();
    }
    all
}

/// Every commit that this one follows, and itself. The list of git is not enough: a file of the copy can change it.
// [impl->feat~C-1467~1] [impl->feat~C-11~1]
fn reached(objects: &mut Objects, last: &str) -> Result<BTreeMap<String, Commit>, &'static str> {
    let mut all = BTreeMap::new();
    let mut waiting = Vec::from([last.to_owned()]);
    while !waiting.is_empty() {
        let name = waiting.pop().unwrap_or_default();
        if !all.contains_key(&name) {
            let commit = parse(&objects.read("commit", &name)?, long(&name));
            waiting.extend(commit.parents.iter().cloned());
            all.insert(name, commit);
        }
    }
    Ok(all)
}

// [impl->feat~C-1467~1]
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A name in git is made of bytes. Each one is a character here, so that two names are never the same.
// [impl->feat~C-1464~1]
fn signs(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| char::from(*byte)).collect()
}

/// What a folder holds in one revision: the name of each thing, with its mode and the name of its object. Nothing if
/// the folder is not there.
// [impl->feat~C-1467~1] [impl->feat~C-1464~1]
fn tree(objects: &mut Objects, name: &str) -> Result<BTreeMap<String, (String, String)>, &'static str> {
    let mut entries = BTreeMap::new();
    if name.is_empty() {
        return Ok(entries);
    }
    let held = objects.read("tree", name)?;
    let mut rest = held.as_slice();
    while !rest.is_empty() {
        let end = rest.iter().position(|byte| *byte == 0).ok_or("history_altered")?;
        let (label, after) = (signs(&rest[..end]), &rest[end + 1..]);
        let (mode, file) = label.split_once(' ').ok_or("history_altered")?;
        // The name of the object has as many bytes as the one of the folder.
        let (object, next) = after.split_at_checked(name.len() / 2).ok_or("history_altered")?;
        let twice = entries.insert(file.to_owned(), (mode.trim_start_matches('0').to_owned(), hexadecimal(object))).is_some();
        // Git takes one of the two, and nobody knows which one a person read.
        if twice {
            return Err("history_altered");
        }
        rest = next;
    }
    Ok(entries)
}

const TREE: &str = "40000";

/// The object of a file, if the revision has a file in that place. A folder or a link there is not an act.
// [impl->feat~C-619~1] [impl->feat~C-11~1]
fn file(objects: &mut Objects, root: &str, path: &str) -> Result<Option<String>, &'static str> {
    let mut found = (TREE.to_owned(), root.to_owned());
    for part in signs(path.as_bytes()).split('/') {
        let folder = if found.0 == TREE { found.1.as_str() } else { "" };
        found = tree(objects, folder)?.remove(part).unwrap_or_default();
    }
    let (mode, name) = found;
    Ok(Some(name).filter(|_| mode.starts_with("100")))
}

/// The files that are not the same in two folders.
// [impl->feat~C-1464~1] [impl->feat~C-619~1]
fn changed(objects: &mut Objects, before: &str, after: &str, place: &str) -> Result<Vec<String>, &'static str> {
    if before == after {
        return Ok(Vec::new());
    }
    let (old, new) = (tree(objects, before)?, tree(objects, after)?);
    let names: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    let mut all = Vec::new();
    for name in names.into_iter().filter(|name| old.get(*name) != new.get(*name)) {
        let sides = [old.get(name), new.get(name)].map(|side| side.cloned().unwrap_or_default());
        let folders = sides.each_ref().map(|side| if side.0 == TREE { side.1.as_str() } else { "" });
        let plain = sides.iter().any(|side| ![TREE, ""].contains(&side.0.as_str()));
        if plain {
            all.push(format!("{place}{name}"));
        }
        all.extend(changed(objects, folders[0], folders[1], &format!("{place}{name}/"))?);
    }
    Ok(all)
}

/// Whether a commit changes no file, and whether it is about the act and about nothing else: it only writes the act, or
/// it is empty and its message only approves the act, by its place. A repository can have several systems, and two acts
/// with one name. Whoever signs other work on the same branch says nothing about the act.
// [impl->feat~C-619~1] [impl->feat~C-622~1] [impl->feat~C-621~1] [impl->feat~C-1464~1]
fn about(objects: &mut Objects, all: &BTreeMap<String, Commit>, commit: &Commit, path: &str) -> Result<(bool, bool), &'static str> {
    if commit.parents.len() > 1 {
        return Ok((false, false));
    }
    let before: String = commit.parents.iter().map(|parent| all[parent].tree.as_str()).collect();
    let changed = changed(objects, &before, &commit.tree, "")?;
    let payload = String::from_utf8_lossy(&commit.payload).into_owned();
    let named = payload.split_once("\n\n").is_some_and(|(_, message)| message.trim_end() == approval(path));
    let empty = changed.is_empty();
    Ok((empty, if empty { named } else { changed == [signs(path.as_bytes())] }))
}

/// The commits that brought an act to its branch, from the one that added it to the last one. None if a merge brought
/// it: this is not the branch of the act. The first commit is one of the list, so every commit before it is there too.
// [impl->feat~C-619~1] [impl->feat~C-11~1]
fn steps(objects: &mut Objects, all: &BTreeMap<String, Commit>, head: &str, path: &str) -> Result<Vec<Step>, &'static str> {
    let mut steps = Vec::new();
    let mut revision = head.to_owned();
    let mut here = true;
    while here {
        let commit = &all[&revision];
        let held = file(objects, &commit.tree, path)?;
        here = held.is_some();
        for name in held.iter() {
            let content = serde_json::from_slice(&objects.read("blob", name)?).unwrap_or(Value::Null);
            let (empty, about) = about(objects, all, commit, path)?;
            let signature = Some(commit.signature.clone()).filter(|text| [text.starts_with(ARMOR), about] == [true, true]);
            let merge = commit.parents.len() > 1;
            here = !commit.parents.is_empty();
            let before = commit.parents.first().cloned().unwrap_or_default();
            steps.insert(0, Step { content, payload: commit.payload.clone(), signature, merge, empty, before: before.clone() });
            revision = before;
        }
    }
    let whole = steps.first().is_some_and(|first| !first.merge);
    Ok(if whole { steps } else { Vec::new() })
}

/// The names in an answer of git. A zero separates them, because a name can hold anything.
// [impl->feat~C-354~1]
fn names(answer: Option<Vec<u8>>) -> Vec<String> {
    let answer = answer.unwrap_or_default();
    String::from_utf8_lossy(&answer).split('\0').map(|name| name.trim().to_owned()).filter(|name| !name.is_empty()).collect()
}

/// The files of a folder in one revision. Nothing if git cannot answer.
// [impl->feat~C-354~1]
fn shelved(revision: &str, place: &str) -> Vec<String> {
    names(git(&["--literal-pathspecs", "ls-tree", "-r", "-z", "--name-only", revision, "--", place]))
}

/// Each time that the default branch got, changed or lost a file of a folder, the last one first, with the commit that did
/// it or the one before.
// [impl->feat~C-354~1]
fn changes(which: &str, commit: &str, place: &str) -> Vec<(String, String)> {
    let mut revision = String::new();
    let mut found = Vec::new();
    // Only the lines of this answer that name files have a slash. The others name a commit.
    let words = ["log", "--no-show-signature", "-m", "--first-parent", "--name-only", "-z", "--no-renames", "--relative"];
    // The configuration of each person can change some answers.
    let kept = ["--literal-pathspecs", "-c", "log.showRoot=true", "-c", "log.diffMerges=separate"];
    let words: Vec<&str> = kept.into_iter().chain(words).chain([commit, which, "HEAD", "--", place]).collect();
    for line in names(git(&words)) {
        if line.contains('/') {
            found.push((revision.clone(), line));
        } else {
            revision = line.split(' ').next().unwrap_or_default().to_owned();
        }
    }
    found
}

/// The files of a folder that somebody took out or changed, each one with the revision before that. The ones of the last
/// commit are all there: froga compares them with the files that it reads, and git does not have to look at the folder.
// [impl->feat~C-354~1]
pub fn rewritten(place: &str) -> Vec<(String, String)> {
    let mut found = changes("--diff-filter=DM", "--format=%P", place);
    found.extend(shelved("HEAD", place).into_iter().map(|name| ("HEAD".to_owned(), name)));
    found
}

/// What each file held, in the same order. Each name has its revision first. Nothing for the ones that git does not have,
/// and for the ones that are not JSON.
// [impl->feat~C-354~1]
fn contents(names: &[String]) -> Vec<Option<Value>> {
    let lines: String = names.iter().map(|name| format!("{name}\n")).collect();
    let mut found = Vec::new();
    let asked = quiet(&["cat-file", "--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    for mut child in asked.into_iter() {
        // Git answers while it reads, so one thread writes and the other one reads.
        let input = child.stdin.take();
        let lines = lines.clone();
        let writer = thread::spawn(move || input.into_iter().for_each(|mut input| input.write_all(lines.as_bytes()).unwrap_or_default()));
        let answer = child.wait_with_output().map(|done| done.stdout).unwrap_or_default();
        writer.join().unwrap_or_default();
        found = held(&answer).into_iter().map(|(_, held)| serde_json::from_slice(&held).ok()).collect();
    }
    found.resize(names.len(), None);
    found
}

/// The files of a folder in one revision, among the ones that somebody knows. Nothing if one of them is not JSON.
// [impl->feat~C-354~1]
pub fn past(revision: &str, place: &str, known: impl Fn(&str) -> bool) -> BTreeMap<String, Value> {
    let names: Vec<String> = shelved(revision, place).into_iter().filter(|name| known(name)).collect();
    let held = contents(&names.iter().map(|name| format!("{revision}:./{name}")).collect::<Vec<String>>());
    names.into_iter().zip(held).map(|(name, held)| held.map(|held| (name, held))).collect::<Option<_>>().unwrap_or_default()
}

/// What each act said in one revision, in the same order. Nothing if git does not have it.
// [impl->feat~C-354~1]
fn said(place: &str, acts: &[(&str, String)]) -> Vec<Option<Value>> {
    // The revision comes from the record. A line that breaks would mix the answers.
    let clean = |revision: &str| revision.chars().filter(char::is_ascii_alphanumeric).collect::<String>();
    // Without a name, git gives what the next commit is going to have. No commit is called 0.
    let known = |name: String| if name.is_empty() { "0".to_owned() } else { name };
    contents(&acts.iter().map(|(act, revision)| format!("{}:./{place}{act}.json", known(clean(revision)))).collect::<Vec<String>>())
}

/// The acts that do not say what they said when somebody merged them. If git does not have the branch of an act, because
/// it was merged in another way, what counts is what the default branch got first.
// [impl->feat~C-354~1]
pub fn altered(folder: &str, acts: &[Act], merges: &[Value]) -> Vec<String> {
    let place = format!("{folder}{ACTS}/");
    let whole = lines(&["rev-parse", "--is-shallow-repository"]).unwrap_or_default().concat() == "false";
    let first: BTreeMap<String, String> = changes("--diff-filter=A", "--format=%H", &place).into_iter().map(|(revision, name)| (name, revision)).collect();
    let merged: Vec<(&Act, &Value)> = acts.iter().filter_map(|act| {
        merges.iter().find(|merge| merge["node_id"] == act.identity.as_str()).map(|merge| (act, merge))
    }).collect();
    let heads: Vec<(&str, String)> = merged.iter().map(|(act, merge)| (act.identity.as_str(), merge["merged_head"].as_str().unwrap_or_default().to_owned())).collect();
    let begins: Vec<(&str, String)> = merged.iter().map(|(act, _)| {
        // A copy without its history does not have the commit that came first.
        let begin = first.get(&format!("{place}{}.json", act.identity)).filter(|_| whole).cloned();
        (act.identity.as_str(), begin.unwrap_or_default())
    }).collect();
    let before = said(&place, &heads).into_iter().zip(said(&place, &begins));
    let changed = merged.iter().zip(before).filter(|((act, _), (head, begin))| {
        head.as_ref().or(begin.as_ref()).is_some_and(|said| *said != act.content)
    });
    changed.map(|((act, _), _)| act.identity.clone()).collect()
}

/// The commits of every act, when the record links a key to a person. Before that, no signature says who signed.
// [impl->feat~C-11~1] [impl->feat~C-619~1] [impl->feat~C-56~1]
pub fn history(folder: &str, acts: &[Act], merges: &[Value]) -> Result<BTreeMap<String, Vec<Step>>, &'static str> {
    let mut all = BTreeMap::new();
    if !acts.iter().any(|act| act.content["type"] == PERSON_KEY) {
        return Ok(all);
    }
    let place = lines(&["rev-parse", "--is-shallow-repository", "--show-prefix"])?;
    // A copy without its history cannot say that something is not there.
    if place[0] != "false" {
        return Err("history_incomplete");
    }
    let last = lines(&["rev-parse", "--verify", "HEAD"])?.concat();
    let mut objects = Objects::ahead();
    let reached = reached(&mut objects, &last)?;
    for act in acts {
        let merged = merges.iter().find(|merge| merge["node_id"] == act.identity.as_str());
        let head = merged.map_or(last.as_str(), |merge| merge["merged_head"].as_str().unwrap_or_default());
        let kept = [merged.is_none(), reached.contains_key(head)].contains(&true);
        let path = format!("{}{folder}{ACTS}/{}.json", place[1], act.identity);
        let found = if kept { steps(&mut objects, &reached, head, &path)? } else { Vec::new() };
        all.insert(act.identity.clone(), found);
    }
    Ok(all)
}
