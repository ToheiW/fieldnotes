use time::format_description::well_known::Rfc3339;
use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use crate::error::CoreError;

pub fn now_utc_rfc3339() -> Result<String, CoreError> {
    let dt = OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
    dt.format(&Rfc3339)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))
}

/// Normalizes an RFC 3339 timestamp to whole-second UTC (`YYYY-MM-DDTHH:MM:SSZ`)
/// so SQLite string comparisons match chronological order.
pub fn normalize_utc_rfc3339(raw: &str) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    let parsed = OffsetDateTime::parse(trimmed, &Rfc3339).map_err(|err| {
        CoreError::Validation(format!("invalid RFC 3339 timestamp '{trimmed}': {err}"))
    })?;
    let utc = parsed
        .to_offset(UtcOffset::UTC)
        .replace_nanosecond(0)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
    utc.format(&Rfc3339)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))
}

/// Parses either a full RFC 3339 timestamp or a `YYYY-MM-DD` date bound into UTC RFC 3339.
/// When `end_of_day` is true, plain dates expand to `23:59:59Z`; otherwise `00:00:00Z`.
pub fn normalize_date_or_timestamp(raw: &str, end_of_day: bool) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    if trimmed.len() == 10 && trimmed.as_bytes()[4] == b'-' && trimmed.as_bytes()[7] == b'-' {
        let year = trimmed[0..4]
            .parse::<i32>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let month_num = trimmed[5..7]
            .parse::<u8>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let day = trimmed[8..10]
            .parse::<u8>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let month = Month::try_from(month_num)
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let date = Date::from_calendar_date(year, month, day)
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let time = if end_of_day {
            Time::from_hms(23, 59, 59)
        } else {
            Time::from_hms(0, 0, 0)
        }
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
        let dt = PrimitiveDateTime::new(date, time).assume_utc();
        return dt
            .format(&Rfc3339)
            .map_err(|err| CoreError::TimeFormat(err.to_string()));
    }
    normalize_utc_rfc3339(trimmed)
}
