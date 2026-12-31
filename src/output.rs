//! One JSON answer per command, and the exit code that goes with it.
use crate::base::{PROTOCOL_VERSION, is_base};
use crate::catalog::summary;
use crate::package::load;
use serde_json::Value;
use std::io::Write;
use std::process::ExitCode;

const FORMAT_VERSION: &str = "1.2";
const USAGE: &str = "froga status [--catalog] [--system FOLDER] | froga init FILE [--system FOLDER] | froga propose FILE [--key KEY] [--system FOLDER] | froga approve REVISION --key KEY [--system FOLDER] | froga record NUMBER [--system FOLDER] | froga verify ACT --fingerprint FINGERPRINT [--system FOLDER]";

/// Why a command ends without doing what it was asked.
pub struct Stop {
    pub code: u8,
    pub answer: Value,
}

impl Stop {
    // [impl->feat~C-1427~1]
    pub fn on_branch(mut self, branch: &str) -> Stop {
        self.answer["branch"] = branch.into();
        self
    }
}

// [impl->feat~C-1427~1]
pub fn object(fields: &[(&str, Value)]) -> Value {
    Value::Object(
        fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
    )
}

/// The package that is active in every system.
// [impl->feat~C-493~1] [impl->feat~C-1275~1] [impl->feat~C-1292~1]
fn packages() -> Value {
    let shelf = load();
    let base: Vec<&Value> = shelf.loaded.iter().filter(|package| is_base(package)).collect();
    summary(&base)
}

// [impl->feat~C-540~1] [impl->feat~C-541~1] [impl->feat~C-1292~1] [impl->feat~C-1427~1]
pub fn report(mut answer: Value, code: u8) -> ExitCode {
    if answer["packages"].is_null() {
        answer["packages"] = packages();
    }
    answer["format_version"] = FORMAT_VERSION.into();
    answer["protocol_version"] = PROTOCOL_VERSION.into();
    let line = format!("{answer}\n");
    if std::io::stdout().lock().write_all(line.as_bytes()).is_err() {
        return ExitCode::from(2);
    }
    ExitCode::from(code)
}

// [impl->feat~C-1427~1]
pub fn usage() -> ExitCode {
    let answer = [
        ("state", "error".into()),
        ("packages", Value::Array(Vec::new())),
        ("reason", "usage".into()),
        ("usage", USAGE.into()),
    ];
    report(object(&answer), 2)
}

// [impl->feat~C-1427~1]
pub fn unavailable(reason: &str) -> Stop {
    let answer = [("state", "unavailable".into()), ("reason", reason.into())];
    Stop { code: 2, answer: object(&answer) }
}

// [impl->feat~C-1429~1]
pub fn requires_person(missing: Vec<String>) -> Stop {
    let answer = [("state", "requires_person".into()), ("missing", missing.into())];
    Stop { code: 4, answer: object(&answer) }
}

// [impl->feat~C-779~1] [impl->feat~C-1459~1] [impl->feat~C-517~1]
pub fn rejected(code: &str, missing: Vec<&str>) -> Stop {
    let rejection = object(&[("code", code.into()), ("missing", missing.into())]);
    let answer = [("state", "rejected".into()), ("rejection", rejection)];
    Stop { code: 1, answer: object(&answer) }
}
