//! Read-only preview for an unconfigured directory.
pub mod base;

use std::io::{ErrorKind, Write};
use std::process::ExitCode;

const FORMAT_VERSION: &str = "1.0";

// [impl->feat~C-540~1] [impl->feat~C-1292~1] [impl->feat~C-1427~1]
fn report(result: &str, code: ExitCode) -> ExitCode {
    let protocol = base::PROTOCOL_VERSION;
    let line = format!(
        "{{\"format_version\":\"{FORMAT_VERSION}\",\"protocol_version\":{protocol},{result}}}\n"
    );
    if std::io::stdout().lock().write_all(line.as_bytes()).is_err() {
        return ExitCode::from(2);
    }
    code
}

// [impl->feat~C-493~1] [impl->feat~C-1275~1] [impl->feat~C-1292~1]
fn empty_status() -> ExitCode {
    let package = base::catalog();
    let requirements = package.requirements.join("\",\"");
    let missing = base::missing_before_setup(&package).join("\",\"");
    report(
        &format!(
            "\"state\":\"unconfigured\",\"packages\":[{{\"id\":\"{}\",\"version\":\"{}\",\"requires\":[\"{requirements}\"]}}],\"missing\":[\"{missing}\"]",
            package.name, package.version
        ),
        ExitCode::SUCCESS,
    )
}

// [impl->feat~C-1427~1] [impl->feat~C-779~1] [impl->feat~C-541~1]
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let status = args.next().as_deref() == Some(std::ffi::OsStr::new("status"));
    let exact = args.next().is_none();
    if status && exact {
        // Do not follow symlinks or mistake a read failure for an absent file.
        let error = std::fs::symlink_metadata("froga.yaml").err();
        if error.as_ref().map(std::io::Error::kind) == Some(ErrorKind::NotFound) {
            return empty_status();
        }
        report(
            "\"state\":\"unavailable\",\"packages\":[],\"reason\":\"configuration_not_read\"",
            ExitCode::from(2),
        )
    } else {
        report(
            "\"state\":\"error\",\"packages\":[],\"reason\":\"usage\",\"usage\":\"froga status\"",
            ExitCode::from(2),
        )
    }
}
