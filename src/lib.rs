//! A no-std NTP packet parsing and creation library.
//!
//! This library provides functionality to parse and create NTP (Network Time Protocol) packets.
//! It supports both standard NTP packets and extended NTP packets with custom extensions.
//!
//! The primary goal is to offer a flexible and efficient way to work with NTP data
//! in environments where the standard library is not available (no-std).
//!
//! ## Features
//!
//! - `no_std` compatibility: Can be used in embedded systems or other environments without the standard library.
//! - NTP packet parsing: Easily extract information from raw NTP packet bytes.
//! - NTP packet creation: Construct NTP packets with various fields.
//! - Extended NTP packet support: Handle custom extensions to the standard NTP packet format.
//! - `defmt` support: For efficient logging in `no_std` environments (requires `defmt` feature).
//! - `serde` support: For serialization and deserialization of NTP packets (requires `derive` feature).
//! - `chrono` support: For easy conversion between `NtpTimestamp` and `chrono::DateTime<Utc>` (requires `chrono` feature).
//!
//! ## Usage
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! ntppacket = { version = "0.1.0", features = ["derive", "defmt", "chrono"] }
//! ```
//!
//! ### Example: Creating and parsing a standard NTP packet
//!
//! ```rust
//! use ntppacket::base::NtpPacket;
//! use ntppacket::NtpTimestamp;
//!
//! let mut packet = NtpPacket::new();
//! packet.set_version(4); // NTPv4
//! packet.set_mode(3); // Client mode
//! packet.set_transmit_timestamp(NtpTimestamp { seconds: 0x83AA7E80, fractions: 0x00000000 });
//!
//! assert_eq!(packet.get_version(), 4);
//! assert_eq!(packet.get_mode(), 3);
//! ```
//!
//! ### Example: Working with extended NTP packets
//!
//! ```rust
//! use ntppacket::base::NtpPacket;
//! use ntppacket::extended::ExtendedNtpPacket;
//!
//! let base_packet = NtpPacket::new();
//! let extension_data = [0xDE, 0xAD, 0xBE, 0xEF];
//! let extended_packet = ExtendedNtpPacket::new(base_packet, extension_data);
//!
//! assert_eq!(extended_packet.get_extension_bytes(), [0xDE, 0xAD, 0xBE, 0xEF]);
//! ```
//!
//! # Features
//!
//! - `default`: Enables `derive` feature.
//! - `derive`: Enables `serde` serialization for `NtpPacket` and `ExtendedNtpPacket`.
//! - `defmt`: Enables `defmt::Format` implementation for `NtpPacket` and `NtpTimestamp`.
//! - `chrono`: Enables utilities for converting between `NtpTimestamp` and `chrono::DateTime<Utc>`.
#![no_std]

mod constants;
mod error;
mod packet;
mod timestamp;

pub use packet::{base, extended};

pub use timestamp::NtpTimestamp;
