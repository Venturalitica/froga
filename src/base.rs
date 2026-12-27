//! What this executable was built with. The build verifies the signature of each package and adds it below.
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 1;
pub const BASE: &str = "froga/base";

/// Whether a package is the one that is active in every system.
// [impl->feat~C-1275~1]
pub fn is_base(package: &Value) -> bool {
    package["id"] == BASE
}
