//! RPMI 1.0 HSM service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-hart-state-management.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0005;
/// RISC-V privilege levels from which HART_STATE_MANAGEMENT is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_MODE_ONLY;

/// `GET_SUSPEND_INFO.FLAGS` bit indicating that the local timer stops on suspend.
pub const SUSPEND_INFO_LOCAL_TIMER_STOPS: u32 = 1 << 0;
/// Mask of defined `GET_SUSPEND_INFO.FLAGS` bits.
pub const SUSPEND_INFO_FLAGS_DEFINED_MASK: u32 = SUSPEND_INFO_LOCAL_TIMER_STOPS;

/// `HSM_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `HSM_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `HSM_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `HSM_GET_HART_STATUS`.
pub const GET_HART_STATUS: u8 = 0x02;

/// Payload for `HSM_GET_HART_STATUS` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartStatusRequest {
    /// Identifier of the hart.
    pub hart_id: u32,
}

/// Payload for `HSM_GET_HART_STATUS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartStatusResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Current state of the hart.
    pub hart_state: u32,
}

/// `HSM_GET_HART_LIST`.
pub const GET_HART_LIST: u8 = 0x03;

/// Payload for `HSM_GET_HART_LIST` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartListRequest {
    /// Index of the first entry requested.
    pub start_index: u32,
}

/// Payload for `HSM_GET_HART_LIST` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetHartListResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Variable-length list of hart identifiers.
    pub hart_id: [u32; 0],
}

/// `HSM_GET_SUSPEND_TYPES`.
pub const GET_SUSPEND_TYPES: u8 = 0x04;

/// Payload for `HSM_GET_SUSPEND_TYPES` (request).
pub type GetSuspendTypesRequest = GetHartListRequest;

/// Payload for `HSM_GET_SUSPEND_TYPES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSuspendTypesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Variable-length list of supported suspend-type identifiers.
    pub suspend_type: [u32; 0],
}

/// `HSM_GET_SUSPEND_INFO`.
pub const GET_SUSPEND_INFO: u8 = 0x05;

/// Payload for `HSM_GET_SUSPEND_INFO` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSuspendInfoRequest {
    /// Identifier of the suspend type.
    pub suspend_type: u32,
}

/// Payload for `HSM_GET_SUSPEND_INFO` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSuspendInfoResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Worst-case suspend entry latency, in microseconds.
    pub entry_latency: u32,
    /// Worst-case suspend exit latency, in microseconds.
    pub exit_latency: u32,
    /// Worst-case wake-up latency, in microseconds.
    pub wakeup_latency: u32,
    /// Minimum residency time for the suspend state, in microseconds.
    pub min_residency: u32,
}

/// `HSM_HART_START`.
pub const HART_START: u8 = 0x06;

/// Payload for `HSM_HART_START` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct HartStartRequest {
    /// Identifier of the hart.
    pub hart_id: u32,
    /// Low 32 bits of the hart start address.
    pub start_addr_low: u32,
    /// High 32 bits of the hart start address.
    pub start_addr_high: u32,
}

/// Payload for `HSM_HART_START` (response).
pub type HartStartResponse = crate::message::StatusResponse;

/// `HSM_HART_STOP`.
pub const HART_STOP: u8 = 0x07;

/// Payload for `HSM_HART_STOP` (request).
pub type HartStopRequest = GetHartStatusRequest;

/// Payload for `HSM_HART_STOP` (response).
pub type HartStopResponse = crate::message::StatusResponse;

/// `HSM_HART_SUSPEND`.
pub const HART_SUSPEND: u8 = 0x08;

/// Payload for `HSM_HART_SUSPEND` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct HartSuspendRequest {
    /// Identifier of the hart.
    pub hart_id: u32,
    /// Identifier of the suspend type.
    pub suspend_type: u32,
    /// Low 32 bits of the hart resume address.
    pub resume_addr_low: u32,
    /// High 32 bits of the hart resume address.
    pub resume_addr_high: u32,
}

/// Payload for `HSM_HART_SUSPEND` (response).
pub type HartSuspendResponse = crate::message::StatusResponse;
