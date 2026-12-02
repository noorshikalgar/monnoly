//! Regular payments (the ones that come back every month, quarter or year),
//! what state a month's row is in, and whether a month is comfortable, tight or short.

use serde::{Deserialize, Serialize};

use crate::Month;
use crate::money::Paise;

/// How often a regular payment comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Every(u32);

impl Every {
    /// Months between payments: 1 (monthly), 2, 3 (quarterly), 6 or 12 (yearly).
    pub const ALLOWED: [u32; 5] = [1, 2, 3, 6, 12];

    pub fn new(months: u32) -> Option<Self> {
        Self::ALLOWED.contains(&months).then_some(Every(months))
    }

    pub fn months(self) -> u32 {
        self.0
    }

    /// Whether a payment that started in `start` (and stops after `end`, if
    /// set) falls in `month`.
    pub fn falls_in(self, start: Month, end: Option<Month>, month: Month) -> bool {
        let since = start.months_until(month);
        since >= 0 && since % self.0 as i32 == 0 && end.is_none_or(|e| month <= e)
    }
}

/// Where a row stands this month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Not done yet: the default for every new row.
    Todo,
    /// The money went out.
    Paid,
    /// Skipped on purpose this month (usually savings); not counted as going out.
    Adjusted,
    /// Missed: still owed, and still counted.
    NotPaid,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Paid => "paid",
            Status::Adjusted => "adjusted",
            Status::NotPaid => "not_paid",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "todo" => Status::Todo,
            "paid" => Status::Paid,
            "adjusted" => Status::Adjusted,
            "not_paid" => Status::NotPaid,
            _ => return None,
        })
    }

    /// Whether the row's amount counts as money going out this month.
    pub fn counts(self) -> bool {
        self != Status::Adjusted
    }
}

/// Can the month be carried?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// At least the cushion is left over.
    Bearable,
    /// Something is left, but less than the cushion.
    Tight,
    /// More goes out than comes in.
    NotBearable,
}

/// The verdict for a month: `cushion_pct` is the share of income the person
/// wants left over (10 means 10%).
pub fn verdict(income: Paise, out: Paise, cushion_pct: u32) -> Verdict {
    let left = income - out;
    if left < 0 {
        Verdict::NotBearable
    } else if (left as i128) * 100 < (income as i128) * cushion_pct as i128 {
        Verdict::Tight
    } else {
        Verdict::Bearable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }

    #[test]
    fn every_is_limited() {
        assert!(Every::new(1).is_some());
        assert!(Every::new(12).is_some());
        assert!(Every::new(0).is_none());
        assert!(Every::new(5).is_none());
    }

    #[test]
    fn monthly_from_the_start() {
        let e = Every::new(1).unwrap();
        assert!(!e.falls_in(m("2026-12"), None, m("2026-11")));
        assert!(e.falls_in(m("2026-12"), None, m("2026-12")));
        assert!(e.falls_in(m("2026-12"), None, m("2030-07")));
    }

    #[test]
    fn quarterly_and_yearly_cross_years() {
        let q = Every::new(3).unwrap();
        assert!(q.falls_in(m("2026-11"), None, m("2027-02")));
        assert!(!q.falls_in(m("2026-11"), None, m("2027-01")));
        let y = Every::new(12).unwrap();
        assert!(y.falls_in(m("2026-01"), None, m("2027-01")));
        assert!(!y.falls_in(m("2026-01"), None, m("2026-12")));
    }

    #[test]
    fn stops_after_the_end() {
        let e = Every::new(1).unwrap();
        assert!(e.falls_in(m("2026-01"), Some(m("2026-06")), m("2026-06")));
        assert!(!e.falls_in(m("2026-01"), Some(m("2026-06")), m("2026-07")));
    }

    #[test]
    fn statuses_round_trip() {
        for s in [
            Status::Todo,
            Status::Paid,
            Status::Adjusted,
            Status::NotPaid,
        ] {
            assert_eq!(Status::parse(s.as_str()), Some(s));
        }
        assert_eq!(Status::parse("pending"), None);
        assert!(!Status::Adjusted.counts());
        assert!(Status::NotPaid.counts());
    }

    #[test]
    fn verdicts() {
        assert_eq!(verdict(100_000, 80_000, 10), Verdict::Bearable);
        assert_eq!(verdict(100_000, 90_000, 10), Verdict::Bearable);
        assert_eq!(verdict(100_000, 90_001, 10), Verdict::Tight);
        assert_eq!(verdict(100_000, 100_000, 10), Verdict::Tight);
        assert_eq!(verdict(100_000, 100_001, 10), Verdict::NotBearable);
        assert_eq!(verdict(0, 0, 10), Verdict::Bearable);
    }
}
