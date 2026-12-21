//! The built-in catalog is independent of the filesystem and of any hosted service.

pub struct Package {
    pub name: &'static str,
    pub version: &'static str,
    pub requirements: [&'static str; 3],
}

pub const PROTOCOL_VERSION: u32 = 0;

// [impl->feat~C-1275~1]
pub fn catalog() -> Package {
    Package {
        name: "froga/base",
        version: "0.1.0-dev",
        requirements: ["acts", "signatures", "raci"],
    }
}

// [impl->feat~C-493~1]
pub fn missing_before_setup() -> [&'static str; 2] {
    ["froga.yaml", "initial_raci"]
}
