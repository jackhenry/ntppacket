#[cfg(feature = "defmt")]
use defmt::{Format, Formatter, write};

#[cfg(feature = "derive")]
use serde::{Serialize, Serializer};

use crate::NtpTimestamp;

#[cfg(feature = "derive")]
fn serialize_bytes<S>(bytes: &[u8; 48], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    bytes.as_slice().serialize(serializer)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize))]
pub struct NtpPacket {
    #[cfg_attr(feature = "derive", serde(serialize_with = "serialize_bytes"))]
    pub bytes: [u8; 48],
}

impl NtpPacket {
    /// Creates a new `NtpPacket` with all bytes initialized to zero.
    pub fn new() -> Self {
        NtpPacket { bytes: [0; 48] }
    }

    /// Creates an `NtpPacket` from a 48-byte array.
    pub fn from_bytes(bytes: [u8; 48]) -> Self {
        NtpPacket { bytes }
    }

    /// Converts the `NtpPacket` into a 48-byte array.
    pub fn to_bytes(&self) -> [u8; 48] {
        self.bytes
    }
}

impl NtpPacket {
    /// Calculate the round-trip time (RTT) by subtracting origin timestamp from transmit timestamp.
    pub fn rtt(&self) -> NtpTimestamp {
        let transmit_ts = self.get_transmit_timestamp();
        let origin_ts = self.get_origin_timestamp();
        transmit_ts - origin_ts
    }

    /// Get the leap indicator (li)
    pub fn get_li(&self) -> u8 {
        self.bytes[0] >> 6
    }

    /// Set the leap indicator (li)
    pub fn set_li(&mut self, li: u8) {
        // Clear the LI bits (6-7) first
        self.bytes[0] &= 0b0011_1111;
        // Set the new LI value (masked to 2 bits and shifted to position)
        self.bytes[0] |= (li & 0b11) << 6;
    }

    /*
     Version
     bits[2:4]
    */
    /// Get NTP version
    pub fn get_version(&self) -> u8 {
        (self.bytes[0] & 0b0011_1000) >> 3
    }

    /// Set NTP version
    pub fn set_version(&mut self, version: u8) {
        // Clear the version bits (3-5) first
        self.bytes[0] &= 0b1100_0111;
        // Set the new version value (masked to 3 bits and shifted to position)
        self.bytes[0] |= (version & 0b111) << 3;
    }
    /*
     Mode
     bits[5:7]
    */
    pub fn get_mode(&self) -> u8 {
        self.bytes[0] & 0b0000_0111
    }

    /// Set NTP mode
    pub fn set_mode(&mut self, mode: u8) {
        // Clear the mode bits (0-2) first
        self.bytes[0] &= 0b1111_1000;
        // Set the new mode value (masked to 3 bits)
        self.bytes[0] |= mode & 0b111;
    }

    /*
     Stratum
     bits[8:15]
    */
    /// Get the stratum level of the local clock
    pub fn get_stratum(&self) -> u8 {
        self.bytes[1]
    }

    /// Set the stratum level of the local clock
    pub fn set_stratum(&mut self, stratum: u8) {
        self.bytes[1] = stratum;
    }
    /*
        poll
        bits[16:23]
    */
    /// Get the maximum interval between successive messages
    pub fn get_poll(&self) -> u8 {
        self.bytes[2]
    }

    /// Set the maximum interval between successive messages
    pub fn set_poll(&mut self, poll: u8) {
        self.bytes[2] = poll;
    }
    /*
        precision
        bits[24:31]
    */
    /// Get the precision of the system clock
    pub fn get_precision(&self) -> u8 {
        self.bytes[3]
    }

    /// Set the precision of the system clock
    pub fn set_precision(&mut self, precision: u8) {
        self.bytes[3] = precision;
    }
    /*
        root_delay
        bits[32:63]
    */
    /// Get the total round-trip delay to the reference clock
    pub fn get_root_delay(&self) -> u32 {
        let bytes: [u8; 4] = self.bytes[4..8].try_into().unwrap();
        u32::from_be_bytes(bytes)
    }

    /// Set the total round-trip delay to the reference clock
    pub fn set_root_delay(&mut self, root_delay: u32) {
        let bytes = root_delay.to_be_bytes();
        self.bytes[4] = bytes[0];
        self.bytes[5] = bytes[1];
        self.bytes[6] = bytes[2];
        self.bytes[7] = bytes[3];
    }
    /*
        root_dispersion
        bits[64:95]
    */
    /// Get the maximum error relative to the reference clock
    pub fn get_root_dispersion(&self) -> u32 {
        let bytes: [u8; 4] = self.bytes[8..12].try_into().unwrap();
        u32::from_be_bytes(bytes)
    }

    /// Set the maximum error relative to the reference clock
    pub fn set_root_dispersion(&mut self, root_dispersion: u32) {
        let bytes = root_dispersion.to_be_bytes();
        self.bytes[8] = bytes[0];
        self.bytes[9] = bytes[1];
        self.bytes[10] = bytes[2];
        self.bytes[11] = bytes[3];
    }
    /*
        ref_id
        bits[96:127]
    */
    /// Get the reference identifier
    pub fn get_ref_id(&self) -> u32 {
        let bytes: [u8; 4] = self.bytes[12..16].try_into().unwrap();
        u32::from_be_bytes(bytes)
    }

    /// Set the reference identifier
    pub fn set_ref_id(&mut self, ref_id: u32) {
        let bytes = ref_id.to_be_bytes();
        self.bytes[12] = bytes[0];
        self.bytes[13] = bytes[1];
        self.bytes[14] = bytes[2];
        self.bytes[15] = bytes[3];
    }

    /*
        ref_timestamp
        bits[96:127]
    */
    /// Get the reference timestamp
    pub fn get_ref_timestamp(&self) -> NtpTimestamp {
        let bytes: [u8; 8] = self.bytes[16..24].try_into().unwrap();
        let timestamp_u64 = u64::from_be_bytes(bytes);
        NtpTimestamp {
            seconds: (timestamp_u64 >> 32) as u32,
            fractions: (timestamp_u64 & 0xFFFFFFFF) as u32,
        }
    }

    /// Set the reference timestamp
    pub fn set_ref_timestamp(&mut self, ref_timestamp: NtpTimestamp) {
        let timestamp_u64: u64 =
            (ref_timestamp.seconds as u64) << 32 | (ref_timestamp.fractions as u64);
        let bytes = timestamp_u64.to_be_bytes();
        self.bytes[16..24].copy_from_slice(&bytes);
    }

    /*
        origin_timestamp
        bits[96:127]
    */
    pub fn get_origin_timestamp(&self) -> NtpTimestamp {
        let bytes: [u8; 8] = self.bytes[24..32].try_into().unwrap();
        let timestamp_u64 = u64::from_be_bytes(bytes);
        NtpTimestamp {
            seconds: (timestamp_u64 >> 32) as u32,
            fractions: (timestamp_u64 & 0xFFFFFFFF) as u32,
        }
    }

    pub fn set_origin_timestamp(&mut self, origin_timestamp: NtpTimestamp) {
        let timestamp_u64: u64 =
            (origin_timestamp.seconds as u64) << 32 | (origin_timestamp.fractions as u64);
        let bytes = timestamp_u64.to_be_bytes();
        self.bytes[24..32].copy_from_slice(&bytes);
    }

    /*
        receive_timestamp
        bits[96:127]
    */
    pub fn get_receive_timestamp(&self) -> NtpTimestamp {
        let bytes: [u8; 8] = self.bytes[32..40].try_into().unwrap();
        let timestamp_u64 = u64::from_be_bytes(bytes);
        NtpTimestamp {
            seconds: (timestamp_u64 >> 32) as u32,
            fractions: (timestamp_u64 & 0xFFFFFFFF) as u32,
        }
    }

    pub fn set_receive_timestamp(&mut self, receive_timestamp: NtpTimestamp) {
        let timestamp_u64: u64 =
            (receive_timestamp.seconds as u64) << 32 | (receive_timestamp.fractions as u64);
        let bytes = timestamp_u64.to_be_bytes();
        self.bytes[32..40].copy_from_slice(&bytes);
    }

    /*
        transmit_timestamp
        bits[96:127]
    */
    pub fn get_transmit_timestamp(&self) -> NtpTimestamp {
        let bytes: [u8; 8] = self.bytes[40..48].try_into().unwrap();
        let timestamp_u64 = u64::from_be_bytes(bytes);
        NtpTimestamp {
            seconds: (timestamp_u64 >> 32) as u32,
            fractions: (timestamp_u64 & 0xFFFFFFFF) as u32,
        }
    }

    pub fn set_transmit_timestamp(&mut self, transmit_timestamp: NtpTimestamp) {
        let timestamp_u64: u64 =
            (transmit_timestamp.seconds as u64) << 32 | (transmit_timestamp.fractions as u64);
        let bytes = timestamp_u64.to_be_bytes();
        self.bytes[40..48].copy_from_slice(&bytes);
    }
}

#[cfg(feature = "defmt")]
impl Format for NtpPacket {
    fn format(&self, fmt: Formatter) {
        write!(fmt, "Leap Indicator (LI): {}\n", self.get_li());
        write!(fmt, "Version: {}\n", self.get_version());
        write!(fmt, "Mode: {}\n", self.get_mode());
        write!(fmt, "Poll: {}\n", self.get_poll());
        write!(fmt, "Precision: {}\n", self.get_precision());
        write!(fmt, "Root Delay: {}\n", self.get_root_delay());
        write!(fmt, "Root Dispersion: {}\n", self.get_root_dispersion());
        write!(fmt, "Ref Id: {}\n", self.get_ref_id());
        write!(fmt, "Reference Timestamp: {}\n", self.get_ref_timestamp());
        write!(fmt, "Origin Timestamp: {}\n", self.get_origin_timestamp());
        write!(fmt, "Receive Timestamp: {}\n", self.get_receive_timestamp());
        write!(
            fmt,
            "Transmit Timestamp: {}\n",
            self.get_transmit_timestamp()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{NtpPacket, NtpTimestamp};
    #[cfg(feature = "chrono")]
    use chrono::{TimeZone, Utc};

    #[test]
    #[cfg(feature = "chrono")]
    fn test_ntp_packet_timestamp_get_set() {
        let mut packet = NtpPacket::new();
        let original_datetime = Utc.timestamp_opt(1722340800, 750_000_000).single().unwrap();
        let ntp_ts = NtpTimestamp::from(original_datetime);

        packet.set_ref_timestamp(ntp_ts);
        packet.set_origin_timestamp(ntp_ts);
        packet.set_receive_timestamp(ntp_ts);
        packet.set_transmit_timestamp(ntp_ts);

        assert_eq!(packet.get_ref_timestamp(), ntp_ts);
        assert_eq!(packet.get_origin_timestamp(), ntp_ts);
        assert_eq!(packet.get_receive_timestamp(), ntp_ts);
        assert_eq!(packet.get_transmit_timestamp(), ntp_ts);
    }

    #[test]
    #[cfg(feature = "chrono")]
    fn test_ref_timestamp_get_set() {
        let mut packet = NtpPacket::new();
        let ts = Utc.timestamp_nanos(1_000_000_000);
        let ntp_ts = NtpTimestamp::from(ts);

        packet.set_ref_timestamp(ntp_ts);
        let actual = packet.get_ref_timestamp();
        assert_eq!(ntp_ts, actual);
    }

    #[test]
    fn test_rtt() {
        let mut packet = NtpPacket::new();
        let origin_ts = NtpTimestamp {
            seconds: 100,
            fractions: 0,
        };
        let transmit_ts = NtpTimestamp {
            seconds: 110,
            fractions: 0,
        };
        packet.set_origin_timestamp(origin_ts);
        packet.set_transmit_timestamp(transmit_ts);
        assert_eq!(
            packet.rtt(),
            NtpTimestamp {
                seconds: 10,
                fractions: 0
            }
        );
    }

    #[test]
    fn test_poll_get_set() {
        let mut packet = NtpPacket::new();
        for poll_val in 0..=255 {
            packet.set_poll(poll_val);
            assert_eq!(
                packet.get_poll(),
                poll_val,
                "Failed for Poll value {}",
                poll_val
            );
        }
    }

    #[test]
    fn test_precision_get_set() {
        let mut packet = NtpPacket::new();
        for precision_val in 0..=255 {
            packet.set_precision(precision_val);
            assert_eq!(
                packet.get_precision(),
                precision_val,
                "Failed for Precision value {}",
                precision_val
            );
        }
    }

    #[test]
    fn test_root_delay_get_set() {
        let mut packet = NtpPacket::new();
        let test_values = [0, 1, 0xFFFFFFFF];
        for &val in test_values.iter() {
            packet.set_root_delay(val);
            assert_eq!(
                packet.get_root_delay(),
                val,
                "Failed for Root Delay value {}",
                val
            );
        }
    }

    #[test]
    fn test_root_dispersion_get_set() {
        let mut packet = NtpPacket::new();
        let test_values = [0, 1, 0xFFFFFFFF];
        for &val in test_values.iter() {
            packet.set_root_dispersion(val);
            assert_eq!(
                packet.get_root_dispersion(),
                val,
                "Failed for Root Dispersion value {}",
                val
            );
        }
    }

    #[test]
    fn test_ref_id_get_set() {
        let mut packet = NtpPacket::new();
        let test_values = [0, 1, 0xFFFFFFFF];
        for &val in test_values.iter() {
            packet.set_ref_id(val);
            assert_eq!(packet.get_ref_id(), val, "Failed for Ref ID value {}", val);
        }
    }

    #[test]
    fn test_li_get_set() {
        let mut packet = NtpPacket::new();
        for li_val in 0..=3 {
            packet.set_li(li_val);
            assert_eq!(packet.get_li(), li_val, "Failed for LI value {}", li_val);
        }
    }

    #[test]
    fn test_version_get_set() {
        let mut packet = NtpPacket::new();
        // NTP versions typically 1-4, test inside this range
        for version_val in 1..=4 {
            packet.set_version(version_val);
            assert_eq!(
                packet.get_version(),
                version_val,
                "Failed for Version value {}",
                version_val
            );
        }
    }

    #[test]
    fn test_mode_get_set() {
        let mut packet = NtpPacket::new();
        // NTP modes typically 0-7
        for mode_val in 0..=7 {
            packet.set_mode(mode_val);
            assert_eq!(
                packet.get_mode(),
                mode_val,
                "Failed for Mode value {}",
                mode_val
            );
        }
    }

    #[test]
    fn test_stratum_get_set() {
        let mut packet = NtpPacket::new();
        packet.set_stratum(1);
        assert_eq!(packet.get_stratum(), 1);
        packet.set_stratum(16); // Unsynchronized
        assert_eq!(packet.get_stratum(), 16);
        packet.set_stratum(255);
        assert_eq!(packet.get_stratum(), 255);
    }

    #[test]
    fn test_new_and_from_to_bytes() {
        let packet = NtpPacket::new();
        assert_eq!(packet.bytes, [0; 48]);

        let custom_bytes = [0x11; 48];
        let packet_from_bytes = NtpPacket::from_bytes(custom_bytes);
        assert_eq!(packet_from_bytes.bytes, custom_bytes);

        let recovered_bytes = packet_from_bytes.to_bytes();
        assert_eq!(recovered_bytes, custom_bytes);
    }
}
