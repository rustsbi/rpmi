//! RPMI-defined attributes for channels exposed through SBI MPXY.
//!
//! Specification: `src/rpmi-mpxy.adoc`.

/// SBI MPXY attribute identifying the RPMI service group bound to a channel.
pub const SERVICE_GROUP_ID: u32 = 0x8000_0000;
/// SBI MPXY attribute identifying the RPMI service-group version.
pub const SERVICE_GROUP_VERSION: u32 = 0x8000_0001;
/// SBI MPXY attribute identifying the RPMI implementation.
pub const IMPLEMENTATION_ID: u32 = 0x8000_0002;
/// SBI MPXY attribute identifying the RPMI implementation version.
pub const IMPLEMENTATION_VERSION: u32 = 0x8000_0003;
