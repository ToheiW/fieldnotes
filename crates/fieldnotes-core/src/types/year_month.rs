use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::Month;

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    /// Compile-time valid fallback month used only if system clock conversion fails.
    pub const FALLBACK: Self = Self {
        year: 2026,
        month: 1,
    };

    pub fn new(year: u16, month: u8) -> Result<Self, CoreError> {
        if !(1..=12).contains(&month) || !(1900..=9999).contains(&year) {
            return Err(CoreError::InvalidYearMonth(format!("{year:04}-{month:02}")));
        }
        Ok(Self { year, month })
    }

    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        if self.month == 1 {
            Self {
                year: self.year.saturating_sub(1),
                month: 12,
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
            }
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        if self.month == 12 {
            Self {
                year: self.year.saturating_add(1),
                month: 1,
            }
        } else {
            Self {
                year: self.year,
                month: self.month + 1,
            }
        }
    }

    #[must_use]
    pub fn display_label(self) -> String {
        let month_name = match self.month {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            12 => "Dec",
            _ => "???",
        };
        format!("{month_name} {}", self.year)
    }

    /// Returns the inclusive UTC RFC 3339 start timestamp for the last `days` calendar
    /// days of this month (used as the fallback late-month rollover tail window).
    #[must_use]
    pub fn tail_window_start_utc(self, days: u8) -> String {
        let month_enum = Month::try_from(self.month).unwrap_or(Month::January);
        let days_in_month = time::util::days_in_month(month_enum, i32::from(self.year));
        let span = days.clamp(1, days_in_month);
        let start_day = days_in_month - span + 1;
        format!(
            "{:04}-{:02}-{:02}T00:00:00Z",
            self.year, self.month, start_day
        )
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

impl FromStr for YearMonth {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        if bytes.len() != 7 || bytes[4] != b'-' {
            return Err(CoreError::InvalidYearMonth(s.to_owned()));
        }
        let year = s[0..4]
            .parse::<u16>()
            .map_err(|_| CoreError::InvalidYearMonth(s.to_owned()))?;
        let month = s[5..7]
            .parse::<u8>()
            .map_err(|_| CoreError::InvalidYearMonth(s.to_owned()))?;
        Self::new(year, month)
    }
}

impl Serialize for YearMonth {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for YearMonth {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse::<Self>().map_err(serde::de::Error::custom)
    }
}
