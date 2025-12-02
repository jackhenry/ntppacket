use thiserror::Error;

#[derive(Error, Debug)]
pub enum NtpTimestampError {
    #[error(
        "NtpTimestamp cannot be converted to unix time because it is before 00:00:00 UTC Jan 1st, 1970"
    )]
    ConversionBeforeUnixEpoch,
    #[error("Attempted to divide NTP Timestamp by zero")]
    DivisonByZero,
}
