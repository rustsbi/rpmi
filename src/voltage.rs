//! RPMI 1.0 VOLTAGE service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-voltage.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0007;
/// RISC-V privilege levels from which VOLTAGE is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// Shift of the voltage level format in `GET_ATTRIBUTES.FLAGS`.
pub const LEVEL_FORMAT_SHIFT: u32 = 1;
/// Mask of the voltage level format field in `GET_ATTRIBUTES.FLAGS`.
pub const LEVEL_FORMAT_MASK: u32 = 0b111 << LEVEL_FORMAT_SHIFT;
/// `GET_ATTRIBUTES.FLAGS` bit indicating an always-on voltage domain.
pub const ATTRIBUTE_ALWAYS_ON: u32 = 1 << 0;
/// Mask of defined `GET_ATTRIBUTES.FLAGS` bits.
pub const ATTRIBUTE_FLAGS_DEFINED_MASK: u32 = LEVEL_FORMAT_MASK | ATTRIBUTE_ALWAYS_ON;
/// `SET_CONFIG.CONFIG` and `GET_CONFIG.CONFIG` bit indicating enabled supply.
pub const CONFIG_ENABLED: u32 = 1 << 0;
/// Mask of defined bits in `SET_CONFIG.CONFIG` and `GET_CONFIG.CONFIG`.
pub const CONFIG_DEFINED_MASK: u32 = CONFIG_ENABLED;
/// Mask of defined bits in `GET_SUPPORTED_LEVELS.FLAGS`.
pub const SUPPORTED_LEVELS_FLAGS_DEFINED_MASK: u32 = 0;

/// Voltage-level formats encoded in `GET_ATTRIBUTES.FLAGS[3:1]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum LevelFormat {
    /// A list of discrete voltage values.
    Discrete = 0,
    /// One or more linear voltage ranges.
    LinearRange = 1,
}

/// One voltage linear-range tuple in the `VOLT_GET_SUPPORTED_LEVELS` response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct LinearRange {
    /// Lower voltage bound in microvolts.
    pub minimum: u32,
    /// Upper voltage bound in microvolts.
    pub maximum: u32,
    /// Voltage increment in microvolts.
    pub step: u32,
}

/// `VOLT_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `VOLT_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `VOLT_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `VOLT_GET_NUM_DOMAINS`.
pub const GET_NUM_DOMAINS: u8 = 0x02;

/// Payload for `VOLT_GET_NUM_DOMAINS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetNumDomainsResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of domains provided by the platform.
    pub num_domains: u32,
}

/// `VOLT_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x03;

/// Payload for `VOLT_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
}

/// Payload for `VOLT_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Number of levels provided by the domain.
    pub num_levels: u32,
    /// Worst-case time for the voltage transition, in microseconds.
    pub trans_latency: u32,
    /// Domain name, encoded as a null-terminated string when shorter than the field.
    pub domain_name: [u8; 16],
}

/// `VOLT_GET_SUPPORTED_LEVELS`.
pub const GET_SUPPORTED_LEVELS: u8 = 0x04;

/// Payload for `VOLT_GET_SUPPORTED_LEVELS` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedLevelsRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Index of the requested voltage level.
    pub voltage_level_index: u32,
}

/// Payload for `VOLT_GET_SUPPORTED_LEVELS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedLevelsResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Voltage level or variable-length list of voltage levels, as indicated by the payload.
    pub voltage_level: [u32; 0],
}

/// `VOLT_SET_CONFIG`.
pub const SET_CONFIG: u8 = 0x05;

/// Payload for `VOLT_SET_CONFIG` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetConfigRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Voltage configuration value.
    pub config: u32,
}

/// Payload for `VOLT_SET_CONFIG` (response).
pub type SetConfigResponse = crate::message::StatusResponse;

/// `VOLT_GET_CONFIG`.
pub const GET_CONFIG: u8 = 0x06;

/// Payload for `VOLT_GET_CONFIG` (request).
pub type GetConfigRequest = GetAttributesRequest;

/// Payload for `VOLT_GET_CONFIG` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetConfigResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Current voltage configuration value.
    pub config: u32,
}

/// `VOLT_SET_LEVEL`.
pub const SET_LEVEL: u8 = 0x07;

/// Payload for `VOLT_SET_LEVEL` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetLevelRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Requested voltage level.
    pub voltage_level: i32,
}

/// Payload for `VOLT_SET_LEVEL` (response).
pub type SetLevelResponse = crate::message::StatusResponse;

/// `VOLT_GET_LEVEL`.
pub const GET_LEVEL: u8 = 0x08;

/// Payload for `VOLT_GET_LEVEL` (request).
pub type GetLevelRequest = GetAttributesRequest;

/// Payload for `VOLT_GET_LEVEL` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetLevelResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Current voltage level.
    pub voltage_level: i32,
}
