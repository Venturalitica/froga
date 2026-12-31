//! The signatures that OpenSSH makes and the keys that check them. Nothing is read or written here.
use crate::output::object;
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use ring::digest::{SHA256, SHA512, digest};
use ring::signature::{ECDSA_P256_SHA256_FIXED, ECDSA_P384_SHA384_FIXED, ED25519, UnparsedPublicKey};
use serde_json::Value;

/// Every algorithm that a version of this engine has admitted, and what it is for. An entry never leaves this list: it
/// can only stop being good for new signatures.
const PROFILE: [(&str, &str); 5] = [
    ("ssh-ed25519", "sign"),
    ("ecdsa-sha2-nistp256", "sign"),
    ("ecdsa-sha2-nistp384", "sign"),
    ("sk-ssh-ed25519@openssh.com", "sign"),
    ("sk-ecdsa-sha2-nistp256@openssh.com", "sign"),
];

/// The keys that never leave a security key begin like this.
const DEVICE: &str = "sk-";
/// What a security key adds to a signature: one byte that says what it asked of the person, and a counter.
const ADDED: usize = 5;

pub const ARMOR: &str = "-----BEGIN SSH SIGNATURE-----";
const END: &str = "-----END SSH SIGNATURE-----";
const MAGIC: &[u8] = b"SSHSIG";
const FORMAT: &[u8] = &[0, 0, 0, 1];
/// Git signs a commit for this use. A signature made for another one does not count here.
const NAMESPACE: &[u8] = b"git";

/// The points of Ed25519 that belong to nobody: with one of them as a key, a signature can fit any text.
const NOBODY: [&str; 5] = [
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0100000000000000000000000000000000000000000000000000000000000000",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
];

/// What the engine says in its catalogue about each algorithm.
// [impl->feat~C-510~1]
pub fn profile() -> Value {
    PROFILE.iter().map(|(name, usage)| object(&[("algorithm", (*name).into()), ("use", (*usage).into())])).collect()
}

// [impl->feat~C-511~1] [impl->feat~C-510~1]
fn known(algorithm: &str) -> bool {
    PROFILE.iter().any(|(name, _)| *name == algorithm)
}

/// The fields of a text in the format of OpenSSH: the length of each one in four bytes, and then the field. Nothing if
/// the text does not end with its last field.
// [impl->feat~C-619~1]
fn fields(mut rest: &[u8]) -> Option<Vec<&[u8]>> {
    let mut all = Vec::new();
    while !rest.is_empty() {
        let (size, after) = rest.split_first_chunk::<4>()?;
        let (field, after) = after.split_at_checked(u32::from_be_bytes(*size) as usize)?;
        all.push(field);
        rest = after;
    }
    Some(all)
}

// [impl->feat~C-619~1]
fn packed(fields: &[&[u8]]) -> Vec<u8> {
    fields.iter().flat_map(|field| [&(field.len() as u32).to_be_bytes(), *field].concat()).collect()
}

/// Whether a point of Ed25519 is of somebody and written in the only way that it has.
// [impl->feat~C-619~1]
fn owned(point: &[u8]) -> bool {
    // The last bit is the sign, and it does not change whose the point is.
    let last = point.last().map(|byte| format!("{:02x}", byte % 128)).unwrap_or_default();
    let place = point[..point.len() - 1].iter().map(|byte| format!("{byte:02x}")).collect::<String>() + &last;
    // From this number on, the first points come again.
    let full = place.ends_with(&format!("{}7f", "f".repeat(60)));
    let again = [full, place.as_str() >= "ed"] == [true, true];
    [again, NOBODY.contains(&place.as_str())] == [false, false]
}

/// Whether a key of this algorithm is in a device that asks the person to touch it.
// [impl->feat~C-519~1] [impl->feat~C-563~1]
fn in_device(algorithm: &str) -> bool {
    algorithm.starts_with(DEVICE)
}

/// What a signature of this key proves: that the person was there, or only that somebody could use the key.
// [impl->feat~C-563~1]
pub fn proves(key: &str) -> &'static str {
    if in_device(key) { "presence" } else { "possession" }
}

/// The point that checks a signature, if the key is well written and of one of the algorithms.
// [impl->feat~C-619~1] [impl->feat~C-511~1]
fn point(blob: &[u8]) -> Option<&[u8]> {
    // Its algorithm is known before this, so the key has at least that field.
    let all = fields(blob).unwrap_or_default();
    // The last field of a key in a device says what the key is for. Its signature covers it.
    let own = &all[..all.len() - usize::from(in_device(&algorithm(blob)))];
    let point = own.last().copied().unwrap_or_default();
    let (curve, size): (&[&[u8]], usize) = match all[0] {
        b"ssh-ed25519" => (&[], 32),
        b"sk-ssh-ed25519@openssh.com" => (&[], 32),
        b"ecdsa-sha2-nistp256" => (&[b"nistp256"], 65),
        b"sk-ecdsa-sha2-nistp256@openssh.com" => (&[b"nistp256"], 65),
        _ => (&[b"nistp384"], 97),
    };
    let named = *own == [&all[..1], curve, &[point]].concat();
    let formed = [named, point.len() == size] == [true, true];
    // Only an algorithm with short keys has points that belong to nobody.
    let own = if [formed, size == 32] == [true, true] { owned(point) } else { true };
    if formed && own { Some(point) } else { None }
}

/// The algorithm of a key, as the key says it.
// [impl->feat~C-511~1]
fn algorithm(blob: &[u8]) -> String {
    let all = fields(blob).unwrap_or_default();
    String::from_utf8_lossy(all.first().copied().unwrap_or_default()).into_owned()
}

/// A key as one line, without a comment. Each key has only one.
// [impl->feat~C-619~1] [impl->feat~C-2~1]
fn line(blob: &[u8]) -> String {
    format!("{} {}", algorithm(blob), STANDARD.encode(blob))
}

/// A public key as OpenSSH writes it in a file, or the reason not to take it.
// [impl->feat~C-619~1] [impl->feat~C-510~1] [impl->feat~C-2~1]
pub fn key(text: &str) -> Result<String, &'static str> {
    let blob = STANDARD.decode(text.split_whitespace().nth(1).unwrap_or_default()).unwrap_or_default();
    let name = algorithm(&blob);
    if !text.starts_with(&line(&blob)) {
        return Err("key_not_valid");
    }
    if !PROFILE.contains(&(name.as_str(), "sign")) {
        return Err("key_algorithm_not_admitted");
    }
    point(&blob).map(|_| line(&blob)).ok_or("key_not_valid")
}

/// The short name by which a person can compare a key, as OpenSSH gives it.
// [impl->feat~C-2~1]
pub fn fingerprint(key: &str) -> String {
    let blob = STANDARD.decode(key.split_whitespace().nth(1).unwrap_or_default()).unwrap_or_default();
    format!("SHA256:{}", STANDARD_NO_PAD.encode(digest(&SHA256, &blob)))
}

/// A number as OpenSSH writes it, with the size that the check needs. Each number has one way to be written.
// [impl->feat~C-619~1]
fn sized(number: &[u8], size: usize) -> Option<Vec<u8>> {
    let short = number.strip_prefix(&[0]).unwrap_or(number);
    let first = short.first().copied()?;
    let shortened = short.len() < number.len();
    let formed = shortened == (first >= 128);
    let missing = size.checked_sub(short.len()).filter(|_| formed)?;
    Some([[0].repeat(missing), short.to_vec()].concat())
}

/// Whether the key made this signature of the text.
// [impl->feat~C-619~1] [impl->feat~C-511~1] [impl->feat~C-519~1]
fn fits(blob: &[u8], text: &[u8], signature: &[u8]) -> Option<bool> {
    let point = point(blob)?;
    let device = in_device(&algorithm(blob));
    let size = signature.len().checked_sub(if device { ADDED } else { 0 })?;
    let (signature, added) = signature.split_at(size);
    // A security key signs the summary of the text, between what the key is for and what it asked of the person.
    let purpose = fields(blob).unwrap_or_default().pop().unwrap_or_default();
    let whole = [digest(&SHA256, purpose).as_ref(), added, digest(&SHA256, text).as_ref()].concat();
    let text = if device { &whole } else { text };
    let given = fields(signature)?;
    let value = given.last().copied()?;
    let same = [given.len() == 2, given[0] == algorithm(blob).as_bytes()] == [true, true];
    let size = point.len() / 2;
    let done = match size {
        16 => UnparsedPublicKey::new(&ED25519, point).verify(text, value),
        _ => {
            let numbers: Option<Vec<Vec<u8>>> = fields(value)?.iter().map(|number| sized(number, size)).collect();
            let value = numbers?.concat();
            let check: &'static dyn ring::signature::VerificationAlgorithm = if size == 32 { &ECDSA_P256_SHA256_FIXED } else { &ECDSA_P384_SHA384_FIXED };
            UnparsedPublicKey::new(check, point).verify(text, &value)
        }
    };
    Some([same, done.is_ok()] == [true, true])
}

/// The key that made a signature, or the reason not to admit it.
// [impl->feat~C-619~1] [impl->feat~C-511~1] [impl->feat~C-56~1] [impl->feat~C-519~1]
pub fn signer(armored: &str, message: &[u8]) -> Result<String, &'static str> {
    let inside = armored.trim().strip_prefix(ARMOR).and_then(|text| text.strip_suffix(END)).unwrap_or_default();
    let raw = STANDARD.decode(inside.replace(char::is_whitespace, "")).unwrap_or_default();
    let body = raw.strip_prefix(&[MAGIC, FORMAT].concat()[..]).unwrap_or_default();
    let all = fields(body).filter(|all| all.len() == 5).ok_or("signature_not_valid")?;
    if !known(&algorithm(all[0])) {
        return Err("signature_algorithm_not_admitted");
    }
    let summary = match all[3] {
        b"sha256" => digest(&SHA256, message),
        b"sha512" => digest(&SHA512, message),
        _ => return Err("signature_algorithm_not_admitted"),
    };
    let text = [MAGIC, &packed(&[NAMESPACE, b"", all[3], summary.as_ref()])].concat();
    let meant = [all[1] == NAMESPACE, all[2].is_empty()] == [true, true];
    let good = fits(all[0], &text, all[4]).filter(|_| meant).unwrap_or_default();
    if !good {
        return Err("signature_not_valid");
    }
    // The first bit of that byte says that the person touched the key.
    let touched = all[4][all[4].len() - ADDED] % 2 == 1;
    let device = in_device(&algorithm(all[0]));
    if [device, touched] == [true, false] { Err("presence_not_proven") } else { Ok(line(all[0])) }
}
