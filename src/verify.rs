//! `froga verify`: check in another computer who signed the approval of an act. It needs the copy of the repository and
//! the fingerprint of the key, which has to come from outside that copy.
use crate::catalog::{active, refusal, summary};
use crate::engine::{Record, approvals};
use crate::output::{Stop, object, rejected, report, usage};
use crate::package::{self, Shelf};
use crate::person_key::keys;
use crate::propose::refused;
use crate::record::{folder, signed, supported};
use serde_json::Value;
use std::process::ExitCode;

/// Whoever rewrites a repository rewrites its keys too. Only the fingerprint that comes from outside says that this key
/// is the one of the organization.
// [impl->feat~C-1467~1] [impl->feat~C-1468~1] [impl->feat~C-1469~1] [impl->feat~C-1470~1] [impl->feat~C-1404~1]
fn check(record: &Record, shelf: &Shelf, act: &str, expected: &str) -> Result<Value, Stop> {
    match refusal(record, shelf) {
        None => {}
        Some(reason) => return Err(refused(reason)),
    }
    let stop = |code: &str| rejected(code, Vec::new());
    let held = record.acts.iter().find(|held| held.identity == act).ok_or_else(|| stop("act_not_in_the_record"))?;
    let approval = approvals(record).into_iter().find(|one| one["act"] == act).ok_or_else(|| stop("act_not_approved"))?;
    let signature = &approval["personal_signature"];
    if signature["state"] != "signed" {
        return Err(stop("approval_not_signed"));
    }
    if signature["fingerprint"] != expected {
        return Err(stop("fingerprint_does_not_match"));
    }
    let all = keys(record);
    let key = all.as_array().into_iter().flatten().find(|key| key["fingerprint"] == expected);
    // The signature is in the last commit, which changes nothing. The person read the one before.
    let read = record.history.get(act).and_then(|steps| steps.last()).map(|step| step.before.clone());
    Ok(object(&[
        ("state", "verified".into()),
        ("act", act.into()),
        ("content", held.content.clone()),
        ("signer", key.cloned().into()),
        ("fingerprint", expected.into()),
        ("revision", approval["merged_head"].clone()),
        ("approved_revision", read.into()),
        ("approval", approval),
    ]))
}

// [impl->feat~C-1467~1] [impl->feat~C-1292~1] [impl->feat~C-518~1]
fn prepare(act: &str, expected: &str, folder: &str) -> Result<Value, Stop> {
    supported(folder, false)?;
    let record = signed(folder)?;
    let shelf = package::load();
    let packages = summary(&active(&record, &shelf));
    let mut done = check(&record, &shelf, act, expected);
    let answer = match &mut done {
        Ok(answer) => answer,
        Err(stop) => &mut stop.answer,
    };
    answer["packages"] = packages;
    done
}

/// Whether a word has the form that OpenSSH gives to a fingerprint.
// [impl->feat~C-1469~1]
fn print(word: &str) -> bool {
    let sum = word.strip_prefix("SHA256:").unwrap_or_default();
    let plain = sum.chars().all(|sign| [sign.is_ascii_alphanumeric(), "+/".contains(sign)].contains(&true));
    let long = sum.len() == 43;
    if plain && long { true } else { false }
}

// [impl->feat~C-1467~1] [impl->feat~C-1469~1] [impl->feat~C-1427~1]
pub fn run(words: &[&str]) -> ExitCode {
    let given = [words.get(1) == Some(&"--fingerprint"), words.get(2).is_some_and(|word| print(word))] == [true, true];
    match folder(words.get(3..).unwrap_or_default()).filter(|_| given) {
        None => usage(),
        Some(folder) => match prepare(words[0], words[2], &folder) {
            Ok(answer) => report(answer, 0),
            Err(stop) => report(stop.answer, stop.code),
        },
    }
}
