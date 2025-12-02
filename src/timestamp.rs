use core::ops::{Add, Sub};

#[cfg(feature = "chrono")]
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};

use crate::{constants::NTP_EPOCH_OFFSET, error::NtpTimestampError};

/// Represents an NTP timestamp, composed of seconds and fractional seconds.
/// This format is used for various timestamp fields within an NTP packet.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "derive", derive(serde::Serialize))]
pub struct NtpTimestamp {
    pub seconds: u32,
    pub fractions: u32,
}

impl Add for NtpTimestamp {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let self_total = (self.seconds as u64) << 32 | (self.fractions as u64);
        let rhs_total = (rhs.seconds as u64) << 32 | (rhs.fractions as u64);
        let sum = self_total.wrapping_add(rhs_total);
        NtpTimestamp {
            seconds: (sum >> 32) as u32,
            fractions: (sum & 0xFFFFFFFF) as u32,
        }
    }
}

impl Sub for NtpTimestamp {
    type Output = Self;

    /// Subtraction operator for NtpTimestamp. Wrapped subtraction is used in cases where rhs < lhs
    fn sub(self, rhs: Self) -> Self::Output {
        // Convert to u64 to handle potential underflow
        let self_total = (self.seconds as u64) << 32 | (self.fractions as u64);
        let rhs_total = (rhs.seconds as u64) << 32 | (rhs.fractions as u64);

        // Calculate difference (unsigned underflow is well-defined in Rust)
        let diff = self_total.wrapping_sub(rhs_total);

        // Convert back to NtpTimestamp format
        NtpTimestamp {
            seconds: (diff >> 32) as u32,
            fractions: (diff & 0xFFFFFFFF) as u32,
        }
    }
}

#[cfg(feature = "chrono")]
impl From<DateTime<Utc>> for NtpTimestamp {
    fn from(dt: DateTime<Utc>) -> Self {
        let secs = dt.timestamp() as u64 + NTP_EPOCH_OFFSET;
        let nanos = dt.timestamp_subsec_nanos();
        let frac = (nanos as u64 * (1u64 << 32) / 1_000_000_000) as u32;

        NtpTimestamp {
            seconds: secs as u32, // NTP timestamps are u32 for seconds
            fractions: frac,
        }
    }
}

#[cfg(feature = "chrono")]
impl TryFrom<NtpTimestamp> for DateTime<Utc> {
    type Error = crate::error::NtpTimestampError;

    fn try_from(ntp_ts: NtpTimestamp) -> Result<Self, Self::Error> {
        // let unix_secs = ntp_ts.seconds as u64 - NTP_EPOCH_OFFSET;
        let unix_secs = (ntp_ts.seconds as u64)
            .checked_sub(NTP_EPOCH_OFFSET)
            .ok_or(crate::error::NtpTimestampError::ConversionBeforeUnixEpoch)?;
        let nanos = (ntp_ts.fractions as u64 * 1_000_000_000 / (1u64 << 32)) as u32;

        DateTime::from_timestamp(unix_secs as i64, nanos)
            .ok_or(crate::error::NtpTimestampError::ConversionBeforeUnixEpoch)
    }
}

impl NtpTimestamp {
    /// Creates an NtpTimestamp from NaiveDate and NaiveTime (both in UTC)
    #[cfg(feature = "chrono")]
    pub fn from_naive_date_and_time(date: NaiveDate, time: NaiveTime) -> NtpTimestamp {
        // Combine date and time into a NaiveDateTime
        let naive_datetime = date.and_time(time);

        // Convert to DateTime<Utc> - this assumes the naive datetime is in UTC
        let datetime_utc = DateTime::<Utc>::from_naive_utc_and_offset(naive_datetime, Utc);

        // Use the existing From<DateTime<Utc>> implementation
        NtpTimestamp::from(datetime_utc)
    }

    /// Checked divison by u8. Returns NtpTimestampError::DivisionByZero if 0 is passed as rhs
    pub fn checked_div(&self, rhs: u8) -> Result<NtpTimestamp, NtpTimestampError> {
        if rhs == 0 {
            return Err(NtpTimestampError::DivisonByZero);
        }
        let self_total = (self.seconds as u64) << 32 | (self.fractions as u64);
        let quotient = self_total / (rhs as u64);
        Ok(NtpTimestamp {
            seconds: (quotient >> 32) as u32,
            fractions: (quotient & 0xFFFFFFFF) as u32,
        })
    }
}

#[cfg(feature = "chrono")]
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_ntp_timestamp_from_datetime_utc() {
        // A known point in time (e.g., 2023-01-01 00:00:00 UTC)
        let datetime_utc = Utc.timestamp_opt(1672531200, 0).single().unwrap();
        let ntp_ts = NtpTimestamp::from(datetime_utc);

        // Expected seconds: 2023-01-01 00:00:00 Unix epoch (1672531200) + NTP_EPOCH_OFFSET
        let expected_seconds = 1672531200 + NTP_EPOCH_OFFSET as u32;
        assert_eq!(ntp_ts.seconds, expected_seconds);
        assert_eq!(ntp_ts.fractions, 0);

        // Test with a fractional second
        let datetime_frac = Utc.timestamp_opt(1672531200, 500_000_000).single().unwrap();
        let ntp_ts_frac = NtpTimestamp::from(datetime_frac);
        assert_eq!(ntp_ts_frac.seconds, expected_seconds);
        // 0.5 seconds should be close to 2^31 for fractions
        let expected_frac_for_half_sec = 1u64 << 31;
        assert!((ntp_ts_frac.fractions as i64 - expected_frac_for_half_sec as i64).abs() < 2); // Allow small error due to integer division
    }

    #[test]
    fn test_datetime_utc_from_ntp_timestamp() {
        // Test conversion from NtpTimestamp to DateTime<Utc>
        let ntp_ts = NtpTimestamp {
            seconds: 1672531200 + NTP_EPOCH_OFFSET as u32,
            fractions: 0,
        };
        let datetime_utc = DateTime::<Utc>::try_from(ntp_ts).unwrap();
        let expected_datetime = Utc.timestamp_opt(1672531200, 0).single().unwrap();
        assert_eq!(datetime_utc, expected_datetime);

        // Test with fractional seconds
        let ntp_ts_frac = NtpTimestamp {
            seconds: 1672531200 + NTP_EPOCH_OFFSET as u32,
            fractions: 1u32 << 31, // ~0.5 seconds
        };
        let datetime_frac = DateTime::<Utc>::try_from(ntp_ts_frac).expect("Invalid timestamp");
        let expected_datetime_frac = Utc.timestamp_opt(1672531200, 500_000_000).single().unwrap();
        // Allow some tolerance for floating point conversions affecting nanoseconds
        let diff_nanos = (datetime_frac.timestamp_nanos_opt().unwrap()
            - expected_datetime_frac.timestamp_nanos_opt().unwrap())
        .abs();
        assert!(diff_nanos <= 1_000_000); // Allow up to 1 millisecond difference
    }

    #[test]
    fn test_ntp_timestamp_roundtrip() {
        let original_datetime = Utc.timestamp_opt(1722337845, 123_456_789).single().unwrap();
        let ntp_ts = NtpTimestamp::from(original_datetime);
        let recovered_datetime = DateTime::<Utc>::try_from(ntp_ts).expect("Invalid timestamp");

        // Due to the conversion from nanoseconds to 2^32 fractions and back,
        // there might be a small loss of precision in nanoseconds.
        // We'll assert that they are very close, say within a microsecond.
        let diff = (original_datetime.timestamp_nanos_opt().unwrap()
            - recovered_datetime.timestamp_nanos_opt().unwrap())
        .abs();
        assert!(diff < 1_000, "Roundtrip precision error: {}ns", diff); // 1 microsecond tolerance
    }

    // Additional tests to cover edge cases
    #[test]
    fn test_ntp_timestamp_around_epoch() {
        let epoch_start = DateTime::<Utc>::from_timestamp(0, 0).unwrap();
        let ntp_ts = NtpTimestamp::from(epoch_start);
        assert_eq!(ntp_ts.seconds, NTP_EPOCH_OFFSET as u32);
        assert_eq!(ntp_ts.fractions, 0);

        let back_to_date = DateTime::<Utc>::try_from(ntp_ts).expect("Invalid timestamp");
        assert_eq!(back_to_date.timestamp(), 0);
    }

    #[test]
    fn test_ntp_timestamp_max_min_values() {
        // Test max NtpTimestamp to DateTime
        let max_ntp = NtpTimestamp {
            seconds: u32::MAX,
            fractions: u32::MAX,
        };
        let datetime_max = DateTime::<Utc>::try_from(max_ntp).expect("Invalid timestamp");
        assert!(datetime_max.timestamp() as u64 >= (u32::MAX as u64 - NTP_EPOCH_OFFSET));

        // Test min valid NtpTimestamp at offset
        let min_ntp = NtpTimestamp {
            seconds: NTP_EPOCH_OFFSET as u32,
            fractions: 0,
        };
        let datetime_min = DateTime::<Utc>::try_from(min_ntp).expect("Invalid timestamp");
        assert_eq!(datetime_min.timestamp(), 0);
    }

    #[test]
    fn test_ntp_timestamp_fraction_precision() {
        let nanosec_1 = 1;
        let datetime = Utc.timestamp_opt(1000, nanosec_1).single().unwrap();
        let ntp_ts = NtpTimestamp::from(datetime);
        let recovered = DateTime::<Utc>::try_from(ntp_ts).expect("Invalid timestamp");
        let diff = (datetime.timestamp_nanos_opt().unwrap()
            - recovered.timestamp_nanos_opt().unwrap())
        .abs();
        assert!(diff <= 1_000_000); // Allow up to 1 ms diff due to fraction precision
    }

    #[test]
    fn test_ntp_fractional_precision_and_rounding() {
        // Fraction just below boundary for rounding up
        let dt_before = Utc.timestamp_opt(1, 999_999_999).single().unwrap();
        let ntp_before = NtpTimestamp::from(dt_before);

        // Fraction just above boundary for rounding
        let dt_after = Utc.timestamp_opt(2, 0).single().unwrap();
        let ntp_after = NtpTimestamp::from(dt_after);

        // Fractions of ntp_before should be very close to the max fraction value (u32::MAX approx)
        assert!(
            ntp_before.fractions > u32::MAX - 10_000,
            "Fractions close to max"
        );

        // ntp_after fractions should be close to zero (start of next second)
        assert!(ntp_after.fractions < 10_000, "Fractions close to zero");

        // Rounding check: converting back to DateTime should respect seconds boundary
        let dt_converted_before = DateTime::<Utc>::try_from(ntp_before).expect("Invalid timestamp");
        let dt_converted_after = DateTime::<Utc>::try_from(ntp_after).expect("Invalid timestamp");

        assert_eq!(
            dt_converted_before.timestamp(),
            1,
            "Seconds should remain the same before rounding"
        );
        assert_eq!(
            dt_converted_after.timestamp(),
            2,
            "Seconds should remain the same after rounding"
        );
    }

    #[test]
    fn test_invalid_ntp_timestamp_conversions() {
        // Construct NtpTimestamp with seconds less than NTP_EPOCH_OFFSET must cause panic
        let invalid_ts = NtpTimestamp {
            seconds: (NTP_EPOCH_OFFSET - 10) as u32,
            fractions: 12345,
        };

        let invalid_conversion_result = DateTime::<Utc>::try_from(invalid_ts);

        assert!(invalid_conversion_result.is_err())
    }

    #[test]
    #[cfg(feature = "chrono")]
    fn test_ntp_timestamp_from_naive_date_and_time() {
        use chrono::NaiveDate;

        // Test with a known date and time
        let date = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let time = NaiveTime::from_hms_opt(0, 0, 0).unwrap();
        let ntp_ts = NtpTimestamp::from_naive_date_and_time(date, time);

        // Convert back to DateTime<Utc> to verify
        let datetime_utc = DateTime::<Utc>::try_from(ntp_ts).unwrap();
        let expected_datetime = Utc.timestamp_opt(1672531200, 0).single().unwrap();
        assert_eq!(datetime_utc, expected_datetime);

        // Test with a date and time that includes fractional seconds
        let date2 = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let time2 = NaiveTime::from_hms_nano_opt(0, 0, 0, 500_000_000).unwrap();
        let ntp_ts2 = NtpTimestamp::from_naive_date_and_time(date2, time2);

        // 0.5 seconds should be close to 2^31 for fractions
        let expected_frac_for_half_sec = 1u64 << 31;
        assert!((ntp_ts2.fractions as i64 - expected_frac_for_half_sec as i64).abs() < 2);
    }

    #[test]
    fn test_ntp_timestamp_add() {
        let ts1 = NtpTimestamp {
            seconds: 1,
            fractions: 0,
        };
        let ts2 = NtpTimestamp {
            seconds: 2,
            fractions: 0,
        };
        let expected = NtpTimestamp {
            seconds: 3,
            fractions: 0,
        };
        assert_eq!(ts1 + ts2, expected);

        // Test with fractions
        let ts3 = NtpTimestamp {
            seconds: 0,
            fractions: 1 << 31,
        }; // 0.5 seconds
        let ts4 = NtpTimestamp {
            seconds: 0,
            fractions: 1 << 31,
        }; // 0.5 seconds
        let expected_frac = NtpTimestamp {
            seconds: 1,
            fractions: 0,
        };
        assert_eq!(ts3 + ts4, expected_frac);

        // Test with overflow in fractions carrying over to seconds
        let ts5 = NtpTimestamp {
            seconds: 1,
            fractions: u32::MAX,
        };
        let ts6 = NtpTimestamp {
            seconds: 0,
            fractions: 1,
        };
        let expected_overflow = NtpTimestamp {
            seconds: 2,
            fractions: 0,
        };
        assert_eq!(ts5 + ts6, expected_overflow);

        // Test with large numbers to ensure u64 handling
        let ts7 = NtpTimestamp {
            seconds: u32::MAX - 1,
            fractions: u32::MAX - 1,
        };
        let ts8 = NtpTimestamp {
            seconds: 1,
            fractions: 1,
        };
        let expected_large = NtpTimestamp {
            seconds: u32::MAX,
            fractions: u32::MAX,
        };
        assert_eq!(ts7 + ts8, expected_large);
    }

    #[test]
    fn test_ntp_timestamp_sub() {
        let ts1 = NtpTimestamp {
            seconds: 3,
            fractions: 0,
        };
        let ts2 = NtpTimestamp {
            seconds: 1,
            fractions: 0,
        };
        let expected = NtpTimestamp {
            seconds: 2,
            fractions: 0,
        };
        assert_eq!(ts1 - ts2, expected);

        // Test with fractions
        let ts3 = NtpTimestamp {
            seconds: 1,
            fractions: 0,
        };
        let ts4 = NtpTimestamp {
            seconds: 0,
            fractions: 1 << 31,
        };
        let expected_frac = NtpTimestamp {
            seconds: 0,
            fractions: 1 << 31,
        };
        assert_eq!(ts3 - ts4, expected_frac);

        // Test with underflow in seconds carrying over from fractions
        let ts5 = NtpTimestamp {
            seconds: 2,
            fractions: 0,
        };
        let ts6 = NtpTimestamp {
            seconds: 0,
            fractions: 1,
        };
        let expected_underflow = NtpTimestamp {
            seconds: 1,
            fractions: u32::MAX,
        };
        assert_eq!(ts5 - ts6, expected_underflow,);

        // Test with large numbers to ensure u64 handling and wrapping_sub
        let ts7 = NtpTimestamp {
            seconds: 0,
            fractions: 0,
        };
        let ts8 = NtpTimestamp {
            seconds: 1,
            fractions: 1,
        };
        let expected_large = NtpTimestamp {
            seconds: u32::MAX - 1,
            fractions: u32::MAX,
        };
        assert_eq!(ts7 - ts8, expected_large);
    }

    #[test]
    fn test_ntp_timestamp_checked_div() {
        let ts = NtpTimestamp {
            seconds: 10,
            fractions: 0,
        };
        let expected = NtpTimestamp {
            seconds: 5,
            fractions: 0,
        };
        assert_eq!(ts.checked_div(2).unwrap(), expected);

        // Test with fractions
        let ts_frac = NtpTimestamp {
            seconds: 1,
            fractions: 0,
        };
        let expected_frac = NtpTimestamp {
            seconds: 0,
            fractions: 1 << 31,
        };
        assert_eq!(ts_frac.checked_div(2).unwrap(), expected_frac);

        // Test division by zero
        let ts_zero = NtpTimestamp {
            seconds: 10,
            fractions: 0,
        };
        assert!(ts_zero.checked_div(0).is_err());

        // Test with a timestamp that results in fractional seconds after division
        let ts_complex = NtpTimestamp {
            seconds: 0,
            fractions: (1 << 31) + (1 << 30),
        }; // 0.75 seconds
        let expected_complex = NtpTimestamp {
            seconds: 0,
            fractions: (1 << 30) + (1 << 29),
        }; // 0.375 seconds
        assert_eq!(ts_complex.checked_div(2).unwrap(), expected_complex);

        let ts_large = NtpTimestamp {
            seconds: u32::MAX,
            fractions: u32::MAX,
        };
        let expected_large_div = NtpTimestamp {
            seconds: u32::MAX / 2,
            fractions: u32::MAX,
        };
        assert_eq!(ts_large.checked_div(2).unwrap(), expected_large_div);
    }
}
