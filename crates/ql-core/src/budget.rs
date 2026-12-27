//! Paycheck budgeting: does the money coming in cover what has to go out,
//! pay period by pay period, and what is safely left for extra debt payments.
//!
//! Everything here is projected from what the user entered. Income paydays
//! step forward from the next payday the user gave, so weekly and every two
//! weeks are exact. Bills land on their due day each month. Expenses that do
//! not repeat monthly are stepped by their own frequency from the first of
//! the current month, which is an honest estimate, not a promise.

use jiff::civil::Date;
use jiff::Span;

use crate::frequency::Frequency;
use crate::payload::{Debt, Income, RecurringExpense};

/// How many pay periods the view projects ahead.
pub const PERIODS: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct DueItem {
    pub name: String,
    pub date: Date,
    pub amount_minor: i64,
    /// True for needs and debt minimums, false for wants.
    pub needed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PayPeriod {
    /// The payday that starts this period.
    pub pay_date: Date,
    pub income_minor: i64,
    pub due: Vec<DueItem>,
    pub due_minor: i64,
    /// Income minus what is due before the next payday.
    pub net_minor: i64,
    /// Running position carrying every earlier period's net forward.
    pub running_minor: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Budget {
    pub monthly_income_minor: i64,
    pub monthly_need_minor: i64,
    /// Monthly income minus monthly need. Negative means short.
    pub monthly_surplus_minor: i64,
    pub periods: Vec<PayPeriod>,
    /// False when any period's income cannot cover its needs and minimums.
    pub needs_covered: bool,
}

fn clamp_day(year: i16, month: i8, day: i8) -> Date {
    let first = Date::new(year, month, 1).unwrap();
    let last = first.days_in_month();
    Date::new(year, month, day.clamp(1, last)).unwrap()
}

fn date_from_millis(ms: i64) -> Option<Date> {
    Some(jiff::Timestamp::from_millisecond(ms).ok()?.to_zoned_datetime(jiff::tz::TimeZone::system()).date())
}

/// Project income paydays inside [from, until].
fn income_dates(freq: Frequency, anchor: Date, from: Date, until: Date) -> Vec<Date> {
    let mut out = Vec::new();
    match freq {
        Frequency::Weekly | Frequency::Biweekly => {
            let span = Span::new().days(if freq == Frequency::Weekly { 7 } else { 14 });
            let mut d = anchor;
            while d < from {
                d = d.checked_add(span).unwrap();
            }
            while d <= until {
                out.push(d);
                d = d.checked_add(span).unwrap();
            }
        }
        Frequency::Semimonthly => {
            // Two paydays a month: the anchor's day of month and fifteen
            // later, each clamped into the 28th at the latest so no month
            // loses one. Users paid on the 29th to 31st still see two.
            let day = anchor.day().min(13);
            let mut month_start = Date::new(from.year(), from.month(), 1).unwrap();
            while month_start <= until {
                for raw in [day, day + 15] {
                    let d = clamp_day(month_start.year(), month_start.month(), raw);
                    if d >= from && d <= until {
                        out.push(d);
                    }
                }
                month_start = month_start.checked_add(Span::new().months(1)).unwrap();
            }
            out.sort();
            out.dedup();
        }
        Frequency::Monthly | Frequency::Quarterly | Frequency::Annual => {
            let months: i64 = match freq {
                Frequency::Monthly => 1,
                Frequency::Quarterly => 3,
                _ => 12,
            };
            let day = anchor.day();
            let mut d = anchor;
            while d < from {
                d = clamp_day(d.year(), d.month(), 1).checked_add(Span::new().months(months)).unwrap();
                d = clamp_day(d.year(), d.month(), day);
            }
            while d <= until {
                out.push(d);
                let next = clamp_day(d.year(), d.month(), 1).checked_add(Span::new().months(months)).unwrap();
                d = clamp_day(next.year(), next.month(), day);
            }
        }
    }
    out
}

fn income_events(incomes: &[Income], from: Date, until: Date) -> Vec<(Date, i64)> {
    let mut events = Vec::new();
    for inc in incomes.iter().filter(|i| i.is_active && i.amount_minor > 0) {
        let Some(anchor) = date_from_millis(inc.next_pay_date) else { continue };
        let freq = Frequency::from_stored(&inc.frequency);
        for d in income_dates(freq, anchor, from, until) {
            events.push((d, inc.amount_minor));
        }
    }
    events.sort_by_key(|(d, _)| *d);
    // Same-day pay from two sources counts as one payday with the sum.
    let mut merged: Vec<(Date, i64)> = Vec::new();
    for (d, amount) in events {
        if let Some(last) = merged.last_mut() {
            if last.0 == d {
                last.1 += amount;
                continue;
            }
        }
        merged.push((d, amount));
    }
    merged
}

fn monthly_bill_dates(day: i32, from: Date, until: Date) -> Vec<Date> {
    let mut out = Vec::new();
    let mut month_start = Date::new(from.year(), from.month(), 1).unwrap();
    while month_start <= until {
        let d = clamp_day(month_start.year(), month_start.month(), day.clamp(1, 31) as i8);
        if d >= from && d <= until {
            out.push(d);
        }
        month_start = month_start.checked_add(Span::new().months(1)).unwrap();
    }
    out
}

fn expense_needed(category: &str) -> bool {
    let group = crate::categories::expense_group(category);
    crate::categories::EXPENSE_GROUPS
        .iter()
        .find(|(g, _, _)| *g == group)
        .map(|(_, _, section)| *section == "NEEDED")
        .unwrap_or(false)
}

fn bill_events(expenses: &[RecurringExpense], debts: &[Debt], from: Date, until: Date) -> Vec<DueItem> {
    let mut out = Vec::new();
    for e in expenses.iter().filter(|e| e.is_active && e.amount_minor > 0) {
        let needed = expense_needed(&e.category);
        let freq = Frequency::from_stored(&e.frequency);
        match freq {
            Frequency::Monthly => {
                let Some(day) = e.due_day_of_month else { continue };
                for d in monthly_bill_dates(day, from, until) {
                    out.push(DueItem { name: e.name.clone(), date: d, amount_minor: e.amount_minor, needed });
                }
            }
            _ => {
                // Non-monthly bills step by their frequency from the first of
                // the current month. An estimate, and the guide says so.
                let step_days: i64 = match freq {
                    Frequency::Weekly => 7,
                    Frequency::Biweekly => 14,
                    Frequency::Semimonthly => 15,
                    Frequency::Quarterly => 91,
                    Frequency::Annual => 365,
                    Frequency::Monthly => unreachable!(),
                };
                let mut d = Date::new(from.year(), from.month(), 1).unwrap();
                while d <= until {
                    if d >= from {
                        out.push(DueItem { name: e.name.clone(), date: d, amount_minor: e.amount_minor, needed });
                    }
                    d = d.checked_add(Span::new().days(step_days)).unwrap();
                }
            }
        }
    }
    for debt in debts.iter().filter(|d| d.closed_at.is_none() && d.minimum_payment_minor > 0) {
        let Some(day) = debt.due_day_of_month else { continue };
        for d in monthly_bill_dates(day, from, until) {
            out.push(DueItem {
                name: format!("{} (minimum)", debt.name),
                date: d,
                amount_minor: debt.minimum_payment_minor,
                needed: true,
            });
        }
    }
    out.sort_by_key(|i| i.date);
    out
}

pub fn compute(incomes: &[Income], expenses: &[RecurringExpense], debts: &[Debt], today: Date) -> Budget {
    let monthly_income: i64 = incomes.iter().filter(|i| i.is_active).map(|i| i.monthly_amount().minor()).sum();
    let monthly_need: i64 = expenses.iter().filter(|e| e.is_active).map(|e| e.monthly_amount().minor()).sum::<i64>()
        + debts.iter().filter(|d| d.closed_at.is_none()).map(|d| d.monthly_payment().minor()).sum::<i64>();

    // Sixteen weeks covers at least PERIODS paydays even for monthly pay.
    let until = today.checked_add(Span::new().weeks(28)).unwrap();
    let pays = income_events(incomes, today, until);
    let bills = bill_events(expenses, debts, today, until);

    let mut periods = Vec::new();
    let mut running = 0i64;
    let mut needs_covered = true;
    for (idx, (pay_date, amount)) in pays.iter().take(PERIODS).enumerate() {
        let end = pays.get(idx + 1).map(|(d, _)| *d).unwrap_or(until);
        let due: Vec<DueItem> = bills.iter().filter(|b| b.date >= *pay_date && b.date < end).cloned().collect();
        let due_minor: i64 = due.iter().map(|b| b.amount_minor).sum();
        let needed_minor: i64 = due.iter().filter(|b| b.needed).map(|b| b.amount_minor).sum();
        if *amount < needed_minor {
            needs_covered = false;
        }
        let net = amount - due_minor;
        running += net;
        periods.push(PayPeriod {
            pay_date: *pay_date,
            income_minor: *amount,
            due,
            due_minor,
            net_minor: net,
            running_minor: running,
        });
    }

    Budget {
        monthly_income_minor: monthly_income,
        monthly_need_minor: monthly_need,
        monthly_surplus_minor: monthly_income - monthly_need,
        periods,
        needs_covered,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i16, m: i8, d: i8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    fn millis(y: i16, m: i8, d: i8) -> i64 {
        // noon UTC keeps the date the same in every western timezone
        jiff::civil::Date::new(y, m, d).unwrap().to_datetime(jiff::civil::Time::constant(17, 0, 0, 0)).to_zoned_datetime(jiff::tz::TimeZone::UTC).unwrap().timestamp().as_millisecond()
    }

    fn income(freq: &str, amount: i64, next: i64) -> Income {
        Income { name: "Pay".into(), amount_minor: amount, frequency: freq.into(), next_pay_date: next, is_active: true, ..Income::default() }
    }

    fn bill(name: &str, amount: i64, due_day: i32) -> RecurringExpense {
        RecurringExpense { name: name.into(), category: "HOUSING".into(), amount_minor: amount, frequency: "MONTHLY".into(), due_day_of_month: Some(due_day), is_active: true, ..RecurringExpense::default() }
    }

    #[test]
    fn biweekly_paydays_step_fourteen_days() {
        let inc = income("BIWEEKLY", 1_000_00, millis(2026, 1, 2));
        let b = compute(&[inc], &[], &[], day(2026, 1, 1));
        assert!(b.periods.len() >= 3);
        assert_eq!(b.periods[0].pay_date, day(2026, 1, 2));
        assert_eq!(b.periods[1].pay_date, day(2026, 1, 16));
        assert_eq!(b.periods[2].pay_date, day(2026, 1, 30));
    }

    #[test]
    fn bills_land_in_the_period_before_next_payday() {
        // Pay 1000 on the 1st and 15th (semimonthly), rent 600 due the 10th,
        // power 100 due the 20th.
        let inc = income("SEMIMONTHLY", 1_000_00, millis(2026, 1, 1));
        let bills = vec![bill("Rent", 600_00, 10), bill("Power", 100_00, 20)];
        let b = compute(&[inc], &bills, &[], day(2026, 1, 1));
        let first = &b.periods[0];
        assert_eq!(first.income_minor, 1_000_00);
        assert!(first.due.iter().any(|d| d.name == "Rent"));
        assert!(!first.due.iter().any(|d| d.name == "Power"));
        assert_eq!(first.net_minor, 400_00);
        let second = &b.periods[1];
        assert!(second.due.iter().any(|d| d.name == "Power"));
        assert_eq!(second.net_minor, 900_00);
        assert_eq!(second.running_minor, 400_00 + 900_00);
    }

    #[test]
    fn short_period_marks_needs_uncovered() {
        let inc = income("MONTHLY", 500_00, millis(2026, 1, 1));
        let bills = vec![bill("Rent", 900_00, 5)];
        let b = compute(&[inc], &bills, &[], day(2026, 1, 1));
        assert!(!b.needs_covered);
    }

    #[test]
    fn monthly_surplus_is_income_minus_need() {
        let inc = income("BIWEEKLY", 1_000_00, millis(2026, 1, 2));
        let bills = vec![bill("Rent", 900_00, 5)];
        let b = compute(&[inc], &bills, &[], day(2026, 1, 1));
        // biweekly 1000 = 2166.67 a month, need 900
        assert_eq!(b.monthly_income_minor, 2_166_67);
        assert_eq!(b.monthly_surplus_minor, 2_166_67 - 900_00);
    }

    #[test]
    fn no_income_means_no_periods() {
        let b = compute(&[], &[bill("Rent", 900_00, 5)], &[], day(2026, 1, 1));
        assert!(b.periods.is_empty());
        assert!(b.monthly_surplus_minor < 0);
    }

    #[test]
    fn ended_income_is_ignored() {
        let mut inc = income("MONTHLY", 1_000_00, millis(2026, 1, 1));
        inc.is_active = false;
        let b = compute(&[inc], &[], &[], day(2026, 1, 1));
        assert!(b.periods.is_empty());
    }

    #[test]
    fn monthly_payday_clamps_short_months() {
        // Paid on the 31st: February still produces a payday.
        let inc = income("MONTHLY", 1_000_00, millis(2026, 1, 31));
        let b = compute(&[inc], &[], &[], day(2026, 1, 30));
        assert_eq!(b.periods[0].pay_date, day(2026, 1, 31));
        assert_eq!(b.periods[1].pay_date, day(2026, 2, 28));
    }
}
