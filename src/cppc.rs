//! RPMI 1.0 CPPC service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-cppc.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0006;
/// RISC-V privilege levels from which CPPC is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// CPPC fast-channel layout and attribute definitions.
pub mod fast_channel {
    /// Required alignment of the CPPC fast-channel region base, in bytes.
    pub const REGION_ALIGNMENT: usize = 8;
    /// CPPC fast-channel mode field shift in `GET_FAST_CHANNEL_REGION.FLAGS`.
    pub const FAST_CHANNEL_MODE_SHIFT: u32 = 3;
    /// Mask of the CPPC fast-channel mode field in the flags word.
    pub const FAST_CHANNEL_MODE_MASK: u32 = 0b11 << FAST_CHANNEL_MODE_SHIFT;

    /// Bit indicating that the CPPC performance-request doorbell is supported.
    pub const DOORBELL_SUPPORTED: u32 = 1 << 0;
    /// Bit position of the CPPC doorbell width field.
    pub const DOORBELL_WIDTH_SHIFT: u32 = 1;
    /// Mask of the CPPC doorbell width field.
    pub const DOORBELL_WIDTH_MASK: u32 = 0b11 << DOORBELL_WIDTH_SHIFT;
    /// Encoding for an 8-bit CPPC doorbell register.
    pub const DOORBELL_WIDTH_8: u32 = 0b00 << DOORBELL_WIDTH_SHIFT;
    /// Encoding for a 16-bit CPPC doorbell register.
    pub const DOORBELL_WIDTH_16: u32 = 0b01 << DOORBELL_WIDTH_SHIFT;
    /// Encoding for a 32-bit CPPC doorbell register.
    pub const DOORBELL_WIDTH_32: u32 = 0b10 << DOORBELL_WIDTH_SHIFT;
    /// Mask of all defined CPPC doorbell flags.
    pub const DOORBELL_FLAGS_MASK: u32 = DOORBELL_SUPPORTED | DOORBELL_WIDTH_MASK;

    /// Mask of all defined CPPC fast-channel region flags.
    pub const FAST_CHANNEL_FLAGS_DEFINED_MASK: u32 = FAST_CHANNEL_MODE_MASK | DOORBELL_FLAGS_MASK;

    /// CPPC performance-request fast-channel entry alignment, in bytes.
    pub const FAST_CHANNEL_ENTRY_ALIGNMENT: usize = 8;
    /// Size of a CPPC performance-request fast-channel entry, in bytes.
    pub const PERFORMANCE_REQUEST_SIZE: usize = 8;
    /// Offset of `PerformanceRequest::desired_performance`, in bytes.
    pub const PERFORMANCE_REQUEST_DESIRED_OFFSET: usize = 0;
    /// Offset of `PerformanceRequest::reserved`, in bytes.
    pub const PERFORMANCE_REQUEST_RESERVED_OFFSET: usize = 4;
    /// Offset of `AutonomousPerformanceRequest::minimum_performance`, in bytes.
    pub const AUTONOMOUS_REQUEST_MINIMUM_OFFSET: usize = 0;
    /// Offset of `AutonomousPerformanceRequest::maximum_performance`, in bytes.
    pub const AUTONOMOUS_REQUEST_MAXIMUM_OFFSET: usize = 4;
    /// Offset of `PerformanceFeedback::frequency_low`, in bytes.
    pub const PERFORMANCE_FEEDBACK_FREQUENCY_LOW_OFFSET: usize = 0;
    /// Offset of `PerformanceFeedback::frequency_high`, in bytes.
    pub const PERFORMANCE_FEEDBACK_FREQUENCY_HIGH_OFFSET: usize = 4;

    /// Encodings of the CPPC mode reported for performance-request fast-channels.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    #[repr(u32)]
    pub enum FastChannelMode {
        /// The channel carries a desired performance level.
        Normal = 0b00 << FAST_CHANNEL_MODE_SHIFT,
        /// The channel carries minimum and maximum performance limits.
        Autonomous = 0b01 << FAST_CHANNEL_MODE_SHIFT,
    }
}

/// `CPPC_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `CPPC_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `CPPC_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `CPPC_PROBE_REG`.
pub const PROBE_REG: u8 = 0x02;

/// Payload for `CPPC_PROBE_REG` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct ProbeRegRequest {
    /// CPPC register identifier.
    pub reg_id: u32,
    /// Identifier of the hart.
    pub hart_id: u32,
}

/// Payload for `CPPC_PROBE_REG` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct ProbeRegResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Register width in bits, or zero when the register is unsupported.
    pub reg_length: u32,
}

/// `CPPC_READ_REG`.
pub const READ_REG: u8 = 0x03;

/// Payload for `CPPC_READ_REG` (request).
pub type ReadRegRequest = ProbeRegRequest;

/// Payload for `CPPC_READ_REG` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct ReadRegResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Low 32 bits of the register value.
    pub data_low: u32,
    /// High 32 bits of the register value.
    pub data_high: u32,
}

/// `CPPC_WRITE_REG`.
pub const WRITE_REG: u8 = 0x04;

/// Payload for `CPPC_WRITE_REG` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct WriteRegRequest {
    /// CPPC register identifier.
    pub reg_id: u32,
    /// Identifier of the hart.
    pub hart_id: u32,
    /// Low 32 bits of the register value.
    pub data_low: u32,
    /// High 32 bits of the register value.
    pub data_high: u32,
}

/// Payload for `CPPC_WRITE_REG` (response).
pub type WriteRegResponse = crate::message::StatusResponse;

/// `CPPC_GET_FAST_CHANNEL_REGION`.
pub const GET_FAST_CHANNEL_REGION: u8 = 0x05;

/// Payload for `CPPC_GET_FAST_CHANNEL_REGION` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelRegionResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Low 32 bits of the fast-channel region address.
    pub region_addr_low: u32,
    /// High 32 bits of the fast-channel region address.
    pub region_addr_high: u32,
    /// Low 32 bits of the fast-channel region size.
    pub region_size_low: u32,
    /// High 32 bits of the fast-channel region size.
    pub region_size_high: u32,
    /// Low 32 bits of the doorbell address.
    pub db_addr_low: u32,
    /// High 32 bits of the doorbell address.
    pub db_addr_high: u32,
    /// Value to write to the doorbell register.
    pub db_write_value: u32,
}

/// `CPPC_GET_FAST_CHANNEL_OFFSET`.
pub const GET_FAST_CHANNEL_OFFSET: u8 = 0x06;

/// Payload for `CPPC_GET_FAST_CHANNEL_OFFSET` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelOffsetRequest {
    /// Identifier of the hart.
    pub hart_id: u32,
}

/// Payload for `CPPC_GET_FAST_CHANNEL_OFFSET` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelOffsetResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Low 32 bits of the performance-request offset within the fast-channel region.
    pub perf_request_offset_low: u32,
    /// High 32 bits of the performance-request offset within the fast-channel region.
    pub perf_request_offset_high: u32,
    /// Low 32 bits of the performance-feedback offset within the fast-channel region.
    pub perf_feedback_offset_low: u32,
    /// High 32 bits of the performance-feedback offset within the fast-channel region.
    pub perf_feedback_offset_high: u32,
}

/// `CPPC_GET_HART_LIST`.
pub const GET_HART_LIST: u8 = 0x07;

/// Payload for `CPPC_GET_HART_LIST` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartListRequest {
    /// Index of the first entry requested.
    pub start_index: u32,
}

/// Payload for `CPPC_GET_HART_LIST` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartListResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Identifier of the hart.
    pub hart_id: [u32; 0],
}

/// Normal-mode fast-channel; address must be 8-byte aligned, reserved must be zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct PerformanceRequest {
    /// Requested desired performance level.
    pub desired_performance: u32,
    /// Reserved field. Transmit zero.
    pub reserved: u32,
}

/// Autonomous-mode fast-channel; address must be 8-byte aligned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct AutonomousPerformanceRequest {
    /// Minimum performance level requested by the operating system.
    pub minimum_performance: u32,
    /// Maximum performance level requested by the operating system.
    pub maximum_performance: u32,
}

/// Feedback fast-channel in Hz; address must be 8-byte aligned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct PerformanceFeedback {
    /// Low 32 bits of the performance frequency.
    pub frequency_low: u32,
    /// High 32 bits of the performance frequency.
    pub frequency_high: u32,
}
