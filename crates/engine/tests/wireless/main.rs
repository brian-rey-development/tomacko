//! The engine against a simulated device, over real sockets.

#![expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a panic is how a test fails"
)]

mod connections;
mod deliveries;
mod desk;
mod koreader;
