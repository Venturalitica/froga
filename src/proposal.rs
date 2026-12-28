//! One commit, one branch and one pull request. Every change that froga makes enters this way.
use crate::forge::{Forge, need};
use crate::output::{Stop, object};
use crate::record::ACT_BRANCH;
use serde_json::Value;

pub struct Proposal {
    pub title: String,
    pub branch: String,
    pub base: String,
    pub parent: String,
    pub body: String,
    pub files: Vec<(String, String)>,
}

pub struct Opened {
    pub commit: String,
    pub pull: Value,
}

const LONGEST_NAME: usize = 100;

/// An act that an open pull request of this repository proposes.
pub struct Pending {
    pub act: String,
    pub revision: String,
}

// [impl->feat~C-1458~1] [impl->feat~C-1424~1]
pub fn pending(forge: &Forge) -> Result<Vec<Pending>, Stop> {
    let ours = format!("{}:{ACT_BRANCH}", forge.address.owner);
    let pulls = forge.pages("/pulls?state=open&")?;
    let one = |pull: &Value| {
        let label = need(pull, "/head/label").ok()?;
        let act = label.strip_prefix(&ours)?.to_owned();
        Some(need(pull, "/head/sha").map(|revision| Pending { act, revision }))
    };
    pulls.iter().filter_map(one).collect()
}

/// Signs that take no space or turn the text around. With them, two names could look the same.
// [impl->feat~C-191~1] [impl->feat~C-1429~1] [impl->feat~C-1424~1]
pub fn hidden(sign: char) -> bool {
    let signs = [
        '\u{ad}'..='\u{ad}',
        '\u{61c}'..='\u{61c}',
        '\u{115f}'..='\u{1160}',
        '\u{17b4}'..='\u{17b5}',
        '\u{180b}'..='\u{180f}',
        '\u{200b}'..='\u{200f}',
        '\u{202a}'..='\u{202e}',
        '\u{2060}'..='\u{206f}',
        '\u{3164}'..='\u{3164}',
        '\u{fe00}'..='\u{fe0f}',
        '\u{feff}'..='\u{feff}',
        '\u{ffa0}'..='\u{ffa0}',
        '\u{fff9}'..='\u{fffb}',
        '\u{e0000}'..='\u{e0fff}',
    ];
    signs.iter().any(|range| range.contains(&sign))
}

/// Text that the pull request can show as it is, without signs that change what the owner reads.
// [impl->feat~C-191~1] [impl->feat~C-1429~1] [impl->feat~C-1424~1]
pub fn shown(text: &str) -> bool {
    let written = !text.trim().is_empty();
    let short = text.chars().count() <= LONGEST_NAME;
    let unmarked = !text.contains(['`', '|']);
    let printable = !text.contains(char::is_control);
    let visible = !text.contains(hidden);
    if written && short && unmarked && printable && visible { true } else { false }
}

/// JSON on several lines, where a sign that nobody can see is written with its number. It means the same.
// [impl->feat~C-1424~1]
pub fn readable(content: &Value) -> String {
    let shown = |sign: char| {
        let unseen = hidden(sign);
        let control = sign.is_control();
        let line = sign == '\n';
        let printable = if unseen || control { false } else { true };
        if line || printable { sign.to_string() } else { sign.encode_utf16(&mut [0; 2]).iter().map(|unit| format!("\\u{unit:04x}")).collect() }
    };
    format!("{content:#}\n").chars().map(shown).collect()
}

// [impl->feat~C-191~1] [impl->feat~C-1422~1]
fn entry(file: &(String, String)) -> Value {
    object(&[
        ("path", file.0.clone().into()),
        ("mode", "100644".into()),
        ("type", "blob".into()),
        ("content", file.1.clone().into()),
    ])
}

// [impl->feat~C-191~1] [impl->feat~C-277~1] [impl->feat~C-282~1] [impl->feat~C-1422~1]
pub fn open(forge: &Forge, proposal: &Proposal) -> Result<Opened, Stop> {
    let files = proposal.files.iter().map(entry).collect();
    // Git keeps this for ever, so it names no person. The pull request says who proposes.
    let nobody = object(&[("name", "froga".into()), ("email", "noreply@froga.invalid".into())]);
    let from = forge.get(&forge.repository(&format!("/git/commits/{}", proposal.parent)))?;
    let tree = forge.post("/git/trees", &object(&[("base_tree", need(&from, "/tree/sha")?.into()), ("tree", files)]))?;
    let commit = forge.post("/git/commits", &object(&[
        ("message", proposal.title.clone().into()),
        ("tree", need(&tree, "/sha")?.into()),
        ("parents", [proposal.parent.clone()].into_iter().collect()),
        ("author", nobody.clone()),
        ("committer", nobody),
    ]))?;
    let commit = need(&commit, "/sha")?;
    let reference = object(&[("ref", format!("refs/heads/{}", proposal.branch).into()), ("sha", commit.clone().into())]);
    let request = object(&[
        ("title", proposal.title.clone().into()),
        ("head", proposal.branch.clone().into()),
        ("base", proposal.base.clone().into()),
        ("body", proposal.body.clone().into()),
    ]);
    // The branch can be there from here on: say so, because a person has to look and delete it.
    let opened = forge.post("/git/refs", &reference).and_then(|_| forge.post("/pulls", &request));
    let named = opened.and_then(|pull| need(&pull, "/html_url").map(|_| pull));
    named.map(|pull| Opened { commit, pull }).map_err(|stop| stop.on_branch(&proposal.branch))
}
