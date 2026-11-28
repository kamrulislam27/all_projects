//! Cron expression parsing and validation.

use chrono::{DateTime, Datelike, Timelike, Utc};
use serde::{Deserialize, Serialize};

use crate::error::SchedulerError;

/// Represents a cron expression with parsed components
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronExpression {
    minute: Vec<u8>,
    hour: Vec<u8>,
    day_of_month: Vec<u8>,
    month: Vec<u8>,
    day_of_week: Vec<u8>,
}

impl CronExpression {
    /// Parse a cron expression string into a CronExpression
    /// Format: "minute hour day_of_month month day_of_week"
    /// Standard 5-field format (no year)
    pub fn parse(expression: &str) -> Result<Self, SchedulerError> {
        let parts: Vec<&str> = expression.trim().split_whitespace().collect();

        if parts.len() != 5 {
            return Err(SchedulerError::InvalidCron(
                format!("Expected 5 fields, got {}", parts.len())
            ));
        }

        Ok(Self {
            minute: Self::parse_field(parts[0], "minute", 0..=59)?,
            hour: Self::parse_field(parts[1], "hour", 0..=23)?,
            day_of_month: Self::parse_field(parts[2], "day_of_month", 1..=31)?,
            month: Self::parse_field(parts[3], "month", 1..=12)?,
            day_of_week: Self::parse_field(parts[4], "day_of_week", 0..=7)?,
        })
    }

    /// Create a cron expression from pre-parsed components
    pub fn new(
        minute: Vec<u8>,
        hour: Vec<u8>,
        day_of_month: Vec<u8>,
        month: Vec<u8>,
        day_of_week: Vec<u8>,
    ) -> Self {
        Self {
            minute,
            hour,
            day_of_month,
            month,
            day_of_week,
        }
    }

    /// Parse a single cron field into a vector of values
    fn parse_field(
        field: &str,
        field_name: &str,
        range: std::ops::RangeInclusive<u8>,
    ) -> Result<Vec<u8>, SchedulerError> {
        if field == "*" {
            return Ok((range.start().to_owned()..=range.end().to_owned())
                .filter(|v| *v >= *range.start())
                .collect());
        }

        let mut values = Vec::new();
        let parts: Vec<&str> = field.split(',').map(str::trim).collect();

        for part in &parts {
            if let Some(range_match) = Self::parse_range(part, range.clone())? {
                values.extend(range_match);
            } else if let Some(step_match) = Self::parse_step(part, range.clone())? {
                values.extend(step_match);
            } else if let Ok(v) = part.parse::<u8>() {
                if range.contains(&v) {
                    values.push(v);
                } else {
                    return Err(SchedulerError::InvalidCron(format!(
                        "Invalid {} field value: {}",
                        field_name, part
                    )));
                }
            } else {
                return Err(SchedulerError::InvalidCron(format!(
                    "Invalid {} field value: {}",
                    field_name, part
                )));
            }
        }

        if values.is_empty() {
            return Err(SchedulerError::InvalidCron(format!(
                "No valid values in {} field",
                field_name
            )));
        }

        values.sort();
        values.dedup();
        Ok(values)
    }

    /// Parse a range like "1-5" or "mon-fri"
    fn parse_range(
        part: &str,
        range: std::ops::RangeInclusive<u8>,
    ) -> Result<Option<std::ops::RangeInclusive<u8>>, SchedulerError> {
        let parts: Vec<&str> = part.split('-').collect();
        if parts.len() == 2 {
            let start: u8 = parts[0].trim().parse()
                .map_err(|_| SchedulerError::InvalidCron(format!("Invalid range start: {}", parts[0])))?;
            let end: u8 = parts[1].trim().parse()
                .map_err(|_| SchedulerError::InvalidCron(format!("Invalid range end: {}", parts[1])))?;

            if *range.start() <= start && end <= *range.end() {
                return Ok(Some(start..=end));
            }
        }
        Ok(None)
    }

    /// Parse a step like "*/5" or "1-10/2"
    fn parse_step(
        part: &str,
        range: std::ops::RangeInclusive<u8>,
    ) -> Result<Option<Vec<u8>>, SchedulerError> {
        let parts: Vec<&str> = part.split('/').collect();
        if parts.len() == 2 {
            let (base, step): (&str, u8) = (parts[0].trim(), parts[1].trim().parse()
                .map_err(|_| SchedulerError::InvalidCron(format!("Invalid step value: {}", parts[1])))?);

            if step == 0 {
                return Err(SchedulerError::InvalidCron("Step cannot be zero".to_string()));
            }

            if base == "*" {
                let values = (range.start().to_owned()..=*range.end())
                    .filter(|v| (*v - *range.start()) % step == 0);
                return Ok(Some(values.collect()));
            } else if let Some(r) = Self::parse_range(base, range.clone())? {
                let values: Vec<u8> = (r.start().to_owned()..=*r.end())
                    .filter(|v| (*v - *range.start()) % step == 0)
                    .collect();
                return Ok(Some(values));
            }
        }
        Ok(None)
    }

    /// Check if the cron expression matches a given datetime
    pub fn matches(&self, dt: &DateTime<Utc>) -> bool {
        self.minute.contains(&(dt.minute() as u8)) &&
        self.hour.contains(&(dt.hour() as u8)) &&
        self.day_of_month.contains(&(dt.day() as u8)) &&
        self.month.contains(&(dt.month() as u8)) &&
        self.day_of_week.contains(&((dt.weekday().num_days_from_sunday()) as u8))
    }

    /// Get the next occurrence after a given datetime
    pub fn next_occurrence_after(&self, from: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let mut candidate = from + chrono::Duration::minutes(1);

        // Search up to 4 years (handling leap years)
        for _ in 0..(4 * 366 * 24 * 60) {
            if self.matches(&candidate) {
                return Some(candidate);
            }
            candidate += chrono::Duration::minutes(1);
        }

        None
    }

    /// Get the next occurrence within a time window
    pub fn next_occurrence_in(
        &self,
        from: DateTime<Utc>,
        max_minutes: u64,
    ) -> Option<DateTime<Utc>> {
        let mut candidate = from + chrono::Duration::minutes(1);
        let limit = from + chrono::Duration::minutes(max_minutes as i64);

        while candidate < limit {
            if self.matches(&candidate) {
                return Some(candidate);
            }
            candidate += chrono::Duration::minutes(1);
        }

        None
    }

    /// Returns the current cron expression as a string
    pub fn to_string(&self) -> String {
        format!(
            "{} {} {} {} {}",
            Self::vec_to_str(&self.minute),
            Self::vec_to_str(&self.hour),
            Self::vec_to_str(&self.day_of_month),
            Self::vec_to_str(&self.month),
            Self::vec_to_str(&self.day_of_week)
        )
    }

    fn vec_to_str(vec: &[u8]) -> String {
        if vec.is_empty() {
            "*".to_string()
        } else if vec.len() == 60 && vec.iter().any(|&v| v == 0) {
            "*".to_string()
        } else {
            vec.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
        }
    }

    /// Create common cron expressions
    pub fn constants() -> CronConstants {
        CronConstants
    }
}

/// Common cron expression constants
#[derive(Debug, Clone)]
pub struct CronConstants;

impl CronConstants {
    /// Every minute
    pub const EVERY_MINUTE: &str = "* * * * *";

    /// Every 5 minutes
    pub const EVERY_5_MINUTES: &str = "*/5 * * * *";

    /// Every hour (at minute 0)
    pub const EVERY_HOUR: &str = "0 * * * *";

    /// Every day at midnight
    pub const DAILY_MIDNIGHT: &str = "0 0 * * *";

    /// Weekdays at 9am
    pub const WEEKDAYS_9AM: &str = "0 9 * * 1-5";

    /// First of every month at midnight
    pub const MONTHLY_1ST_MIDNIGHT: &str = "0 0 1 * *";

    /// Monday at 2am
    pub const MONDAY_2AM: &str = "0 2 * * 1";
}

impl std::fmt::Display for CronExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_every_minute() {
        let cron = CronExpression::parse(CronConstants::EVERY_MINUTE).unwrap();
        assert!(cron.matches(&Utc::now()));
    }

    #[test]
    fn test_parse_daily_midnight() {
        let cron = CronExpression::parse(CronConstants::DAILY_MIDNIGHT).unwrap();
        let midnight = Utc::now().with_hour(0).unwrap().with_minute(0).unwrap();
        assert!(cron.matches(&midnight));
    }

    #[test]
    fn test_invalid_cron() {
        let result = CronExpression::parse("invalid cron");
        assert!(result.is_err());
    }

    #[test]
    fn test_next_occurrence() {
        let cron = CronExpression::parse(CronConstants::DAILY_MIDNIGHT).unwrap();
        let now = Utc::now().with_nanosecond(0).unwrap();

        if now.hour() < 23 {
            let next = cron.next_occurrence_after(now);
            assert!(next.is_some());
            let next = next.unwrap();
            assert_eq!(next.hour(), 0);
            assert_eq!(next.minute(), 0);
        }
    }

    #[test]
    fn test_parse_weekdays() {
        let cron = CronExpression::parse(CronConstants::WEEKDAYS_9AM).unwrap();
        // Monday-Friday is day_of_week 1-5
        assert!(cron.day_of_week.contains(&1));
        assert!(cron.day_of_week.contains(&5));
    }
}
