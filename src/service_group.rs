//! RPMI service-group identifier ranges, versions, and access levels.
//!
//! Specification: `src/service-groups.adoc`.

/// First standard service-group identifier.
pub const STANDARD_ID_MIN: u16 = 0x0001;
/// Last standard service-group identifier in RPMI 1.0.
pub const STANDARD_ID_MAX: u16 = 0x000d;
/// First identifier reserved for future standard service groups.
pub const RESERVED_ID_MIN: u16 = 0x000e;
/// Last identifier reserved for future standard service groups.
pub const RESERVED_ID_MAX: u16 = 0x7bff;
/// First experimental service-group identifier.
pub const EXPERIMENTAL_ID_MIN: u16 = 0x7c00;
/// Last experimental service-group identifier.
pub const EXPERIMENTAL_ID_MAX: u16 = 0x7fff;
/// First implementation-specific service-group identifier.
pub const IMPLEMENTATION_SPECIFIC_ID_MIN: u16 = 0x8000;
/// Last implementation-specific service-group identifier.
pub const IMPLEMENTATION_SPECIFIC_ID_MAX: u16 = 0xffff;
/// Major version assigned to the standard RPMI 1.0 service groups.
pub const STANDARD_VERSION_MAJOR: u16 = 1;
/// Minor version assigned to the standard RPMI 1.0 service groups.
pub const STANDARD_VERSION_MINOR: u16 = 0;

/// RISC-V privilege level named by the service-group access table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivilegeLevel {
    /// Machine mode.
    Machine,
    /// Supervisor mode.
    Supervisor,
}

/// Access levels for standard service groups limited to M-mode.
pub const M_MODE_ONLY: &[PrivilegeLevel] = &[PrivilegeLevel::Machine];
/// Access levels for standard service groups available in M-mode and S-mode.
pub const M_AND_S_MODES: &[PrivilegeLevel] = &[PrivilegeLevel::Machine, PrivilegeLevel::Supervisor];
