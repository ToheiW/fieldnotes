use fieldnotes_core::{Observation, ObservationId, StudentId};
use time::format_description::well_known::Rfc3339;
use time::{Date, Month, OffsetDateTime, UtcOffset};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DailyLogSection {
    #[default]
    AllObservations,
    Unsorted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyLogDateGroup {
    pub date: Date,
    pub label: String,
    pub observations: Vec<Observation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationEditState {
    pub observation_id: ObservationId,
    pub student_ids: Vec<StudentId>,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub tags: Vec<String>,
    pub observed_at: String,
}

impl ObservationEditState {
    #[must_use]
    pub fn from_observation(obs: &Observation) -> Self {
        Self {
            observation_id: obs.id,
            student_ids: obs.students.iter().map(|s| s.id).collect(),
            is_quote: obs.is_quote,
            is_milestone: obs.is_milestone,
            starred: obs.starred,
            tags: obs.domain_tags.iter().map(|t| t.name.clone()).collect(),
            observed_at: obs.observed_at.clone(),
        }
    }

    pub fn toggle_student(&mut self, id: StudentId) {
        if let Some(pos) = self.student_ids.iter().position(|s| *s == id) {
            self.student_ids.remove(pos);
        } else {
            self.student_ids.push(id);
        }
    }

    pub fn toggle_tag(&mut self, name: &str) {
        if let Some(pos) = self.tags.iter().position(|t| t.eq_ignore_ascii_case(name)) {
            self.tags.remove(pos);
        } else {
            self.tags.push(name.to_owned());
        }
    }
}

/// Groups chronological Observations by local calendar date (`Today`, `Yesterday`,
/// or `Mon D, YYYY`). Preserves incoming chronological order within each group.
#[must_use]
pub fn group_observations_by_date(
    observations: &[Observation],
    today_local: Date,
    local_offset: UtcOffset,
) -> Vec<DailyLogDateGroup> {
    let mut groups: Vec<DailyLogDateGroup> = Vec::new();
    let yesterday_local = today_local.previous_day();

    for obs in observations {
        let local_date = OffsetDateTime::parse(&obs.observed_at, &Rfc3339)
            .map(|dt| dt.to_offset(local_offset).date())
            .unwrap_or(today_local);

        if let Some(last) = groups.last_mut()
            && last.date == local_date
        {
            last.observations.push(obs.clone());
            continue;
        }

        let label = if local_date == today_local {
            "Today".to_owned()
        } else if yesterday_local == Some(local_date) {
            "Yesterday".to_owned()
        } else {
            format_calendar_date(local_date)
        };

        groups.push(DailyLogDateGroup {
            date: local_date,
            label,
            observations: vec![obs.clone()],
        });
    }

    groups
}

/// Formats an Observation's UTC RFC 3339 timestamp to a concise local time string (e.g. `9:15 AM`).
#[must_use]
pub fn format_local_time_label(observed_at: &str, local_offset: UtcOffset) -> String {
    let Ok(dt) = OffsetDateTime::parse(observed_at, &Rfc3339) else {
        return observed_at.to_owned();
    };
    format_time_12h(dt.to_offset(local_offset))
}

/// Formats an Observation's UTC RFC 3339 timestamp to a local date + time label
/// (e.g. `2026-04-15 · 9:15 PM`) derived from a single local-offset `OffsetDateTime`.
#[must_use]
pub fn format_local_date_time_label(observed_at: &str, local_offset: UtcOffset) -> String {
    let Ok(dt) = OffsetDateTime::parse(observed_at, &Rfc3339) else {
        return observed_at.to_owned();
    };
    let local = dt.to_offset(local_offset);
    let date = local.date();
    let time_label = format_time_12h(local);
    format!(
        "{:04}-{:02}-{:02} · {time_label}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

fn format_time_12h(local: OffsetDateTime) -> String {
    let hour24 = local.hour();
    let minute = local.minute();
    let (hour12, meridiem) = match hour24 {
        0 => (12, "AM"),
        1..=11 => (hour24, "AM"),
        12 => (12, "PM"),
        _ => (hour24 - 12, "PM"),
    };
    format!("{hour12}:{minute:02} {meridiem}")
}

fn format_calendar_date(date: Date) -> String {
    let month_short = match date.month() {
        Month::January => "Jan",
        Month::February => "Feb",
        Month::March => "Mar",
        Month::April => "Apr",
        Month::May => "May",
        Month::June => "Jun",
        Month::July => "Jul",
        Month::August => "Aug",
        Month::September => "Sep",
        Month::October => "Oct",
        Month::November => "Nov",
        Month::December => "Dec",
    };
    format!("{month_short} {}, {}", date.day(), date.year())
}
