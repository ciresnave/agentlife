// SPDX-License-Identifier: MIT OR Apache-2.0

//! `Timestamp`: the one instant type of this workspace, replacing `chrono::DateTime<Utc>`
//! (RUSTSEC-2026-0543: chrono is unmaintained). A newtype over `jiff::Timestamp`, so a
//! consumer never names the backing crate and a later swap stays inside this file.
//!
//! Serde is RFC 3339, the format chrono wrote, so every state file already on disk reads
//! back unchanged. It is written the way chrono wrote it too: 0, 3, 6 or 9 fractional digits
//! (never a trimmed `.4495917`), because the soft-stop MAC signs the re-serialised spec, so the
//! text of a stamp is part of a signature that an older build must still verify.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// An instant on the UTC timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(jiff::Timestamp);

impl Serialize for Timestamp {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_rfc3339_chrono_digits())
    }
}

impl Timestamp {
    /// The current instant.
    #[must_use]
    pub fn now() -> Self {
        Self(jiff::Timestamp::now())
    }

    /// The instant `secs` whole seconds after the Unix epoch (negative: before it).
    /// `None` when out of range.
    #[must_use]
    pub fn from_unix_secs(secs: i64) -> Option<Self> {
        jiff::Timestamp::from_second(secs).ok().map(Self)
    }

    /// The instant `secs` seconds and `nanos` nanoseconds after the Unix epoch. `None` when out of range.
    #[must_use]
    pub fn from_unix(secs: i64, nanos: i32) -> Option<Self> {
        jiff::Timestamp::new(secs, nanos).ok().map(Self)
    }

    /// The nanoseconds past the whole second (see [`Timestamp::unix_secs`]).
    #[must_use]
    pub fn subsec_nanos(self) -> i32 {
        self.0.subsec_nanosecond()
    }

    /// Whole seconds since the Unix epoch, rounded toward zero for a fractional instant.
    #[must_use]
    pub fn unix_secs(self) -> i64 {
        self.0.as_second()
    }

    /// `self - earlier` in whole seconds, negative when `earlier` is later.
    #[must_use]
    pub fn secs_since(self, earlier: Self) -> i64 {
        self.0.as_second().saturating_sub(earlier.0.as_second())
    }

    /// `self` moved `secs` seconds later (negative: earlier); saturates at the range ends.
    #[must_use]
    pub fn plus_secs(self, secs: i64) -> Self {
        let s = self.0.as_second().saturating_add(secs);
        jiff::Timestamp::from_second(s).map_or(self, Self)
    }

    /// The instant of a UTC calendar date and time. `None` for an impossible date or time.
    #[must_use]
    pub fn from_utc(
        year: i16,
        month: i8,
        day: i8,
        hour: i8,
        minute: i8,
        second: i8,
    ) -> Option<Self> {
        let dt = jiff::civil::DateTime::new(year, month, day, hour, minute, second, 0).ok()?;
        jiff::tz::Offset::UTC.to_timestamp(dt).ok().map(Self)
    }

    /// Microseconds since the Unix epoch (floor).
    #[must_use]
    pub fn unix_micros(self) -> i64 {
        self.0.as_microsecond()
    }

    /// The instant `micros` microseconds after the Unix epoch (negative: before it). `None` when out of range.
    #[must_use]
    pub fn from_unix_micros(micros: i64) -> Option<Self> {
        jiff::Timestamp::from_microsecond(micros).ok().map(Self)
    }

    /// Milliseconds since the Unix epoch (floor, as chrono's `timestamp_millis`).
    #[must_use]
    pub fn unix_millis(self) -> i64 {
        self.0.as_millisecond()
    }

    /// `strftime`-style text of this instant in UTC, e.g. `%Y-%m-%dT%H:%MZ`.
    #[must_use]
    pub fn format(self, fmt: &str) -> String {
        self.0.strftime(fmt).to_string()
    }

    /// How long after `earlier` this instant is, to the nanosecond; zero when `earlier` is not earlier.
    #[must_use]
    pub fn duration_since(self, earlier: Self) -> std::time::Duration {
        let nanos = self
            .0
            .as_nanosecond()
            .saturating_sub(earlier.0.as_nanosecond())
            .max(0);
        // The difference of two in-range instants is far below `u64::MAX` seconds.
        std::time::Duration::new(
            u64::try_from(nanos / 1_000_000_000).unwrap_or(u64::MAX),
            u32::try_from(nanos % 1_000_000_000).unwrap_or(0),
        )
    }

    /// `self` moved `d` later; saturates at the range end.
    #[must_use]
    pub fn plus_duration(self, d: std::time::Duration) -> Self {
        let nanos = self
            .0
            .as_nanosecond()
            .saturating_add(i128::try_from(d.as_nanos()).unwrap_or(i128::MAX));
        jiff::Timestamp::from_nanosecond(nanos).map_or(self, Self)
    }

    /// RFC 3339 in UTC, e.g. `2026-10-30T23:00:00Z`. Trailing zeros of a fraction are trimmed
    /// (`.4495917Z`); serde uses [`Timestamp::to_rfc3339_chrono_digits`] instead.
    #[must_use]
    pub fn to_rfc3339(self) -> String {
        self.0.to_string()
    }

    /// RFC 3339 in UTC with the fraction as chrono wrote it: none for a whole second, else exactly
    /// 3, 6 or 9 digits (the shortest of those that holds it). This is what serde writes.
    #[must_use]
    pub fn to_rfc3339_chrono_digits(self) -> String {
        let n = self.0.subsec_nanosecond();
        if n <= 0 {
            // A whole second; a fractional instant before the epoch has no chrono-era file to match.
            return self.0.to_string();
        }
        let whole = jiff::Timestamp::from_second(self.0.as_second()).unwrap_or(self.0);
        let whole = whole.to_string();
        let base = whole.trim_end_matches('Z');
        let digits = if n % 1_000_000 == 0 {
            format!("{:03}", n / 1_000_000)
        } else if n % 1_000 == 0 {
            format!("{:06}", n / 1_000)
        } else {
            format!("{n:09}")
        };
        format!("{base}.{digits}Z")
    }
}

impl From<std::time::SystemTime> for Timestamp {
    fn from(t: std::time::SystemTime) -> Self {
        Self(jiff::Timestamp::try_from(t).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
    }
}

impl From<Timestamp> for std::time::SystemTime {
    fn from(t: Timestamp) -> Self {
        Self::try_from(t.0).unwrap_or(Self::UNIX_EPOCH)
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl FromStr for Timestamp {
    type Err = jiff::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

/// A calendar day with no time of day, serialised `YYYY-MM-DD` (what `chrono::NaiveDate` wrote).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Date(jiff::civil::Date);

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl FromStr for Date {
    type Err = jiff::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn serde_writes_the_fraction_the_way_chrono_did() {
        // chrono (0.30.x) wrote 0, 3, 6 or 9 digits; the soft-stop MAC signs this text.
        for (from, back) in [
            ("2026-11-29T09:55:29Z", "2026-11-29T09:55:29Z"),
            ("2026-11-29T09:55:29.5Z", "2026-11-29T09:55:29.500Z"),
            ("2026-11-29T09:55:29.123Z", "2026-11-29T09:55:29.123Z"),
            ("2026-11-29T09:55:29.1234Z", "2026-11-29T09:55:29.123400Z"),
            (
                "2026-11-29T09:55:29.1138122Z",
                "2026-11-29T09:55:29.113812200Z",
            ),
            (
                "2026-11-29T09:55:29.123456789Z",
                "2026-11-29T09:55:29.123456789Z",
            ),
            (
                "2026-11-29T09:55:29.000000001Z",
                "2026-11-29T09:55:29.000000001Z",
            ),
            ("2026-11-29T11:55:29.25+02:00", "2026-11-29T09:55:29.250Z"),
        ] {
            let t: Timestamp = serde_json::from_str(&format!("\"{from}\"")).unwrap();
            assert_eq!(
                serde_json::to_string(&t).unwrap(),
                format!("\"{back}\""),
                "{from}"
            );
            let again: Timestamp =
                serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
            assert_eq!(again, t, "{from}: the instant survives");
        }
    }

    use super::*;

    #[test]
    fn format_and_millis_match_what_chrono_printed() {
        let t: Timestamp = "2026-10-30T23:04:05.678Z".parse().unwrap();
        assert_eq!(t.format("%Y-%m-%dT%H:%MZ"), "2026-10-30T23:04Z");
        assert_eq!(t.format("%Y-%m-%dT%H:%M:%SZ"), "2026-10-30T23:04:05Z");
        assert_eq!(t.format("%Y%m%dT%H%M%SZ"), "20261030T230405Z");
        assert_eq!(t.format("%Y-%m-%d"), "2026-10-30");
        assert_eq!(t.unix_millis(), 1_793_401_445_678);
        let neg = Timestamp::from_unix(-1, 500_000_000).unwrap();
        assert_eq!(neg.unix_millis(), -500);
    }

    #[test]
    fn from_utc_builds_a_calendar_instant_and_refuses_an_impossible_one() {
        let t = Timestamp::from_utc(2026, 10, 30, 23, 0, 0).unwrap();
        assert_eq!(t.unix_secs(), 1_793_401_200);
        assert_eq!(t.to_rfc3339(), "2026-10-30T23:00:00Z");
        assert!(Timestamp::from_utc(2026, 2, 30, 0, 0, 0).is_none());
        assert!(Timestamp::from_utc(2026, 10, 30, 24, 0, 0).is_none());
    }

    #[test]
    fn micros_and_system_time_round_trip() {
        let t = Timestamp::from_unix_micros(1_790_000_000_123_456).unwrap();
        assert_eq!(t.unix_micros(), 1_790_000_000_123_456);
        assert_eq!(t.subsec_nanos(), 123_456_000);
        let back = Timestamp::from(std::time::SystemTime::from(t));
        assert_eq!(back, t);
        assert_eq!(Timestamp::from_unix_micros(-1).unwrap().unix_micros(), -1);
    }

    #[test]
    fn a_date_reads_and_writes_yyyy_mm_dd_and_refuses_an_impossible_day() {
        let d: Date = serde_json::from_str("\"2026-09-18\"").unwrap();
        assert_eq!(d.to_string(), "2026-09-18");
        assert_eq!(serde_json::to_string(&d).unwrap(), "\"2026-09-18\"");
        assert!(serde_json::from_str::<Date>("\"2026-02-30\"").is_err());
        assert!(serde_json::from_str::<Date>("\"2026-09-18T00:00:00Z\"").is_err());
        assert!(serde_json::from_str::<Date>("\"yesterday\"").is_err());
    }

    #[test]
    fn durations_keep_the_sub_second_part_and_never_go_negative() {
        let a: Timestamp = "2026-10-30T23:00:00.250Z".parse().unwrap();
        let b: Timestamp = "2026-10-30T23:00:02.750Z".parse().unwrap();
        assert_eq!(b.duration_since(a), std::time::Duration::from_millis(2_500));
        assert_eq!(a.duration_since(b), std::time::Duration::ZERO);
        assert_eq!(a.plus_duration(std::time::Duration::from_millis(2_500)), b);
        assert_eq!(a.plus_duration(std::time::Duration::ZERO), a);
    }

    #[test]
    fn reads_what_chrono_wrote() {
        // chrono's serde output: nanosecond digits, `Z`.
        let t: Timestamp = serde_json::from_str("\"2026-10-30T23:00:00.123456789Z\"").unwrap();
        assert_eq!(t.unix_secs(), 1_793_401_200);
        // and an offset form, which chrono also accepted.
        let u: Timestamp = serde_json::from_str("\"2026-10-31T01:00:00+02:00\"").unwrap();
        assert_eq!(u.unix_secs(), 1_793_401_200);
    }

    #[test]
    fn writes_rfc3339_z() {
        let t = Timestamp::from_unix_secs(1_793_401_200).unwrap();
        assert_eq!(
            serde_json::to_string(&t).unwrap(),
            "\"2026-10-30T23:00:00Z\""
        );
        assert_eq!(t.to_rfc3339(), "2026-10-30T23:00:00Z");
    }

    #[test]
    fn arithmetic_and_order() {
        let a = Timestamp::from_unix_secs(1_000).unwrap();
        let b = a.plus_secs(90);
        assert_eq!(b.secs_since(a), 90);
        assert_eq!(a.secs_since(b), -90);
        assert!(b > a);
        assert_eq!(a.plus_secs(-1_000).unix_secs(), 0);
    }

    #[test]
    fn rejects_garbage() {
        assert!(serde_json::from_str::<Timestamp>("\"not a time\"").is_err());
        assert!(serde_json::from_str::<Timestamp>("12").is_err());
    }
}
