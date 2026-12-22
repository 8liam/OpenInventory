//! What we tell Steam about this device. It has to stay the same between logons, or Steam
//! treats each one as a new machine.

use std::fmt::Write;

use sha1::{Digest, Sha1};

use super::config::{MACHINE_NAME_LETTERS, MACHINE_NAME_PREFIX, OS_TYPE};
use crate::SteamId;

/// A Windows-style computer name derived from the real one, which stays private.
pub(super) fn machine_name(hostname: &str) -> String {
    let hash = Sha1::digest(hostname);
    let letters = hash
        .iter()
        .take(MACHINE_NAME_LETTERS)
        .map(|byte| char::from(b'A' + byte % 26));
    MACHINE_NAME_PREFIX.chars().chain(letters).collect()
}

/// This computer's [`machine_name`].
pub(super) fn this_machine_name() -> String {
    machine_name(&gethostname::gethostname().to_string_lossy())
}

/// The logon message carries the (negative) EOSType in an unsigned field.
pub(crate) fn os_type() -> u32 {
    OS_TYPE as u32
}

/// A machine id in Steam's binary key-value format, made from the account so it never changes.
pub(crate) fn machine_id(steam_id: SteamId) -> Vec<u8> {
    let mut bytes = b"\0MessageObject\0".to_vec();
    for key in ["BB3", "FF2", "3B3"] {
        let mut hex = String::new();
        for byte in Sha1::digest(format!("SteamUser Hash {key} {steam_id}")) {
            // Writing to a String cannot fail.
            let _ = write!(hex, "{byte:02x}");
        }
        bytes.push(1); // a string value
        for text in [key, &hex] {
            bytes.extend_from_slice(text.as_bytes());
            bytes.push(0);
        }
    }
    bytes.extend_from_slice(&[8, 8]); // end of the object, end of the document
    bytes
}
