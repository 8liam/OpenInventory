//! Minimal protobuf writing for the few GC messages the app encodes by hand.

const VARINT_CONTINUE: u8 = 0x80;
const VARINT_MASK: u64 = 0x7f;
const VARINT_SHIFT: u32 = 7;

pub(crate) fn push_varint(bytes: &mut Vec<u8>, value: u64) {
    let mut rest = value;
    while rest > VARINT_MASK {
        bytes.push((rest & VARINT_MASK) as u8 | VARINT_CONTINUE);
        rest >>= VARINT_SHIFT;
    }
    bytes.push(rest as u8);
}
