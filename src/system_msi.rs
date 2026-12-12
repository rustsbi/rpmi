//! RPMI 1.0 SYSTEM_MSI service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-system-msi.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0002;
/// RISC-V privilege levels from which SYSTEM_MSI is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// Required alignment of a system-MSI target address, in bytes.
pub const TARGET_ADDRESS_ALIGNMENT: usize = 4;

/// `SYS_MSI_STATE` bit indicating that the MSI is enabled.
pub const STATE_ENABLED: u32 = 1 << 0;
/// `SYS_MSI_STATE` bit indicating that the MSI is pending.
pub const STATE_PENDING: u32 = 1 << 1;
/// Mask of defined `SYS_MSI_STATE` bits.
pub const STATE_DEFINED_MASK: u32 = STATE_ENABLED | STATE_PENDING;
/// Mask of reserved bits in `SYS_MSI_STATE`.
pub const STATE_RESERVED_MASK: u32 = !STATE_DEFINED_MASK;
/// `GET_MSI_ATTRIBUTES.FLAGS0` bit preferring M-mode MSI handling.
pub const MSI_ATTRIBUTE_PREFER_M_MODE: u32 = 1 << 0;

/// `SYSMSI_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `SYSMSI_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `SYSMSI_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `SYSMSI_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x02;

/// Payload for `SYSMSI_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of system MSI vectors provided by the platform.
    pub sys_num_msi: u32,
    /// Flags word 0 returned by the operation.
    pub flags0: u32,
    /// Flags word 1 returned by the operation.
    pub flags1: u32,
}

/// `SYSMSI_GET_MSI_ATTRIBUTES`.
pub const GET_MSI_ATTRIBUTES: u8 = 0x03;

/// Payload for `SYSMSI_GET_MSI_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetMsiAttributesRequest {
    /// Index of the system MSI vector.
    pub sys_msi_index: u32,
}

/// Payload for `SYSMSI_GET_MSI_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetMsiAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Flags word 0 returned by the operation.
    pub flags0: u32,
    /// Flags word 1 returned by the operation.
    pub flags1: u32,
    /// System MSI name, encoded as a null-terminated string when shorter than the field.
    pub sys_msi_name: [u8; 16],
}

/// `SYSMSI_SET_MSI_STATE`.
pub const SET_MSI_STATE: u8 = 0x04;

/// Payload for `SYSMSI_SET_MSI_STATE` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetMsiStateRequest {
    /// Index of the system MSI vector.
    pub sys_msi_index: u32,
    /// Requested or current system MSI state.
    pub sys_msi_state: u32,
}

/// Payload for `SYSMSI_SET_MSI_STATE` (response).
pub type SetMsiStateResponse = crate::message::StatusResponse;

/// `SYSMSI_GET_MSI_STATE`.
pub const GET_MSI_STATE: u8 = 0x05;

/// Payload for `SYSMSI_GET_MSI_STATE` (request).
pub type GetMsiStateRequest = GetMsiAttributesRequest;

/// Payload for `SYSMSI_GET_MSI_STATE` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetMsiStateResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Requested or current system MSI state.
    pub sys_msi_state: u32,
}

/// `SYSMSI_SET_MSI_TARGET`.
pub const SET_MSI_TARGET: u8 = 0x06;

/// Payload for `SYSMSI_SET_MSI_TARGET` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetMsiTargetRequest {
    /// Index of the system MSI vector.
    pub sys_msi_index: u32,
    /// Low 32 bits of the system MSI address.
    pub sys_msi_address_low: u32,
    /// High 32 bits of the system MSI address.
    pub sys_msi_address_high: u32,
    /// Data value written to the system MSI address.
    pub sys_msi_data: u32,
}

/// Payload for `SYSMSI_SET_MSI_TARGET` (response).
pub type SetMsiTargetResponse = crate::message::StatusResponse;

/// `SYSMSI_GET_MSI_TARGET`.
pub const GET_MSI_TARGET: u8 = 0x07;

/// Payload for `SYSMSI_GET_MSI_TARGET` (request).
pub type GetMsiTargetRequest = GetMsiAttributesRequest;

/// Payload for `SYSMSI_GET_MSI_TARGET` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetMsiTargetResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Low 32 bits of the system MSI address.
    pub sys_msi_address_low: u32,
    /// High 32 bits of the system MSI address.
    pub sys_msi_address_high: u32,
    /// Data value written to the system MSI address.
    pub sys_msi_data: u32,
}
