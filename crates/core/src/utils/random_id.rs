use std::fmt::Write;

use super::random_id_config::RANDOM_ID_BYTES;

/// A hex id from random bytes the caller supplies. In the browser take them from
/// `getRandomValues`, which (unlike `randomUUID`) also works on plain-HTTP origins such as a
/// self-hosted `http://host.ts.net` address.
pub fn random_id(bytes: [u8; RANDOM_ID_BYTES]) -> String {
    bytes.iter().fold(String::new(), |mut id, byte| {
        // Writing to a `String` cannot fail.
        let _ = write!(id, "{byte:02x}");
        id
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_becomes_two_hex_digits() {
        let bytes = [
            0, 1, 15, 16, 127, 128, 254, 255, 0, 9, 10, 100, 171, 205, 239, 0,
        ];
        assert_eq!(random_id(bytes), "00010f107f80feff00090a64abcdef00");
    }
}
