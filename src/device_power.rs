//! RPMI 1.0 DEVICE_POWER service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-device-power.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0009;
/// RISC-V privilege levels from which DEVICE_POWER is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// Mask of the power-state value in `power_state`.
pub const STATE_VALUE_MASK: u32 = 0x0000_ffff;
/// Mask of the context-lost bit in `power_state`.
pub const STATE_CONTEXT_MASK: u32 = 1 << 16;
/// Mask of reserved bits in `power_state`.
pub const STATE_RESERVED_MASK: u32 = 0xfffe_0000;
/// First vendor-specific power-state value.
pub const STATE_VENDOR_SPECIFIC_MIN: u32 = 0x1000;
/// Mask of defined bits in `GET_ATTRIBUTES.FLAGS`.
pub const ATTRIBUTE_FLAGS_DEFINED_MASK: u32 = 0;

/// `DPWR_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `DPWR_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `DPWR_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `DPWR_GET_NUM_DOMAINS`.
pub const GET_NUM_DOMAINS: u8 = 0x02;

/// Payload for `DPWR_GET_NUM_DOMAINS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetNumDomainsResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of domains provided by the platform.
    pub num_domains: u32,
}

/// `DPWR_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x03;

/// Payload for `DPWR_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
}

/// Payload for `DPWR_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Worst-case transition time between device power states, in microseconds.
    pub transition_latency: u32,
    /// Domain name, encoded as a null-terminated string when shorter than the field.
    pub domain_name: [u8; 16],
}

/// `DPWR_SET_STATE`.
pub const SET_STATE: u8 = 0x04;

/// Payload for `DPWR_SET_STATE` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetStateRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Requested or current device power state.
    pub power_state: u32,
}

/// Payload for `DPWR_SET_STATE` (response).
pub type SetStateResponse = crate::message::StatusResponse;

/// `DPWR_GET_STATE`.
pub const GET_STATE: u8 = 0x05;

/// Payload for `DPWR_GET_STATE` (request).
pub type GetStateRequest = GetAttributesRequest;

/// Payload for `DPWR_GET_STATE` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetStateResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Requested or current device power state.
    pub power_state: u32,
}

/// Standard power-state value in `power_state[15:0]`; context is encoded separately.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum PowerState {
    /// The device is on.
    On = 0,
    /// The device is off.
    Off = 3,
}

/// Power-state bit 16: context is lost.
pub const STATE_CONTEXT_LOST: u32 = STATE_CONTEXT_MASK;
