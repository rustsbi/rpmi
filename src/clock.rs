//! RPMI 1.0 CLOCK service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-clock.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0008;
/// RISC-V privilege levels from which CLOCK is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// Mask of the clock-rate format field in `GET_ATTRIBUTES.FLAGS`.
pub const RATE_FORMAT_MASK: u32 = 0b11;
/// Mask of defined clock-rate format values.
pub const RATE_FORMAT_DEFINED_MASK: u32 = 0b01;
/// `SET_CONFIG.CONFIG` and `GET_CONFIG.CONFIG` bit indicating an enabled clock.
pub const CONFIG_ENABLED: u32 = 1 << 0;
/// Mask of defined bits in `SET_CONFIG.CONFIG` and `GET_CONFIG.CONFIG`.
pub const CONFIG_DEFINED_MASK: u32 = CONFIG_ENABLED;
/// Mask of the rate-rounding mode in `SET_RATE.FLAGS`.
pub const SET_RATE_ROUNDING_MODE_MASK: u32 = 0b11;
/// Mask of defined bits in `SET_RATE.FLAGS`.
pub const SET_RATE_FLAGS_DEFINED_MASK: u32 = SET_RATE_ROUNDING_MODE_MASK;

/// Clock-rate formats encoded in `GET_ATTRIBUTES.FLAGS[1:0]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum RateFormat {
    /// A list of discrete 64-bit rates.
    Discrete = 0,
    /// One or more linear ranges of 64-bit rates.
    LinearRange = 1,
}

/// `CLK_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `CLK_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `CLK_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `CLK_GET_NUM_CLOCKS`.
pub const GET_NUM_CLOCKS: u8 = 0x02;

/// Payload for `CLK_GET_NUM_CLOCKS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetNumClocksResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of clocks provided by the platform.
    pub num_clocks: u32,
}

/// `CLK_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x03;

/// Payload for `CLK_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    /// Identifier of the clock.
    pub clock_id: u32,
}

/// Payload for `CLK_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Number of supported rates for the clock.
    pub num_rates: u32,
    /// Worst-case time for the clock transition, in microseconds.
    pub transition_latency: u32,
    /// Clock name, encoded as a null-terminated string when shorter than the field.
    pub clock_name: [u8; 16],
}

/// `CLK_GET_SUPPORTED_RATES`.
pub const GET_SUPPORTED_RATES: u8 = 0x04;

/// Payload for `CLK_GET_SUPPORTED_RATES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedRatesRequest {
    /// Identifier of the clock.
    pub clock_id: u32,
    /// Index of the requested clock rate.
    pub clock_rate_index: u32,
}

/// Payload for `CLK_GET_SUPPORTED_RATES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedRatesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Number of additional entries available after this response.
    pub remaining: u32,
    /// Number of entries included in this response.
    pub returned: u32,
    /// Variable-length list of clock rates.
    pub clock_rate: [[u32; 2]; 0],
}

/// `CLK_SET_CONFIG`.
pub const SET_CONFIG: u8 = 0x05;

/// Payload for `CLK_SET_CONFIG` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetConfigRequest {
    /// Identifier of the clock.
    pub clock_id: u32,
    /// Clock configuration value.
    pub config: u32,
}

/// Payload for `CLK_SET_CONFIG` (response).
pub type SetConfigResponse = crate::message::StatusResponse;

/// `CLK_GET_CONFIG`.
pub const GET_CONFIG: u8 = 0x06;

/// Payload for `CLK_GET_CONFIG` (request).
pub type GetConfigRequest = GetAttributesRequest;

/// Payload for `CLK_GET_CONFIG` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetConfigResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Current clock configuration value.
    pub config: u32,
}

/// `CLK_SET_RATE`.
pub const SET_RATE: u8 = 0x07;

/// Payload for `CLK_SET_RATE` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetRateRequest {
    /// Identifier of the clock.
    pub clock_id: u32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Low 32 bits of the clock rate.
    pub clock_rate_low: u32,
    /// High 32 bits of the clock rate.
    pub clock_rate_high: u32,
}

/// Payload for `CLK_SET_RATE` (response).
pub type SetRateResponse = crate::message::StatusResponse;

/// `CLK_GET_RATE`.
pub const GET_RATE: u8 = 0x08;

/// Payload for `CLK_GET_RATE` (request).
pub type GetRateRequest = GetAttributesRequest;

/// Payload for `CLK_GET_RATE` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetRateResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Low 32 bits of the clock rate.
    pub clock_rate_low: u32,
    /// High 32 bits of the clock rate.
    pub clock_rate_high: u32,
}

/// One clock-rate linear-range tuple in the `CLK_GET_SUPPORTED_RATES` response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct LinearRate {
    /// Lower 32 bits of the minimum rate in hertz.
    pub minimum_low: u32,
    /// Upper 32 bits of the minimum rate in hertz.
    pub minimum_high: u32,
    /// Lower 32 bits of the maximum rate in hertz.
    pub maximum_low: u32,
    /// Upper 32 bits of the maximum rate in hertz.
    pub maximum_high: u32,
    /// Lower 32 bits of the step in hertz.
    pub step_low: u32,
    /// Upper 32 bits of the step in hertz.
    pub step_high: u32,
}

/// `CLK_SET_RATE` rounding mode in `flags[1:0]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum RoundingMode {
    /// Round down.
    Down = 0,
    /// Round up.
    Up = 1,
    /// Let the platform choose the closest supported rate.
    Auto = 2,
}
