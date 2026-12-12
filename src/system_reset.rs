//! RPMI 1.0 SYSTEM_RESET service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-system-reset.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0003;
/// RISC-V privilege levels from which SYSTEM_RESET is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_MODE_ONLY;

/// `GET_ATTRIBUTES.FLAGS` bit indicating that the reset type is supported.
pub const ATTRIBUTE_SUPPORTED: u32 = 1 << 0;
/// Mask of defined `GET_ATTRIBUTES.FLAGS` bits.
pub const ATTRIBUTE_FLAGS_DEFINED_MASK: u32 = ATTRIBUTE_SUPPORTED;

/// `SYSRST_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `SYSRST_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `SYSRST_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `SYSRST_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x02;

/// Payload for `SYSRST_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    /// Identifier of the requested reset type.
    pub reset_type: u32,
}

/// Payload for `SYSRST_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
}

/// `SYSRST_RESET` (posted request; no response).
pub const RESET: u8 = 0x03;

/// Payload for `SYSRST_RESET` (request).
pub type ResetRequest = GetAttributesRequest;
