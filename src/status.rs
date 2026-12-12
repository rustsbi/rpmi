//! RPMI 1.0 status codes (the first signed word of an acknowledgement).
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/message-protocol.adoc#possible-error-codes>.

/// Standard RPMI acknowledgement status codes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Status {
    /// The operation completed successfully.
    Success = 0,
    /// The operation failed for an unspecified reason.
    Failed = -1,
    /// The requested operation is not supported.
    NotSupported = -2,
    /// One or more request parameters are invalid.
    InvalidParam = -3,
    /// The operation was denied by the service provider.
    Denied = -4,
    /// The supplied address is invalid.
    InvalidAddr = -5,
    /// The requested state is already in effect.
    Already = -6,
    /// The status code is reserved for extension-specific use.
    Extension = -7,
    /// A hardware fault prevented the operation.
    HwFault = -8,
    /// The service provider is busy.
    Busy = -9,
    /// The operation is invalid in the current state.
    InvalidState = -10,
    /// A requested value is outside the supported range.
    BadRange = -11,
    /// The operation timed out.
    Timeout = -12,
    /// An input/output error occurred.
    Io = -13,
    /// No data is available.
    NoData = -14,
}

/// First status value reserved by RPMI for future standard definitions.
pub const RESERVED_MIN: i32 = -127;
/// Last status value reserved by RPMI for future standard definitions.
pub const RESERVED_MAX: i32 = -15;
/// Status values below this boundary are vendor or implementation specific.
pub const IMPLEMENTATION_SPECIFIC_MAX: i32 = -128;
