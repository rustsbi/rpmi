//! RPMI 1.0 REQUEST_FORWARD service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-request-forward.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x000d;
/// RISC-V privilege levels from which REQUEST_FORWARD is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// `REQFWD_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `REQFWD_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `REQFWD_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `REQFWD_RETRIEVE_CURRENT_MESSAGE`.
pub const RETRIEVE_CURRENT_MESSAGE: u8 = 0x02;

/// Payload for `REQFWD_RETRIEVE_CURRENT_MESSAGE` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct RetrieveCurrentMessageRequest {
    /// Index of the first entry requested.
    pub start_index: u32,
}

/// Payload for `REQFWD_RETRIEVE_CURRENT_MESSAGE` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct RetrieveCurrentMessageResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Variable-length RPMI request message.
    pub request_message: [u8; 0],
}

/// `REQFWD_COMPLETE_CURRENT_MESSAGE`.
pub const COMPLETE_CURRENT_MESSAGE: u8 = 0x03;

/// Payload for `REQFWD_COMPLETE_CURRENT_MESSAGE` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct CompleteCurrentMessageRequest {
    /// Variable-length response payload for the current request.
    pub response_data: [u8; 0],
}

/// Payload for `REQFWD_COMPLETE_CURRENT_MESSAGE` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct CompleteCurrentMessageResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of messages currently available.
    pub num_messages: u32,
}

/// REQUEST_FORWARD notification event IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum EventId {
    /// A new forwarded request message is available.
    NewMessage = 1,
}
