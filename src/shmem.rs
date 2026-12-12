//! RPMI 1.0 shared-memory queue layout.
//!
//! Specification, section 1.1.1:
//! <https://docs.riscv.org/reference/rpmi/v1.0/transport.html>.

/// Width of one shared-memory queue word, in bytes.
pub const WORD_SIZE_BYTES: usize = 4;
/// Minimum shared-memory queue slot size, in bytes.
pub const MIN_SLOT_SIZE_BYTES: usize = 64;
/// Minimum shared-memory queue slot size, in words.
pub const MIN_SLOT_WORDS: usize = MIN_SLOT_SIZE_BYTES / WORD_SIZE_BYTES;
/// Queue slot index containing the consumer-owned head index.
pub const HEAD_SLOT_INDEX: usize = 0;
/// Queue slot index containing the producer-owned tail index.
pub const TAIL_SLOT_INDEX: usize = 1;
/// First queue slot index containing a message.
pub const MESSAGE_SLOT_START_INDEX: usize = 2;
/// Byte offset of the queue index in its slot.
pub const QUEUE_INDEX_OFFSET_BYTES: usize = 0;
/// Size of a queue index, in bytes.
pub const QUEUE_INDEX_SIZE_BYTES: usize = WORD_SIZE_BYTES;

/// Header flag asking the shared-memory transport to ring a response doorbell.
pub const DOORBELL_REQUEST: u8 = crate::message::DOORBELL;

/// Memory layout of one RPMI shared-memory queue.
///
/// Slot size is `WORD_SIZE_BYTES * SLOT_WORDS` bytes; `SLOT_WORDS` must be a
/// power of two and at least [`MIN_SLOT_WORDS`]. `MESSAGE_SLOTS >= 2` gives a
/// usable ring with one slot empty.
///
/// The shared-memory base address must be slot-aligned; this type does not
/// enforce that placement.
#[repr(C)]
pub struct Queue<const SLOT_WORDS: usize, const MESSAGE_SLOTS: usize> {
    /// Next message to dequeue, in word 0; remaining words are unused.
    pub head: [u32; SLOT_WORDS],
    /// Next message to enqueue, in word 0; remaining words are unused.
    pub tail: [u32; SLOT_WORDS],
    /// Message slots, indexed by head and tail starting at zero.
    pub messages: [[u32; SLOT_WORDS]; MESSAGE_SLOTS],
}

#[cfg(test)]
mod tests {
    use super::Queue;
    use core::mem::{offset_of, size_of};

    #[test]
    fn queue_offsets() {
        type Queue64 = Queue<16, 14>;
        assert_eq!(offset_of!(Queue64, head), 0);
        assert_eq!(offset_of!(Queue64, tail), 64);
        assert_eq!(offset_of!(Queue64, messages), 128);
        assert_eq!(size_of::<Queue64>(), 1024);

        type Queue256 = Queue<64, 14>;
        assert_eq!(offset_of!(Queue256, head), 0);
        assert_eq!(offset_of!(Queue256, tail), 256);
        assert_eq!(offset_of!(Queue256, messages), 512);
        assert_eq!(size_of::<Queue256>(), 4096);
    }
}
