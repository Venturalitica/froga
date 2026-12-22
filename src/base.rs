//! The package definition is verified and embedded at build time.

pub struct Package {
    pub name: &'static str,
    pub version: &'static str,
    pub requirements: &'static [&'static str],
    pub missing: &'static [&'static str],
    pub license: &'static str,
    pub requires_usage_license: bool,
    pub requires_attested_approval: bool,
}

pub const PROTOCOL_VERSION: u32 = 0;

// [impl->feat~C-1275~1]
pub fn catalog() -> Package {
    BASE
}

// [impl->feat~C-493~1]
pub fn missing_before_setup(package: &Package) -> &'static [&'static str] {
    package.missing
}
