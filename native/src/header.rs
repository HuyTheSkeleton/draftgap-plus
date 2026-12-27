use super::{Data, DraftWindow};
use chrono::{DateTime, Datelike, NaiveDateTime, TimeZone};

fn public_patch(version: &str) -> String {
    let mut parts = version.split('.');
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let major = parts.next().unwrap_or_default();
    let minor = parts.next().unwrap_or_default();
    if !digits(major)
        || !digits(minor)
        || parts.next().is_some_and(|s| !digits(s))
        || parts.next().is_some()
    {
        return version.to_owned();
    }
    let major = major.trim_start_matches('0');
    match major.parse::<u32>() {
        Ok(n @ 15..=24) => format!("{}.{minor}", n + 10),
        _ if major.is_empty() => format!("0.{minor}"),
        _ => format!("{major}.{minor}"),
    }
}

pub(super) fn patch_label(version: &str, cached: bool) -> String {
    let suffix = if cached { " · cached" } else { "" };
    format!("Patch {}{suffix}", public_patch(version))
}

// date-fns formatDistance uses rounded local minutes, then full calendar months
// to choose between "about", "over" and "almost" for year-sized distances.
fn distance(start: NaiveDateTime, end: NaiveDateTime) -> String {
    const DAY: i64 = 1440;
    const MONTH: i64 = 30 * DAY;
    let minutes = ((end - start).num_seconds() + 30).div_euclid(60);
    match minutes {
        0 => "less than a minute".into(),
        1 => "1 minute".into(),
        ..=44 => format!("{minutes} minutes"),
        45..=89 => "about 1 hour".into(),
        90..=1439 => format!("about {} hours", (minutes + 30) / 60),
        1440..=2519 => "1 day".into(),
        2520..=43199 => format!("{} days", (minutes + DAY / 2) / DAY),
        43200..=64799 => "about 1 month".into(),
        64800..=86399 => "about 2 months".into(),
        _ => {
            let mut months =
                (end.year() - start.year()) * 12 + end.month() as i32 - start.month() as i32;
            // date-fns counts late February as a complete month even for a 31st start.
            if !(end.month() == 2 && end.day() >= 28)
                && (end.day(), end.time()) < (start.day(), start.time())
            {
                months -= 1;
            }
            if months < 12 {
                return format!("{} months", (minutes + MONTH / 2) / MONTH);
            }
            let years = months / 12;
            let plural = if years == 1 { "" } else { "s" };
            match months % 12 {
                0..=2 => format!("about {years} year{plural}"),
                3..=8 => format!("over {years} year{plural}"),
                _ => format!("almost {} years", years + 1),
            }
        }
    }
}

fn updated_label<T: TimeZone>(date: Option<&str>, now: DateTime<T>) -> String {
    let Some(date) = date.and_then(|s| DateTime::parse_from_rfc3339(s).ok()) else {
        return String::new();
    };
    let date = date.with_timezone(&now.timezone());
    if date > now {
        format!(
            "Last updated in {}",
            distance(now.naive_local(), date.naive_local())
        )
    } else {
        format!(
            "Last updated {} ago",
            distance(date.naive_local(), now.naive_local())
        )
    }
}

pub(super) fn refresh<T: TimeZone>(w: &DraftWindow, data: &Data, now: DateTime<T>) {
    let label = updated_label(data.current.date.as_deref(), now);
    if w.get_updated().as_str() != label {
        w.set_updated(label.into());
    }
}

#[cfg(test)]
pub(super) fn capture_time() -> DateTime<chrono::Utc> {
    "2026-12-27T15:17:05.310Z".parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn public_seasons_keep_minor_and_cached_marker() {
        assert_eq!(patch_label("16.24.1", true), "Patch 26.24 · cached");
        assert_eq!(patch_label("15.01", false), "Patch 25.01");
        assert_eq!(public_patch("014.9.2"), "14.9");
        assert_eq!(public_patch("24.3"), "34.3");
        assert_eq!(public_patch("25.3.0"), "25.3");
        for raw in ["", "16", "16.", "16.2.", "16.2.1.0", "16.2-beta", "+16.3"] {
            assert_eq!(public_patch(raw), raw);
        }
    }

    #[test]
    fn capture_and_missing_dates() {
        for date in ["2026-12-26T17:17:05.310Z", "2026-12-26T12:17:05.310-05:00"] {
            assert_eq!(
                updated_label(Some(date), capture_time()),
                "Last updated about 22 hours ago"
            );
        }
        for date in [None, Some(""), Some("invalid")] {
            assert_eq!(updated_label(date, capture_time()), "");
        }
    }

    #[test]
    fn refresh_rounds_before_switching_units() {
        let date = capture_time().to_rfc3339();
        for (seconds, expected) in [
            (-60, "in 1 minute"),
            (0, "less than a minute ago"),
            (29, "less than a minute ago"),
            (30, "1 minute ago"),
            (2669, "44 minutes ago"),
            (2670, "about 1 hour ago"),
            (5370, "about 2 hours ago"),
            (86369, "about 24 hours ago"),
            (86370, "1 day ago"),
            (42 * 3600, "2 days ago"),
            (30 * 86400, "about 1 month ago"),
            (45 * 86400, "about 2 months ago"),
            (60 * 86400, "2 months ago"),
        ] {
            let now = capture_time() + Duration::seconds(seconds);
            assert_eq!(
                updated_label(Some(&date), now),
                format!("Last updated {expected}")
            );
        }
    }

    #[test]
    fn calendar_months_determine_year_wording() {
        for (date, expected) in [
            ("2025-12-28T00:00:00Z", "12 months"),
            ("2025-12-27T00:00:00Z", "about 1 year"),
            ("2025-09-27T00:00:00Z", "over 1 year"),
            ("2025-03-27T00:00:00Z", "almost 2 years"),
        ] {
            assert_eq!(
                updated_label(Some(date), capture_time()),
                format!("Last updated {expected} ago")
            );
        }
    }
}
