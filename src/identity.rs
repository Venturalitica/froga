//! The identities that froga gives to people and to acts.
use std::hash::{BuildHasher, Hasher, RandomState};
use std::time::SystemTime;

/// Make identities that sort in the order they are made (UUID version 7, with a counter).
pub struct Mint {
    time: u64,
    made: u16,
}

impl Mint {
    // [impl->feat~C-191~1]
    pub fn new() -> Mint {
        let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
        Mint { time: time.as_millis() as u64, made: 0 }
    }

    /// An identity that sorts after an earlier one, even if this clock is behind the one that made it.
    // [impl->feat~C-1424~1]
    pub fn after(earlier: &str) -> Mint {
        let digits: String = earlier.chars().filter(|sign| *sign != '-').take(12).collect();
        let mut mint = Mint::new();
        mint.time = mint.time.max(u64::from_str_radix(&digits, 16).unwrap_or_default() + 1);
        mint
    }

    // The system seeds each hasher at random. An identity must be unique, not secret.
    // [impl->feat~C-191~1]
    pub fn identity(&mut self) -> String {
        self.made += 1;
        let tail = RandomState::new().build_hasher().finish();
        let (high, low) = (self.time >> 16, self.time % 0x1_0000);
        let (variant, node) = (0x8000 + (tail >> 50), tail % 0x1_0000_0000_0000);
        format!("{high:08x}-{low:04x}-7{:03x}-{variant:04x}-{node:012x}", self.made)
    }
}
