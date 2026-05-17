// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Shared primitives used across multiple endpoints.

use jiff::Timestamp;
use serde::Deserialize;
use serde::Serialize;
use serde::de::Deserializer;
use std::fmt;

/// Accept either an integer or a numeric float (e.g. `100.0`) and coerce to i64.
/// The gateway sometimes serializes ints as floats; this lets us decode safely.
pub fn deserialize_i64_lenient<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    value_to_i64(&v).ok_or_else(|| serde::de::Error::custom(format!("not an int: {v}")))
}

pub fn deserialize_opt_i64_lenient<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<i64>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(v.and_then(|v| value_to_i64(&v)))
}

pub fn deserialize_opt_i32_lenient<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<i32>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(v.and_then(|v| value_to_i64(&v).map(|x| x as i32)))
}

pub fn deserialize_opt_f64_lenient<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<f64>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(v.and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.parse().ok(),
        _ => None,
    }))
}

fn value_to_i64(v: &serde_json::Value) -> Option<i64> {
    match v {
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if let Some(u) = n.as_u64() {
                Some(u as i64)
            } else {
                n.as_f64().map(|f| f as i64)
            }
        }
        serde_json::Value::String(s) => s.parse().ok(),
        serde_json::Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// Reading progress, in percent. Wire format is an integer 0..=100 where
/// `1` means "1%" (NOT "100%"). The Display impl always appends `%`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ProgressPct(pub u8);

impl<'de> Deserialize<'de> for ProgressPct {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = deserialize_i64_lenient(d)?;
        let clamped = raw.clamp(0, 100) as u8;
        Ok(ProgressPct(clamped))
    }
}

impl fmt::Display for ProgressPct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}%", self.0)
    }
}

/// A duration in seconds (the gateway always returns seconds for read times).
/// Provides a friendly `human` format like "2h15m" or "45m".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct DurationSecs(pub u64);

impl<'de> Deserialize<'de> for DurationSecs {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = deserialize_i64_lenient(d)?;
        Ok(DurationSecs(v.max(0) as u64))
    }
}

impl DurationSecs {
    pub fn human(&self) -> String {
        let total = self.0;
        if total == 0 {
            return "0s".to_string();
        }
        let h = total / 3600;
        let m = (total % 3600) / 60;
        let s = total % 60;
        match (h, m, s) {
            (0, 0, _) => format!("{s}s"),
            (0, _, 0) => format!("{m}m"),
            (0, _, _) => format!("{m}m{s}s"),
            (_, 0, 0) => format!("{h}h"),
            (_, _, 0) => format!("{h}h{m}m"),
            (_, _, _) => format!("{h}h{m}m{s}s"),
        }
    }
}

impl fmt::Display for DurationSecs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.human())
    }
}

/// Star rating from a public review. Wire value is one of 0,20,40,60,80,100.
/// We expose a `stars()` accessor returning 0..=5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StarRating(pub i32);

impl<'de> Deserialize<'de> for StarRating {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(StarRating(deserialize_i64_lenient(d)? as i32))
    }
}

impl StarRating {
    pub fn stars(self) -> u8 {
        match self.0 {
            v if v >= 100 => 5,
            v if v >= 80 => 4,
            v if v >= 60 => 3,
            v if v >= 40 => 2,
            v if v >= 20 => 1,
            _ => 0,
        }
    }
}

/// A book rating expressed as `0..=100` (newRating). Helper to render as `9.3 / 10`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
pub struct BookRating(pub f64);

impl<'de> Deserialize<'de> for BookRating {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        let f = match v {
            serde_json::Value::Number(n) => n.as_f64().unwrap_or_default(),
            serde_json::Value::String(s) => s.parse().unwrap_or_default(),
            _ => 0.0,
        };
        Ok(BookRating(f))
    }
}

impl BookRating {
    pub fn out_of_10(self) -> f64 {
        self.0 / 10.0
    }
}

/// Unix timestamp helper — keeps the raw int and provides ISO 8601 rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub struct UnixTs(pub i64);

impl<'de> Deserialize<'de> for UnixTs {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(UnixTs(deserialize_i64_lenient(d)?))
    }
}

impl UnixTs {
    pub fn date(self) -> Option<jiff::civil::Date> {
        Timestamp::from_second(self.0)
            .ok()
            .map(|t| t.to_zoned(jiff::tz::TimeZone::system()).datetime().date())
    }

    pub fn iso(self) -> String {
        match self.date() {
            Some(d) => d.to_string(),
            None => self.0.to_string(),
        }
    }
}

impl fmt::Display for UnixTs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.iso())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn progress_display_appends_percent() {
        assert_eq!(ProgressPct(1).to_string(), "1%");
        assert_eq!(ProgressPct(100).to_string(), "100%");
    }

    #[test]
    fn progress_clamps_out_of_range() {
        let v: ProgressPct = serde_json::from_str("105").unwrap();
        assert_eq!(v, ProgressPct(100));
        let v: ProgressPct = serde_json::from_str("-3").unwrap();
        assert_eq!(v, ProgressPct(0));
    }

    #[test]
    fn duration_human() {
        assert_eq!(DurationSecs(0).human(), "0s");
        assert_eq!(DurationSecs(45).human(), "45s");
        assert_eq!(DurationSecs(60).human(), "1m");
        assert_eq!(DurationSecs(125).human(), "2m5s");
        assert_eq!(DurationSecs(3600).human(), "1h");
        assert_eq!(DurationSecs(3700).human(), "1h1m40s");
        assert_eq!(DurationSecs(7320).human(), "2h2m");
    }

    #[test]
    fn star_rating_buckets() {
        assert_eq!(StarRating(0).stars(), 0);
        assert_eq!(StarRating(20).stars(), 1);
        assert_eq!(StarRating(80).stars(), 4);
        assert_eq!(StarRating(100).stars(), 5);
    }

    #[test]
    fn book_rating_out_of_10() {
        assert!((BookRating(93.0).out_of_10() - 9.3).abs() < 1e-9);
    }

    #[test]
    fn unix_ts_iso_format() {
        let ts = UnixTs(1_700_000_000);
        let s = ts.iso();
        // 2023-11-14 in UTC. Don't assert exact date because of TZ; just ensure
        // it's an ISO date and not the raw integer.
        assert!(s.len() >= 8, "got {s}");
        assert!(!s.contains('1') || s.contains('-'), "got {s}");
    }
}
