//! Describe a system and the people who answer for it, from its own repository.
mod approve;
mod base;
mod catalog;
mod classification;
mod content;
mod engine;
mod forge;
mod identity;
mod history;
mod init;
mod merge;
mod output;
mod pending;
mod person_key;
mod sign;
mod signature;
mod package;
mod proposal;
mod propose;
mod record;
mod status;
mod verify;
mod version;

use std::process::ExitCode;

// [impl->feat~C-1427~1] [impl->feat~C-1089~1]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.first().copied().unwrap_or_default() {
        "status" => status::run(&words[1..]),
        "init" => init::run(&words[1..]),
        "approve" => approve::run(&words[1..]),
        "propose" => propose::run(&words[1..]),
        "record" => merge::run(&words[1..]),
        "verify" => verify::run(&words[1..]),
        _ => output::usage(),
    }
}
