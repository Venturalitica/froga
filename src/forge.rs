//! The requests froga makes to GitHub, for one repository.
use crate::output::{Stop, object, unavailable};
use serde_json::Value;
use std::time::Duration;
use ureq::http::Request;
use ureq::tls::{Certificate, PemItem, RootCerts, TlsConfig, parse_pem};

/// 64 MiB, because a page of open requests can be long. Anything larger is refused, never cut.
const LONGEST_ANSWER: u64 = 67_108_864;
const PAGE: usize = 100;

pub struct Forge {
    agent: ureq::Agent,
    token: String,
    pub address: Address,
}

/// Escape what does not belong in the path of an address.
// [impl->feat~C-191~1]
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        let plain = byte.is_ascii_alphanumeric();
        let mark = b"/-._~".contains(&byte);
        if plain || mark { out.push(char::from(byte)) } else { out.push_str(&format!("%{byte:02X}")) }
    }
    out
}

pub const PUBLIC_SERVER: &str = "https://github.com";

/// The server that may receive the token.
// [impl->feat~C-191~1]
pub fn server() -> String {
    std::env::var("GITHUB_SERVER_URL").unwrap_or(PUBLIC_SERVER.to_owned())
}

// [impl->feat~C-191~1]
pub fn token() -> String {
    std::env::var("GITHUB_TOKEN").unwrap_or_default().trim().to_owned()
}

/// Where a repository is, and where its forge answers.
pub struct Address {
    api: String,
    pub instance: String,
    pub owner: String,
    pub name: String,
}

/// Read `https://HOST/OWNER/NAME`. Only the encrypted address of `server` may receive the token.
// [impl->feat~C-191~1] [impl->feat~C-1429~1]
pub fn address(url: &str, server: &str) -> Option<Address> {
    let rest = url.strip_prefix("https://").unwrap_or_default();
    let parts: Vec<&str> = rest.trim_end_matches('/').trim_end_matches(".git").split('/').collect();
    let three = parts.len() == 3;
    let full = !parts.contains(&"");
    let safe = !rest.contains(['?', '#', '@', ' ', '\\']);
    let instance = format!("https://{}", parts[0].to_lowercase());
    let known = instance == server.trim_end_matches('/').to_lowercase();
    if three && full && safe && known {
        let public = instance == PUBLIC_SERVER;
        let api = if public { "https://api.github.com".to_owned() } else { format!("{instance}/api/v3") };
        return Some(Address { api, instance, owner: parts[1].to_owned(), name: parts[2].to_owned() });
    }
    None
}

// [impl->feat~C-191~1]
fn certificate(item: PemItem<'static>) -> Option<Certificate<'static>> {
    match item {
        PemItem::Certificate(found) => Some(found),
        _ => None,
    }
}

// [impl->feat~C-191~1]
fn trust() -> Result<RootCerts, Stop> {
    match std::env::var("SSL_CERT_FILE") {
        Err(_) => Ok(RootCerts::WebPki),
        Ok(path) => {
            let pem = std::fs::read(path).unwrap_or_default();
            let roots: Vec<Certificate<'static>> = parse_pem(&pem).flatten().filter_map(certificate).collect();
            if roots.is_empty() { Err(unavailable("certificates_not_read")) } else { Ok(RootCerts::new_with_certs(&roots)) }
        }
    }
}

/// A text that the answer must carry. Without it, froga would write from data it does not have.
// [impl->feat~C-191~1]
pub fn need(value: &Value, place: &str) -> Result<String, Stop> {
    let found = value.pointer(place).and_then(Value::as_str).unwrap_or_default();
    if found.is_empty() { Err(unavailable("forge_answer_not_valid")) } else { Ok(found.to_owned()) }
}

impl Forge {
    // [impl->feat~C-191~1]
    pub fn new(address: Address, token: String) -> Result<Forge, Stop> {
        let tls = TlsConfig::builder().root_certs(trust()?).build();
        let config = ureq::Agent::config_builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(0)
            // A kept connection can close just before the next request, and a write is never repeated.
            .max_idle_connections(0)
            .timeout_global(Some(Duration::from_secs(30)));
        Ok(Forge { agent: config.build().new_agent(), token, address })
    }

    // [impl->feat~C-191~1]
    fn ask(&self, method: &str, path: &str, body: String) -> Result<(u16, String), Stop> {
        self.request(method, path, body, "application/vnd.github+json")
    }

    // [impl->feat~C-191~1] [impl->feat~C-1424~1]
    fn request(&self, method: &str, path: &str, body: String, accept: &str) -> Result<(u16, String), Stop> {
        let request = Request::builder()
            .method(method)
            .uri(format!("{}{path}", self.address.api))
            .header("Accept", accept)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "froga")
            .header("X-GitHub-Api-Version", "2022-11-28");
        let answer = request.body(body).map_err(ureq::Error::from).and_then(|request| self.agent.run(request));
        let whole = answer.and_then(|mut answer| {
            let text = answer.body_mut().with_config().limit(LONGEST_ANSWER).read_to_string();
            text.map(|text| (answer.status().as_u16(), text))
        });
        whole.map_err(|_| unavailable("forge_unreachable"))
    }

    // [impl->feat~C-191~1]
    fn settle((status, text): (u16, String)) -> Result<Value, Stop> {
        if (200..300).contains(&status) {
            return serde_json::from_str(&text).map_err(|_| unavailable("forge_answer_not_valid"));
        }
        let mut stop = unavailable("forge_refused");
        stop.answer["http_status"] = status.into();
        Err(stop)
    }

    // [impl->feat~C-191~1]
    pub fn repository(&self, path: &str) -> String {
        format!("/repos/{}/{}{path}", escape(&self.address.owner), escape(&self.address.name))
    }

    // [impl->feat~C-191~1]
    pub fn get(&self, path: &str) -> Result<Value, Stop> {
        self.ask("GET", path, String::new()).and_then(Forge::settle)
    }

    /// Nothing there is an answer too. GitHub says 409 for a repository without commits.
    // [impl->feat~C-191~1] [impl->feat~C-1458~1]
    pub fn find(&self, path: &str) -> Result<Option<Value>, Stop> {
        self.ask("GET", path, String::new()).and_then(|(status, text)| {
            if [404, 409].contains(&status) { Ok(None) } else { Forge::settle((status, text)).map(Some) }
        })
    }

    /// An answer that this token may not be allowed to see. Nothing says whether it is hidden or absent.
    // [impl->feat~C-1433~1]
    pub fn seen(&self, path: &str) -> Result<Value, Stop> {
        let answer = self.ask("GET", path, String::new())?;
        if [401, 403, 404].contains(&answer.0) { Ok(Value::Null) } else { Forge::settle(answer) }
    }

    /// The account of a person, as the record links it. An organization has an account too, but it cannot approve.
    // [impl->feat~C-72~1]
    pub fn account(&self, login: &str) -> Result<Option<Value>, Stop> {
        // GitHub allows these signs only. Any other would ask for a different address.
        let allowed = login.chars().all(|sign| [sign.is_ascii_alphanumeric(), "-_".contains(sign)].contains(&true));
        let given = !login.is_empty();
        let found = if allowed && given { self.find(&format!("/users/{login}"))? } else { None };
        found.filter(|account| account["type"] == "User").map(|account| {
            let number = account["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
            Ok(object(&[
                ("forge", "github".into()),
                ("instance", self.address.instance.clone().into()),
                ("id", number.into()),
                ("login", need(&account, "/login")?.into()),
            ]))
        }).transpose()
    }

    /// The account of this token. The one of a program has no number here, so it is of nobody: a program cannot answer for an act.
    // [impl->feat~C-1425~1] [impl->feat~C-1462~1]
    pub fn user(&self) -> Result<Value, Stop> {
        let user = self.get("/user")?;
        let number = user["id"].as_u64().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
        let own = Some(number).filter(|_| user["type"] != "Bot");
        Ok(object(&[("forge", "github".into()), ("instance", self.address.instance.clone().into()), ("id", own.into()), ("login", user["login"].clone())]))
    }

    /// The repository itself.
    // GitHub accepts any case in an address. Its own spelling is the one that its other answers use.
    // [impl->feat~C-191~1]
    pub fn open(&mut self) -> Result<Value, Stop> {
        let repository = self.get(&self.repository(""))?;
        self.address.owner = need(&repository, "/owner/login")?;
        self.address.name = need(&repository, "/name")?;
        Ok(repository)
    }

    // [impl->feat~C-1458~1]
    pub fn at(&self, place: &str, revision: &str) -> Result<Option<Value>, Stop> {
        self.find(&self.repository(&format!("/contents/{}?ref={}", escape(place), escape(revision))))
    }

    /// The content of a JSON file in a revision, or null if it is not there.
    // [impl->feat~C-1424~1]
    pub fn read(&self, place: &str, revision: &str) -> Result<Value, Stop> {
        let path = self.repository(&format!("/contents/{}?ref={}", escape(place), escape(revision)));
        let answer = self.request("GET", &path, String::new(), "application/vnd.github.raw+json");
        answer.and_then(|answer| if answer.0 == 404 { Ok(Value::Null) } else { Forge::settle(answer) })
    }

    /// Whether something is at a place in a revision.
    // [impl->feat~C-1458~1]
    pub fn has(&self, place: &str, revision: &str) -> Result<bool, Stop> {
        self.at(place, revision).map(|found| found.is_some())
    }

    /// Every item of a list that GitHub gives in pages. `path` ends where the page goes.
    // [impl->feat~C-1458~1] [impl->feat~C-1422~1]
    pub fn pages(&self, path: &str) -> Result<Vec<Value>, Stop> {
        let mut all = Vec::new();
        let mut page = 1;
        let mut more = true;
        while more {
            let found = self.get(&self.repository(&format!("{path}per_page={PAGE}&page={page}")))?;
            let items = found.as_array().cloned().ok_or_else(|| unavailable("forge_answer_not_valid"))?;
            more = items.len() == PAGE;
            page += 1;
            all.extend(items);
        }
        Ok(all)
    }

    /// Merge a pull request if its head is still this commit. False when the rules of the repository do not allow it (405).
    // [impl->feat~C-1422~1]
    pub fn merge(&self, number: &Value, commit: &str, method: &str) -> Result<bool, Stop> {
        let body = object(&[("sha", commit.into()), ("merge_method", method.into())]);
        let path = self.repository(&format!("/pulls/{number}/merge"));
        let answer = self.ask("PUT", &path, body.to_string())?;
        if answer.0 == 405 { Ok(false) } else { Forge::settle(answer).map(|_| true) }
    }

    // [impl->feat~C-1462~1]
    pub fn patch(&self, path: &str, body: &Value) -> Result<Value, Stop> {
        self.ask("PATCH", &self.repository(path), body.to_string()).and_then(Forge::settle)
    }

    // [impl->feat~C-191~1]
    pub fn post(&self, path: &str, body: &Value) -> Result<Value, Stop> {
        self.ask("POST", &self.repository(path), body.to_string()).and_then(Forge::settle)
    }
}
