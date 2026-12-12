//! RPMI 1.0 BASE service group.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/srvgrp-base.adoc>.

/// Service group ID.
pub const SERVICE_GROUP_ID: u16 = 0x0001;
/// RISC-V privilege levels from which the BASE service group is accessible.
pub const ACCESSIBLE_PRIVILEGE_LEVELS: &[crate::service_group::PrivilegeLevel] =
    crate::service_group::M_AND_S_MODES;

/// RPMI major version field shift in 32-bit version values.
const VERSION_MAJOR_SHIFT: u32 = 16;
/// Major version of the RPMI specification.
const SPEC_VERSION_MAJOR: u16 = 1;
/// Minor version of the RPMI specification.
const SPEC_VERSION_MINOR: u16 = 0;
/// Version value returned for RPMI 1.0.
pub const SPEC_VERSION: u32 =
    ((SPEC_VERSION_MAJOR as u32) << VERSION_MAJOR_SHIFT) | SPEC_VERSION_MINOR as u32;

/// RPMI implementation identifier assignments and ranges.
pub mod implementation_id {
    /// Implementation ID assigned to libRPMI.
    pub const LIBRPMI: u32 = 0;
    /// First implementation ID reserved for future standard assignments.
    pub const RESERVED_MIN: u32 = 1;
    /// Last implementation ID reserved for future standard assignments.
    pub const RESERVED_MAX: u32 = 0x7fff_ffff;
    /// First experimental implementation ID.
    pub const EXPERIMENTAL_MIN: u32 = 0x8000_0000;
    /// Last experimental implementation ID.
    pub const EXPERIMENTAL_MAX: u32 = 0xffff_ffff;
}

/// `BASE_GET_ATTRIBUTES.FLAGS0` bit indicating notification support.
pub const ATTRIBUTE_EVENT_NOTIFICATION_SUPPORTED: u32 = 1 << 0;
/// `BASE_GET_ATTRIBUTES.FLAGS0` bit indicating an M-mode RPMI context.
pub const ATTRIBUTE_CONTEXT_M_MODE: u32 = 1 << 1;
/// Mask of defined bits in `BASE_GET_ATTRIBUTES.FLAGS0`.
pub const ATTRIBUTE_FLAGS0_DEFINED_MASK: u32 =
    ATTRIBUTE_EVENT_NOTIFICATION_SUPPORTED | ATTRIBUTE_CONTEXT_M_MODE;

/// `BASE_ENABLE_NOTIFICATION`.
pub const ENABLE_NOTIFICATION: u8 = 0x01;

/// Payload for `BASE_ENABLE_NOTIFICATION` (request).
pub type EnableNotificationRequest = crate::message::EnableNotificationRequest;

/// Payload for `BASE_ENABLE_NOTIFICATION` (response).
pub type EnableNotificationResponse = crate::message::EnableNotificationResponse;

/// `BASE_GET_IMPLEMENTATION_VERSION`.
pub const GET_IMPLEMENTATION_VERSION: u8 = 0x02;

/// Payload for `BASE_GET_IMPLEMENTATION_VERSION` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetImplementationVersionResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// RPMI implementation version.
    pub impl_version: u32,
}

/// `BASE_GET_IMPLEMENTATION_ID`.
pub const GET_IMPLEMENTATION_ID: u8 = 0x03;

/// Payload for `BASE_GET_IMPLEMENTATION_ID` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetImplementationIdResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// RPMI implementation identifier.
    pub impl_id: u32,
}

/// `BASE_GET_SPEC_VERSION`.
pub const GET_SPEC_VERSION: u8 = 0x04;

/// Payload for `BASE_GET_SPEC_VERSION` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetSpecVersionResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// RPMI specification version supported by the implementation.
    pub spec_version: u32,
}

/// `BASE_GET_PLATFORM_INFO`.
pub const GET_PLATFORM_INFO: u8 = 0x05;

/// Payload for `BASE_GET_PLATFORM_INFO` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetPlatformInfoResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Length of the platform identifier in bytes.
    pub platform_id_len: u32,
    /// Variable-length platform identifier bytes.
    pub platform_id: [u8; 0],
}

/// `BASE_PROBE_SERVICE_GROUP`.
pub const PROBE_SERVICE_GROUP: u8 = 0x06;

/// Payload for `BASE_PROBE_SERVICE_GROUP` (request).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct ProbeServiceGroupRequest {
    /// Identifier of the service group to probe.
    pub servicegroup_id: u32,
}

/// Payload for `BASE_PROBE_SERVICE_GROUP` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct ProbeServiceGroupResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Version of the requested service group.
    pub service_group_version: u32,
}

/// `BASE_GET_ATTRIBUTES`.
pub const GET_ATTRIBUTES: u8 = 0x07;

/// Payload for `BASE_GET_ATTRIBUTES` (response).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct GetAttributesResponse {
    /// RPMI status code returned by the operation.
    pub status: i32,
    /// Flags word 0 returned by the operation.
    pub flags0: u32,
    /// Flags word 1 returned by the operation.
    pub flags1: u32,
    /// Flags word 2 returned by the operation.
    pub flags2: u32,
    /// Flags word 3 returned by the operation.
    pub flags3: u32,
}

/// BASE notification event IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum EventId {
    /// The request handler reported an error.
    RequestHandleError = 1,
}
