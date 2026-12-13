//! Short, human-readable ages for persisted timestamps.

use time::{OffsetDateTime, format_description::well_known::Rfc3339};

/// Describes how long ago an RFC 3339 timestamp was, relative to now.
pub fn since(timestamp: &str) -> Option<String> {
    let then = OffsetDateTime::parse(timestamp, &Rfc3339).ok()?;
    Some(between(then, OffsetDateTime::now_utc()))
}

/// Uses the relative age when the timestamp parses, otherwise the original text.
pub fn describe_or_raw(timestamp: &str) -> String {
    since(timestamp).unwrap_or_else(|| timestamp.to_owned())
}

fn between(then: OffsetDateTime, now: OffsetDateTime) -> String {
    let seconds = (now - then).whole_seconds().max(0);
    if seconds < 60 {
        return "just now".to_owned();
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return ago(minutes, "minute");
    }
    let hours = minutes / 60;
    if hours < 24 {
        return ago(hours, "hour");
    }
    let days = hours / 24;
    if days < 7 {
        return ago(days, "day");
    }
    if days < 30 {
        return ago(days / 7, "week");
    }
    if days < 365 {
        return ago(days / 30, "month");
    }
    ago(days / 365, "year")
}

fn ago(value: i64, unit: &str) -> String {
    if value == 1 {
        format!("1 {unit} ago")
    } else {
        format!("{value} {unit}s ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(value: &str) -> OffsetDateTime {
        OffsetDateTime::parse(value, &Rfc3339).expect("test timestamp")
    }

    #[test]
    fn formats_short_relative_ages() {
        let now = moment("2026-12-13T12:00:00Z");
        let cases = [
            ("2026-12-13T12:00:00Z", "just now"),
            ("2026-12-13T11:59:30Z", "just now"),
            ("2026-12-13T11:59:00Z", "1 minute ago"),
            ("2026-12-13T11:58:00Z", "2 minutes ago"),
            ("2026-12-13T11:00:00Z", "1 hour ago"),
            ("2026-12-13T10:00:00Z", "2 hours ago"),
            ("2026-12-12T12:00:00Z", "1 day ago"),
            ("2026-12-11T12:00:00Z", "2 days ago"),
            ("2026-12-05T12:00:00Z", "1 week ago"),
            ("2026-11-13T12:00:00Z", "1 month ago"),
            ("2025-12-13T12:00:00Z", "1 year ago"),
        ];
        for (timestamp, expected) in cases {
            assert_eq!(between(moment(timestamp), now), expected, "{timestamp}");
        }
    }

    #[test]
    fn future_and_invalid_timestamps_stay_readable() {
        let now = moment("2026-12-13T12:00:00Z");
        assert_eq!(between(moment("2026-12-13T12:00:05Z"), now), "just now");
        assert!(since("Today").is_none());
        assert_eq!(describe_or_raw("Today"), "Today");
    }
}
