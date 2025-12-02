# `ntppacket` - A `no_std` rust library for parsing, generating, and manipulating Network Time Protocol (NTP) packets

`ntppacket` is a Rust library designed for working with NTP (Network Time Protocol) packets in embedded and `no_std` environments. It provides efficient parsing, generation, and manipulation of NTP packets with minimal dependencies.

## Features

- **No-std compatible**: Works in embedded environments without the standard library
- **Minimal dependencies**: Only essential dependencies for core functionality
- **Feature flags**: Feature flags for `defmt`, `chrono`, and `serde`

## Usage

### Basic Example

```rust
use ntppacket::{NtpPacket, NtpTimestamp};

// Create a new NTP packet
let mut packet = NtpPacket::new();

// Set basic fields
packet.set_version(4);  // NTP version 4
packet.set_mode(3);     // Client mode
packet.set_stratum(0);  // Unspecified stratum

// Set timestamps
let timestamp = NtpTimestamp {
    seconds: 3804723000,
    fractions: 0
};

packet.set_transmit_timestamp(timestamp);
let bytes = packet.to_bytes(); // An array of bytes ready to be sent on wire
```

With the `chrono` feature enabled, you can convert between NTP timestamps and `chrono::DateTime<Utc>`:

```rust
#[cfg(feature = "chrono")]
{
    use ntppacket::NtpTimestamp;
    use chrono::{Utc, TimeZone};
    
    // Convert from chrono DateTime to NTP timestamp
    let datetime = Utc::now();
    let ntp_timestamp = NtpTimestamp::from(datetime);
    
    // Convert back to chrono DateTime
    let datetime_back = chrono::DateTime::<Utc>::try_from(ntp_timestamp).unwrap();
}
```

## API Reference

### NtpPacket

The `NtpPacket` struct represents a standard 48-byte NTP packet (no extensions) with methods to get and set all standard NTP fields.

### NtpTimestamp

The `NtpTimestamp` struct represents NTP timestamps with seconds and fractional seconds components:

- Supports arithmetic operations (Add, Sub)
- Optional conversion to/from `chrono::DateTime<Utc>` (with `chrono` feature)
- Serialization support (with `serde` feature)

## Feature Flags

- `chrono`: Enables conversion between NTP timestamps and `chrono::DateTime<Utc>`
- `defmt`: Enables `defmt::Format` trait to facilitate debugging in `no_std` environments
- `serde`: Enables serialization support (TODO: Add deserialization)

## Development

Take a look at the `Justfile`. It's pretty straightforward:

`just check` - Runs `cargo check --all-features`
`just test` - Runs `cargo test --lib --all-features`
`just coverage` - Runs `tarpaulin` to check unit test coverage

## License

MIT
