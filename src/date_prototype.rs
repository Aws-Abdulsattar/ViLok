//! Isolated, safe-Rust pure calendar dates prototype.
//! Zero external dependencies, zero unsafe, no clock/I/O, no new public syntax.

pub const MIN_YEAR: i32 = 1;
pub const MAX_YEAR: i32 = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarDate {
    days_since_epoch: i64,
}

impl CalendarDate {
    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub fn days_in_month(year: i32, month: u32) -> Result<u32, String> {
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => return Err(format!("invalid month: {}", month)),
        };
        Ok(days)
    }

    pub fn from_ymd(year: i32, month: u32, day: u32) -> Result<Self, String> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(format!(
                "year {} is out of supported range ({:04} to {:04})",
                year, MIN_YEAR, MAX_YEAR
            ));
        }
        let max_day = Self::days_in_month(year, month)?;
        if day == 0 || day > max_day {
            return Err(format!(
                "impossible date: {:04}-{:02}-{:02}",
                year, month, day
            ));
        }
        Ok(Self {
            days_since_epoch: days_from_civil(year, month, day),
        })
    }

    pub fn parse_iso(input: &str) -> Result<Self, String> {
        let bytes = input.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(format!(
                "malformed date {:?}: expected exact YYYY-MM-DD format",
                input
            ));
        }
        let year: i32 = parse_digits(&input[0..4], "year", input)?;
        let month: u32 = parse_digits(&input[5..7], "month", input)?;
        let day: u32 = parse_digits(&input[8..10], "day", input)?;
        Self::from_ymd(year, month, day)
    }

    pub fn to_ymd(self) -> (i32, u32, u32) {
        civil_from_days(self.days_since_epoch)
    }

    pub fn format_iso(self) -> String {
        let (y, m, d) = self.to_ymd();
        format!("{:04}-{:02}-{:02}", y, m, d)
    }

    pub fn add_days(self, offset: i64) -> Result<Self, String> {
        let next = self
            .days_since_epoch
            .checked_add(offset)
            .ok_or_else(|| "date arithmetic overflow".to_string())?;
        let min_days = days_from_civil(MIN_YEAR, 1, 1);
        let max_days = days_from_civil(MAX_YEAR, 12, 31);
        if next < min_days || next > max_days {
            return Err(format!(
                "date arithmetic result is outside {:04}-01-01..={:04}-12-31",
                MIN_YEAR, MAX_YEAR
            ));
        }
        Ok(Self {
            days_since_epoch: next,
        })
    }

    pub fn sub_days(self, offset: i64) -> Result<Self, String> {
        let neg = offset
            .checked_neg()
            .ok_or_else(|| "date arithmetic overflow".to_string())?;
        self.add_days(neg)
    }

    pub fn days_between(self, other: Self) -> Result<i64, String> {
        other
            .days_since_epoch
            .checked_sub(self.days_since_epoch)
            .ok_or_else(|| "days between calculation overflow".to_string())
    }

    pub fn update_add_days(&mut self, offset: i64) -> Result<(), String> {
        let updated = self.add_days(offset)?;
        *self = updated;
        Ok(())
    }
}

fn parse_digits<T: std::str::FromStr>(slice: &str, label: &str, full: &str) -> Result<T, String> {
    if !slice.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("malformed {} in date {:?}", label, full));
    }
    slice
        .parse::<T>()
        .map_err(|_| format!("invalid {} in date {:?}", label, full))
}

// Howard Hinnant's proleptic Gregorian calendar algorithms (pure integer math).
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let d = i64::from(day);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_due_date_example() {
        let due = CalendarDate::parse_iso("2027-01-15").unwrap();
        let next = due.add_days(7).unwrap();
        assert_eq!(next.format_iso(), "2027-01-22");
        assert_eq!(due.days_between(next).unwrap(), 7);
        assert!(due < next);
    }

    #[test]
    fn leap_year_and_century_boundaries() {
        assert!(CalendarDate::parse_iso("2000-02-29").is_ok());
        assert!(CalendarDate::parse_iso("2024-02-29").is_ok());
        assert!(CalendarDate::parse_iso("1900-02-29").is_err());
        assert!(CalendarDate::parse_iso("2100-02-29").is_err());
        assert!(CalendarDate::parse_iso("2027-02-29").is_err());
    }

    #[test]
    fn rollover_and_negative_offsets() {
        let end_of_year = CalendarDate::parse_iso("2026-12-31").unwrap();
        assert_eq!(end_of_year.add_days(1).unwrap().format_iso(), "2027-01-01");
        let start_of_year = CalendarDate::parse_iso("2027-01-01").unwrap();
        assert_eq!(
            start_of_year.add_days(-1).unwrap().format_iso(),
            "2026-12-31"
        );
        assert_eq!(
            start_of_year.sub_days(1).unwrap().format_iso(),
            "2026-12-31"
        );
        assert_eq!(start_of_year.days_between(end_of_year).unwrap(), -1);
    }

    #[test]
    fn rejects_malformed_impossible_and_overflow_atomically() {
        assert!(CalendarDate::parse_iso("2027-1-5").is_err());
        assert!(CalendarDate::parse_iso("2027-13-01").is_err());
        assert!(CalendarDate::parse_iso("2027/01/15").is_err());
        assert!(CalendarDate::parse_iso("2027-04-31").is_err());
        assert!(CalendarDate::parse_iso("0000-01-01").is_err());

        let mut min_date = CalendarDate::parse_iso("0001-01-01").unwrap();
        assert!(min_date.update_add_days(-1).is_err());
        assert_eq!(min_date.format_iso(), "0001-01-01");

        let mut max_date = CalendarDate::parse_iso("9999-12-31").unwrap();
        assert!(max_date.update_add_days(1).is_err());
        assert!(max_date.update_add_days(i64::MAX).is_err());
        assert_eq!(max_date.format_iso(), "9999-12-31");
    }
}
