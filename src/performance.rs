//! RPMI 1.0 PERFORMANCE service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-performance.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x000a;
/// RISC-V privilege levels from which PERFORMANCE is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// `GET_ATTRIBUTES.FLAGS` bit indicating fast-channel support.
pub const ATTRIBUTE_FAST_CHANNEL_SUPPORTED: u32 = 1 << 0;
/// `GET_ATTRIBUTES.FLAGS` bit indicating performance-level changes are supported.
pub const ATTRIBUTE_LEVEL_CHANGE_SUPPORTED: u32 = 1 << 1;
/// `GET_ATTRIBUTES.FLAGS` bit indicating performance-limit changes are supported.
pub const ATTRIBUTE_LIMIT_CHANGE_SUPPORTED: u32 = 1 << 2;
/// Mask of defined `GET_ATTRIBUTES.FLAGS` bits.
pub const ATTRIBUTE_FLAGS_DEFINED_MASK: u32 = ATTRIBUTE_FAST_CHANNEL_SUPPORTED
    | ATTRIBUTE_LEVEL_CHANGE_SUPPORTED
    | ATTRIBUTE_LIMIT_CHANGE_SUPPORTED;
/// Mask of defined bits in `GET_SUPPORTED_LEVELS.FLAGS`.
pub const SUPPORTED_LEVELS_FLAGS_DEFINED_MASK: u32 = 0;

/// PERFORMANCE fast-channel layout and attribute definitions.
pub mod fast_channel {
    /// Required alignment of the PERFORMANCE fast-channel region base, in bytes.
    pub const FAST_CHANNEL_REGION_ALIGNMENT: usize = 8;

    /// Bit indicating that the PERFORMANCE fast-channel doorbell is supported.
    pub const DOORBELL_SUPPORTED: u32 = 1 << 0;
    /// Bit position of the PERFORMANCE doorbell width field.
    pub const DOORBELL_WIDTH_SHIFT: u32 = 1;
    /// Mask of the PERFORMANCE doorbell width field.
    pub const DOORBELL_WIDTH_MASK: u32 = 0b11 << DOORBELL_WIDTH_SHIFT;
    /// Mask of all defined PERFORMANCE doorbell flags.
    pub const DOORBELL_FLAGS_MASK: u32 = DOORBELL_SUPPORTED | DOORBELL_WIDTH_MASK;

    /// Mask of defined `GET_FAST_CHANNEL_ATTRIBUTES.FLAGS` bits.
    pub const FAST_CHANNEL_ATTRIBUTES_FLAGS_DEFINED_MASK: u32 = DOORBELL_FLAGS_MASK;

    /// Encodings of the PERFORMANCE doorbell register width.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    #[repr(u32)]
    pub enum DoorbellWidth {
        /// An 8-bit register.
        Bits8 = 0b00 << DOORBELL_WIDTH_SHIFT,
        /// A 16-bit register.
        Bits16 = 0b01 << DOORBELL_WIDTH_SHIFT,
        /// A 32-bit register.
        Bits32 = 0b10 << DOORBELL_WIDTH_SHIFT,
    }
}

/// `PERF_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `PERF_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `PERF_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `PERF_GET_NUM_DOMAINS`.
pub const GET_NUM_DOMAINS: u8 = 0x02;

/// Payload for `PERF_GET_NUM_DOMAINS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetNumDomainsResponse {
    pub status: i32,
    pub num_domains: u32,
}

/// `PERF_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x03;

/// Payload for `PERF_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    pub domain_id: u32,
}

/// Payload for `PERF_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    pub status: i32,
    pub flags: u32,
    pub num_levels: u32,
    pub transition_latency: u32,
    pub domain_name: [u8; 16],
}

/// `PERF_GET_SUPPORTED_LEVELS`.
pub const GET_SUPPORTED_LEVELS: u8 = 0x04;

/// Payload for `PERF_GET_SUPPORTED_LEVELS` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedLevelsRequest {
    pub domain_id: u32,
    pub perf_level_index: u32,
}

/// Payload for `PERF_GET_SUPPORTED_LEVELS` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedLevelsResponse {
    pub status: i32,
    pub flags: u32,
    pub remaining: u32,
    pub returned: u32,
    pub level: [[u32; 4]; 0],
}

/// `PERF_GET_LEVEL`.
pub const GET_LEVEL: u8 = 0x05;

/// Payload for `PERF_GET_LEVEL` (request).
pub type GetLevelRequest = GetAttributesRequest;

/// Payload for `PERF_GET_LEVEL` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetLevelResponse {
    pub status: i32,
    pub level: u32,
}

/// `PERF_SET_LEVEL`.
pub const SET_LEVEL: u8 = 0x06;

/// Payload for `PERF_SET_LEVEL` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetLevelRequest {
    pub domain_id: u32,
    pub level: u32,
}

/// Payload for `PERF_SET_LEVEL` (response).
pub type SetLevelResponse = crate::message::StatusResponse;

/// `PERF_GET_LIMIT`.
pub const GET_LIMIT: u8 = 0x07;

/// Payload for `PERF_GET_LIMIT` (request).
pub type GetLimitRequest = GetAttributesRequest;

/// Payload for `PERF_GET_LIMIT` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetLimitResponse {
    pub status: i32,
    pub max_perf_level: u32,
    pub min_perf_level: u32,
}

/// `PERF_SET_LIMIT`.
pub const SET_LIMIT: u8 = 0x08;

/// Payload for `PERF_SET_LIMIT` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetLimitRequest {
    pub domain_id: u32,
    pub max_perf_level: u32,
    pub min_perf_level: u32,
}

/// Payload for `PERF_SET_LIMIT` (response).
pub type SetLimitResponse = crate::message::StatusResponse;

/// `PERF_GET_FAST_CHANNEL_REGION`.
pub const GET_FAST_CHANNEL_REGION: u8 = 0x09;

/// Payload for `PERF_GET_FAST_CHANNEL_REGION` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelRegionResponse {
    pub status: i32,
    pub region_phys_addr_low: u32,
    pub region_phys_addr_high: u32,
    pub region_size_low: u32,
    pub region_size_high: u32,
}

/// `PERF_GET_FAST_CHANNEL_ATTRIBUTES`.
pub const GET_FAST_CHANNEL_ATTRIBUTES: u8 = 0x0a;

/// Payload for `PERF_GET_FAST_CHANNEL_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelAttributesRequest {
    pub domain_id: u32,
    pub service_id: u32,
}

/// Payload for `PERF_GET_FAST_CHANNEL_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelAttributesResponse {
    pub status: i32,
    pub flags: u32,
    pub fastchan_offset_low: u32,
    pub fastchan_offset_high: u32,
    pub fastchan_size: u32,
    pub db_addr_low: u32,
    pub db_addr_high: u32,
    pub db_write_value: u32,
}

/// PERF_POWER_CHANGE event data; power is in microwatts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct PowerChangeEvent {
    pub domain_id: u32,
    pub power: u32,
}

/// Performance level entry; frequency in kHz, power in microwatts, latency in microseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct LevelAttribute {
    pub index: u32,
    pub clock_freq: u32,
    pub power_cost: u32,
    pub transition_latency: u32,
}

/// PERF_GET_LEVEL / PERF_SET_LEVEL fast-channel payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FastLevel {
    pub level: u32,
}

/// PERF_GET_LIMIT / PERF_SET_LIMIT fast-channel payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FastLimit {
    pub max_perf_level: u32,
    pub min_perf_level: u32,
}

/// PERFORMANCE notification event IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum EventId {
    PowerChange = 1,
    LimitChange = 2,
    LevelChange = 3,
}

/// PERF_LIMIT_CHANGE event data.
pub type LimitChangeEvent = SetLimitRequest;

/// PERF_LEVEL_CHANGE event data.
pub type LevelChangeEvent = SetLevelRequest;
