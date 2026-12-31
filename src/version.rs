//! The version of the engine that a system fixes, and the acts that change it. Nothing is read or written here.
use crate::base::BASE;
use crate::engine::{Act, RACI_ASSIGNMENT, Record, awaiting, merged, people};
use crate::catalog::ACTIVATION;
use crate::output::object;
use crate::package::list;
use crate::pending::DISMISSAL;
use crate::person_key::PERSON_KEY;
use serde_json::Value;

// [impl->feat~C-191~1] [impl->feat~C-518~1]
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const VERSION_CHANGE: &str = "froga/base:version_change";
/// The approvals that a change keeps although their records give no time. froga writes them in the act.
pub const WITHOUT_TIME: &str = "approvals_without_time";

/// The first version that wrote acts. It did not look at who opened a request, and it kept a single set of letters.
const FIRST: &str = "0.5.0-alpha.3";
/// The base package of the first version.
const FIRST_BASE: &str = "0.2.0-dev";

/// The versions whose acts this engine can judge, each one with its own rules.
// [impl->feat~C-678~1]
const JUDGED: [&str; 2] = [FIRST, ENGINE_VERSION];

/// Whether this engine can judge what a version wrote.
// [impl->feat~C-678~1] [impl->feat~C-518~1]
pub fn judged(version: &str) -> bool {
    place(&version.into()).is_some()
}

/// Whether an act is judged with the rules of the first version. An act keeps the rules of the version that wrote it.
// [impl->feat~C-678~1]
pub fn first_rules(act: &Act) -> bool {
    act.content["engine_version"] == FIRST
}

/// Whether an act activates the base package of the first version. That package is active anyway, in its version of now.
// [impl->feat~C-678~1]
pub fn first_base(act: &Act) -> bool {
    let base = act.content["package"] == BASE;
    let version = act.content["version"] == FIRST_BASE;
    [base, version, first_rules(act)] == [true; 3]
}

/// Whether an act changes the letters, the version or the keys, so that the acts after it are judged in another way.
// [impl->feat~C-17~1] [impl->feat~C-665~1]
pub fn changes(act: &Act) -> bool {
    let kind = &act.content["type"];
    [kind == RACI_ASSIGNMENT, kind == VERSION_CHANGE, kind == PERSON_KEY].contains(&true)
}

/// The people with a letter for a type of act. Letters written before a version could change say nothing about that
/// change, so the people who answer for the letters answer for it too. Whoever activates packages also dismisses them.
// [impl->feat~C-1477~1] [impl->feat~C-17~1]
pub fn holders<'a>(raci: &'a Value, kind: &str, letter: &str) -> &'a [Value] {
    let given = people(&raci[kind], letter);
    let other = match kind {
        VERSION_CHANGE => RACI_ASSIGNMENT,
        DISMISSAL => ACTIVATION,
        _ => kind,
    };
    if given.is_empty() { people(&raci[other], letter) } else { given }
}

/// The version that was in force before an act entered the default branch. Without an act, the one of now.
// [impl->feat~C-527~1] [impl->feat~C-665~1]
pub fn in_force<'a>(record: &'a Record, before: Option<&Act>) -> &'a Value {
    let last = merged(record, VERSION_CHANGE, before).pop();
    &last.unwrap_or(&record.acts[0]).content["engine_version"]
}

/// The place of a version among the ones that this engine can judge. A version that it does not know has none.
// [impl->feat~C-678~1]
fn place(version: &Value) -> Option<usize> {
    JUDGED.iter().position(|known| version == known)
}

/// A reason that names the act.
// [impl->feat~C-678~1]
fn named(code: &str, act: &Act) -> Value {
    object(&[("code", code.into()), ("act", act.identity.clone().into())])
}

/// The first act of a version that this engine cannot judge, if there is one. No other rule can be applied before.
// [impl->feat~C-678~1]
pub fn unknown(record: &Record) -> Option<Value> {
    let first = record.acts.iter().find(|act| place(&act.content["engine_version"]).is_none());
    first.map(|act| named("engine_version_not_known", act))
}

/// What is wrong with the version that an act has, if anything is. The first act sets the version. A change only goes
/// forward: an earlier version could ask for less.
// [impl->feat~C-527~1] [impl->feat~C-665~1]
fn wrong(record: &Record, act: &Act) -> Option<&'static str> {
    let version = &act.content["engine_version"];
    if act.identity == record.acts[0].identity {
        return None;
    }
    let before = in_force(record, Some(act));
    if act.content["type"] == VERSION_CHANGE {
        return if place(version) > place(before) { None } else { Some("engine_version_not_later") };
    }
    if version == before { None } else { Some("engine_version_not_in_force") }
}

/// The reason not to admit the versions of a record, if there is one. The version that the system fixes is the one of
/// the last change, also while that change waits for its approval.
// [impl->feat~C-527~1] [impl->feat~C-530~1] [impl->feat~C-665~1]
pub fn refusal(record: &Record) -> Option<Value> {
    let found = record.acts.iter().find_map(|act| wrong(record, act).map(|code| named(code, act)));
    let waiting = awaiting(record);
    let changes = record.acts.iter().filter(|act| act.content["type"] == VERSION_CHANGE);
    let pending: Vec<&Act> = changes.filter(|act| waiting.contains(&act.identity)).collect();
    // A change that names an act before its approval would let that act in later, without a time.
    let approved = |named: &Value| record.acts.iter().filter(|act| !waiting.contains(&act.identity)).any(|act| *named == act.identity);
    let early = pending.iter().find(|act| !list(&act.content, WITHOUT_TIME).iter().all(approved));
    let found = found.or(early.map(|act| named("approval_not_recorded", act)));
    let proposed = pending.last();
    let fixed = record.acts.first().map(|_| proposed.map_or(in_force(record, None), |act| &act.content["engine_version"]));
    let moved = fixed.is_some_and(|fixed| *fixed != record.engine);
    found.or(moved.then(|| object(&[("code", "engine_version_changed_without_an_act".into())])))
}
