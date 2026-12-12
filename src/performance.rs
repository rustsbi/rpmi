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
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Number of domains provided by the platform.
    pub num_domains: u32,
}

/// `PERF_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x03;

/// Payload for `PERF_GET_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
}

/// Payload for `PERF_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Number of levels provided by the domain.
    pub num_levels: u32,
    /// Minimum time between consecutive performance requests, in microseconds.
    pub transition_latency: u32,
    /// Domain name, encoded as a null-terminated string when shorter than the field.
    pub domain_name: [u8; 16],
}

/// `PERF_GET_SUPPORTED_LEVELS`.
pub const GET_SUPPORTED_LEVELS: u8 = 0x04;

/// Payload for `PERF_GET_SUPPORTED_LEVELS` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSupportedLevelsRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Index of the requested performance level.
    pub perf_level_index: u32,
}

/// Payload for `PERF_GET_SUPPORTED_LEVELS` (response).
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
    /// Variable-length list of performance-level attributes.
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
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Current performance level.
    pub level: u32,
}

/// `PERF_SET_LEVEL`.
pub const SET_LEVEL: u8 = 0x06;

/// Payload for `PERF_SET_LEVEL` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetLevelRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Requested performance level.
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
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Maximum performance level.
    pub max_perf_level: u32,
    /// Minimum performance level.
    pub min_perf_level: u32,
}

/// `PERF_SET_LIMIT`.
pub const SET_LIMIT: u8 = 0x08;

/// Payload for `PERF_SET_LIMIT` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SetLimitRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Maximum performance level.
    pub max_perf_level: u32,
    /// Minimum performance level.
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
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Low 32 bits of the fast-channel region physical address.
    pub region_phys_addr_low: u32,
    /// High 32 bits of the fast-channel region physical address.
    pub region_phys_addr_high: u32,
    /// Low 32 bits of the fast-channel region size.
    pub region_size_low: u32,
    /// High 32 bits of the fast-channel region size.
    pub region_size_high: u32,
}

/// `PERF_GET_FAST_CHANNEL_ATTRIBUTES`.
pub const GET_FAST_CHANNEL_ATTRIBUTES: u8 = 0x0a;

/// Payload for `PERF_GET_FAST_CHANNEL_ATTRIBUTES` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelAttributesRequest {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// RPMI service identifier.
    pub service_id: u32,
}

/// Payload for `PERF_GET_FAST_CHANNEL_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetFastChannelAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Operation-specific flags.
    pub flags: u32,
    /// Low 32 bits of the fast-channel offset within the region.
    pub fastchan_offset_low: u32,
    /// High 32 bits of the fast-channel offset within the region.
    pub fastchan_offset_high: u32,
    /// Fast-channel data size in bytes.
    pub fastchan_size: u32,
    /// Low 32 bits of the doorbell address.
    pub db_addr_low: u32,
    /// High 32 bits of the doorbell address.
    pub db_addr_high: u32,
    /// Value to write to the doorbell register.
    pub db_write_value: u32,
}

/// PERF_POWER_CHANGE event data; power is in microwatts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct PowerChangeEvent {
    /// Identifier of the domain.
    pub domain_id: u32,
    /// Power consumption associated with the performance level.
    pub power: u32,
}

/// Performance level entry; frequency in kHz, power in microwatts, latency in microseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct LevelAttribute {
    /// Index of the performance level.
    pub index: u32,
    /// Clock frequency associated with the performance level.
    pub clock_freq: u32,
    /// Power cost associated with the performance level.
    pub power_cost: u32,
    /// Transition latency for this performance level, in microseconds.
    pub transition_latency: u32,
}

/// PERF_GET_LEVEL / PERF_SET_LEVEL fast-channel payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FastLevel {
    /// Performance level carried by the fast channel.
    pub level: u32,
}

/// PERF_GET_LIMIT / PERF_SET_LIMIT fast-channel payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FastLimit {
    /// Maximum performance level.
    pub max_perf_level: u32,
    /// Minimum performance level.
    pub min_perf_level: u32,
}

/// PERFORMANCE notification event IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum EventId {
    /// The domain power consumption changed.
    PowerChange = 1,
    /// The domain performance limit changed.
    LimitChange = 2,
    /// The domain performance level changed.
    LevelChange = 3,
}

/// PERF_LIMIT_CHANGE event data.
pub type LimitChangeEvent = SetLimitRequest;

/// PERF_LEVEL_CHANGE event data.
pub type LevelChangeEvent = SetLevelRequest;
