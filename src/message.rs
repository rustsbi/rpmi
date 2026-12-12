//! RPMI 1.0 message headers and common payloads.
//!
//! Specification: <https://github.com/riscv-non-isa/riscv-rpmi/blob/v1.0/src/message-protocol.adoc>.

/// Message type in `Header::flags[2:0]`.
pub const TYPE_MASK: u8 = 0x07;
/// Shift of the message type field in `Header::flags`.
pub const TYPE_SHIFT: u32 = 0;
/// Reserved bits in `Header::flags` that must be zero.
pub const FLAGS_RESERVED_MASK: u8 = 0xf0;
/// Header size in bytes.
pub const HEADER_SIZE_BYTES: usize = 8;
/// Width of a protocol word in bytes.
pub const WORD_SIZE_BYTES: usize = 4;
/// Byte offset of `Header::service_group_id`.
pub const HEADER_SERVICE_GROUP_ID_OFFSET: usize = 0;
/// Byte offset of `Header::service_id`.
pub const HEADER_SERVICE_ID_OFFSET: usize = 2;
/// Byte offset of `Header::flags`.
pub const HEADER_FLAGS_OFFSET: usize = 3;
/// Byte offset of `Header::data_len`.
pub const HEADER_DATA_LEN_OFFSET: usize = 4;
/// Byte offset of `Header::token`.
pub const HEADER_TOKEN_OFFSET: usize = 6;
/// Shift of the service-group ID in message header word 0.
pub const HEADER_WORD0_SERVICE_GROUP_ID_SHIFT: u32 = 0;
/// Mask of the service-group ID in message header word 0.
pub const HEADER_WORD0_SERVICE_GROUP_ID_MASK: u32 = 0x0000_ffff;
/// Shift of the service ID in message header word 0.
pub const HEADER_WORD0_SERVICE_ID_SHIFT: u32 = 16;
/// Mask of the service ID in message header word 0.
pub const HEADER_WORD0_SERVICE_ID_MASK: u32 = 0x00ff_0000;
/// Shift of the flags in message header word 0.
pub const HEADER_WORD0_FLAGS_SHIFT: u32 = 24;
/// Mask of the flags in message header word 0.
pub const HEADER_WORD0_FLAGS_MASK: u32 = 0xff00_0000;
/// Shift of the data length in message header word 1.
pub const HEADER_WORD1_DATA_LEN_SHIFT: u32 = 0;
/// Mask of the data length in message header word 1.
pub const HEADER_WORD1_DATA_LEN_MASK: u32 = 0x0000_ffff;
/// Shift of the token in message header word 1.
pub const HEADER_WORD1_TOKEN_SHIFT: u32 = 16;
/// Mask of the token in message header word 1.
pub const HEADER_WORD1_TOKEN_MASK: u32 = 0xffff_0000;
/// Message type in `Header::flags[2:0]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum MessageType {
    NormalRequest = 0,
    PostedRequest = 1,
    Acknowledgement = 2,
    Notification = 3,
}
/// Shared-memory transport: request a doorbell for the response.
pub const DOORBELL: u8 = 1 << 3;
/// Notifications use service ID zero.
pub const NOTIFICATION_SERVICE_ID: u8 = 0;
/// Event header size in bytes.
pub const EVENT_HEADER_SIZE_BYTES: usize = 4;
/// Mask of the event data length field in event header word 0.
pub const EVENT_DATA_LEN_MASK: u32 = 0x0000_ffff;
/// Shift of the event ID in event header word 0.
pub const EVENT_ID_SHIFT: u32 = 16;
/// Mask of the event ID in event header word 0.
pub const EVENT_ID_MASK: u32 = 0x00ff_0000;
/// Reserved bits in event header word 0 that must be zero.
pub const EVENT_HEADER_RESERVED_MASK: u32 = 0xff00_0000;
/// Requested operation in `EnableNotificationRequest::req_state`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum NotificationRequestState {
    Disable = 0,
    Enable = 1,
    Query = 2,
}

/// Notification state values returned in `EnableNotificationResponse`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum NotificationState {
    /// Notifications are disabled.
    Disabled = 0,
    /// Notifications are enabled.
    Enabled = 1,
}

/// Eight-byte message header; `data_len` is a multiple of four bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Header {
    pub service_group_id: u16,
    pub service_id: u8,
    pub flags: u8,
    pub data_len: u16,
    pub token: u16,
}

/// Message header followed by raw payload words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Message<const WORDS: usize> {
    pub header: Header,
    pub data: [u32; WORDS],
}

/// Four-byte event header; `data_len` is a multiple of four bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct EventHeader {
    pub data_len: u16,
    pub event_id: u8,
    pub reserved: u8,
}

/// One notification event followed by raw event data words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Event<const WORDS: usize> {
    pub header: EventHeader,
    pub data: [u32; WORDS],
}

/// Status-only acknowledgement payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct StatusResponse {
    pub status: i32,
}

/// Common `ENABLE_NOTIFICATION` request payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct EnableNotificationRequest {
    pub event_id: u32,
    pub req_state: u32,
}

/// Common `ENABLE_NOTIFICATION` response payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct EnableNotificationResponse {
    pub status: i32,
    pub current_state: u32,
}
