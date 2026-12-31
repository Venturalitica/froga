//! Sign a commit with a key of the person, through OpenSSH. froga never reads the private key.
use crate::output::{Stop, object, unavailable};
use crate::signature::{key, signer};
use serde_json::Value;
use std::io::Write;
use std::process::{Child, Command, Output, Stdio};
use std::time::SystemTime;

/// A key in this computer: the file that OpenSSH uses and the public key that goes with it.
pub struct Local {
    file: String,
    pub public: String,
}

/// The public key is next to the private one, in a file that ends with `.pub`.
// [impl->feat~C-2~1] [impl->feat~C-510~1]
pub fn local(file: &str) -> Result<Local, Stop> {
    let text = std::fs::read_to_string(format!("{file}.pub")).map_err(|_| unavailable("key_file_not_read"))?;
    let public = key(&text).map_err(unavailable)?;
    Ok(Local { file: file.to_owned(), public })
}

// [impl->feat~C-619~1]
fn given(mut child: Child, text: &[u8]) -> std::io::Result<Output> {
    // Whoever cannot use the key ends without reading, and the answer says it.
    child.stdin.take().into_iter().for_each(|mut input| input.write_all(text).unwrap_or_default());
    child.wait_with_output()
}

/// The signature of a text. OpenSSH asks the person for the passphrase, or to touch the key, in the terminal.
// [impl->feat~C-619~1]
fn signed(local: &Local, text: &[u8]) -> Result<String, Stop> {
    let mut command = Command::new("ssh-keygen");
    let command = command.args(["-q", "-Y", "sign", "-n", "git", "-f", &local.file]);
    let child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn();
    let done = child.and_then(|child| given(child, text));
    let armored = done.map(|done| String::from_utf8_lossy(&done.stdout).trim().to_owned()).unwrap_or_default();
    if signer(&armored, text) == Ok(local.public.clone()) { Ok(armored) } else { Err(unavailable("key_not_usable")) }
}

/// The day of a number of seconds, as GitHub reads it.
// [impl->feat~C-619~1]
fn date(seconds: u64) -> String {
    // Count from the first of March of the year 0, so that the day that some years add is the last one.
    let day = seconds / 86_400 + 719_468;
    let (era, of_era) = (day / 146_097, day % 146_097);
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let (day, month) = (of_year - (153 * month + 2) / 5 + 1, (month + 2) % 12 + 1);
    let year = era * 400 + year + u64::from(month <= 2);
    let second = seconds % 86_400;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", second / 3_600, second / 60 % 60, second % 60)
}

/// What a commit adds to the one that GitHub would make: its date and its signature, on the exact bytes that git keeps.
// [impl->feat~C-619~1]
pub fn commit(local: &Local, tree: &str, parent: &str, message: &str, person: &Value) -> Result<(Value, String), Stop> {
    let seconds = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs();
    let name = crate::package::text(&person["name"]);
    let email = crate::package::text(&person["email"]);
    let who = format!("{name} <{email}> {seconds} +0000");
    let text = format!("tree {tree}\nparent {parent}\nauthor {who}\ncommitter {who}\n\n{message}");
    let signature = signed(local, text.as_bytes())?;
    Ok((object(&[("date", date(seconds).into()), ("signature", signature.into())]), text))
}
