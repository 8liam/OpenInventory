//! Tests of the whole server over a real connection, on the fixture the parity harness uses.

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a helper that fails should fail its test"
)]

mod client;
mod golden;
mod packed_assets;
mod replay;
mod security;
mod shutdown;
mod test_server;
