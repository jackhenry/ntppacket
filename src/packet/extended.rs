use core::ops::{Deref, DerefMut};

#[cfg(feature = "derive")]
use serde::Serializer;

use crate::base::NtpPacket;

#[cfg(feature = "derive")]
fn serialize_bytes<S, const N: usize>(bytes: &[u8; N], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    use serde::Serialize;

    bytes.as_slice().serialize(serializer)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize))]
pub struct ExtendedNtpPacket<const N: usize> {
    base: NtpPacket,
    #[cfg_attr(feature = "derive", serde(serialize_with = "serialize_bytes"))]
    extension_bytes: [u8; N],
}

impl<const N: usize> ExtendedNtpPacket<N> {
    pub fn new(base: NtpPacket, extension_bytes: [u8; N]) -> Self {
        Self {
            base,
            extension_bytes,
        }
    }

    pub fn get_extension_bytes(&self) -> [u8; N] {
        self.extension_bytes
    }

    pub fn set_extension_bytes(&mut self, extension_bytes: [u8; N]) {
        self.extension_bytes = extension_bytes;
    }
}

impl<const N: usize> Deref for ExtendedNtpPacket<N> {
    type Target = NtpPacket;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}
impl<const N: usize> DerefMut for ExtendedNtpPacket<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::NtpPacket;

    #[test]
    fn test_extended_ntp_packet_new() {
        let base_packet = NtpPacket::new();
        let extension_bytes = [0x01, 0x02, 0x03, 0x04];
        let extended_packet = ExtendedNtpPacket::new(base_packet, extension_bytes);

        assert_eq!(extended_packet.base.bytes, [0; 48]);
        assert_eq!(extended_packet.extension_bytes, extension_bytes);
    }

    #[test]
    fn test_extended_ntp_packet_get_set_extension_bytes() {
        let base_packet = NtpPacket::new();
        let initial_extension_bytes = [0x01, 0x02, 0x03, 0x04];
        let mut extended_packet = ExtendedNtpPacket::new(base_packet, initial_extension_bytes);

        assert_eq!(
            extended_packet.get_extension_bytes(),
            initial_extension_bytes
        );

        let new_extension_bytes = [0x05, 0x06, 0x07, 0x08];
        extended_packet.set_extension_bytes(new_extension_bytes);
        assert_eq!(extended_packet.get_extension_bytes(), new_extension_bytes);
    }

    #[test]
    fn test_extended_ntp_packet_deref() {
        let mut base_packet = NtpPacket::new();
        base_packet.set_li(1);
        let extension_bytes = [0x01, 0x02, 0x03, 0x04];
        let extended_packet = ExtendedNtpPacket::new(base_packet, extension_bytes);

        assert_eq!(extended_packet.deref().get_li(), 1);
    }

    #[test]
    fn test_extended_ntp_packet_deref_mut() {
        let base_packet = NtpPacket::new();
        let extension_bytes = [0x01, 0x02, 0x03, 0x04];
        let mut extended_packet = ExtendedNtpPacket::new(base_packet, extension_bytes);

        assert_eq!(extended_packet.get_li(), 0); // Initial value
        extended_packet.deref_mut().set_li(2);
        assert_eq!(extended_packet.get_li(), 2);
    }
}
