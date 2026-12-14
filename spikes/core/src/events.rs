//! Hardcoded all-day events, per-day coverage and accessible labels.

use crate::Year;

/// Non-color cue drawn inside an event band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Plain fill.
    Solid,
    /// Diagonal hatching.
    Diagonal,
    /// Horizontal lines.
    Lines,
    /// Dots.
    Dots,
}

impl Pattern {
    fn from_index(i: usize) -> Self {
        [Self::Solid, Self::Diagonal, Self::Lines, Self::Dots][i % 4]
    }
}

/// An all-day event with inclusive first/last day ordinals.
#[derive(Clone, Debug)]
pub struct Event {
    /// Stable id (index at creation).
    pub id: u32,
    /// Title.
    pub title: String,
    /// First covered day (ordinal, inclusive).
    pub first: u16,
    /// Last covered day (ordinal, inclusive).
    pub last: u16,
    /// RGB color.
    pub color: [u8; 3],
    /// Non-color cue.
    pub pattern: Pattern,
}

const PALETTE: [[u8; 3]; 6] = [
    [230, 97, 1],
    [94, 60, 153],
    [27, 158, 119],
    [217, 95, 2],
    [117, 112, 179],
    [102, 166, 30],
];

fn event(id: usize, title: &str, first: u16, last: u16) -> Event {
    Event {
        id: id as u32,
        title: title.to_owned(),
        first,
        last,
        color: PALETTE[id % PALETTE.len()],
        pattern: Pattern::from_index(id),
    }
}

/// Demo set: multi-day events, a day with 2 events (10 June) and a day with
/// 3 overlapping events (17 February). Dates are 2027.
#[must_use]
pub fn demo_events() -> Vec<Event> {
    let y = Year::new(crate::YEAR);
    let o = |m: u8, d: u8| y.ordinal(m - 1, d);
    vec![
        event(0, "New Year", o(1, 1), o(1, 1)),
        event(1, "Ski week", o(2, 15), o(2, 19)),
        event(2, "Exam", o(2, 17), o(2, 17)),
        event(3, "Party", o(2, 17), o(2, 17)),
        event(4, "Trip", o(6, 8), o(6, 14)),
        event(5, "Dentist", o(6, 10), o(6, 10)),
        event(6, "Christmas break", o(12, 23), o(12, 31)),
    ]
}

/// Deterministic pseudo-random events (LCG), spans 1-5 days.
#[must_use]
pub fn synthetic_events(n: usize) -> Vec<Event> {
    let mut state: u64 = 0x2027_0101;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as u32
    };
    (0..n)
        .map(|i| {
            let first = (next() % 365) as u16;
            let last = (first + (next() % 5) as u16).min(364);
            event(100 + i, &format!("Event {i}"), first, last)
        })
        .collect()
}

/// Per-day event indices in deterministic order (D7: first asc, span desc,
/// title, id). Index = day ordinal.
#[must_use]
pub fn coverage(events: &[Event], days: usize) -> Vec<Vec<u32>> {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by(|&a, &b| {
        let (ea, eb) = (&events[a], &events[b]);
        (ea.first, eb.last - eb.first, &ea.title, ea.id).cmp(&(
            eb.first,
            ea.last - ea.first,
            &eb.title,
            eb.id,
        ))
    });
    let mut cov = vec![Vec::new(); days];
    for i in order {
        let e = &events[i];
        for d in e.first..=e.last.min(days as u16 - 1) {
            cov[d as usize].push(i as u32);
        }
    }
    cov
}

/// "Thursday 10 June 2027, 2 events: Trip, Dentist".
#[must_use]
pub fn day_label(year: &Year, ordinal: u16, events: &[Event], cov: &[u32]) -> String {
    let date = year.date_label(&year.days[ordinal as usize]);
    match cov.len() {
        0 => format!("{date}, no events"),
        n => {
            let titles: Vec<&str> = cov
                .iter()
                .map(|&i| events[i as usize].title.as_str())
                .collect();
            let noun = if n == 1 { "event" } else { "events" };
            format!("{date}, {n} {noun}: {}", titles.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_overlaps_and_labels() {
        let y = Year::new(2027);
        let ev = demo_events();
        let cov = coverage(&ev, y.days.len());
        let jun10 = y.ordinal(5, 10);
        assert_eq!(
            day_label(&y, jun10, &ev, &cov[jun10 as usize]),
            "Thursday 10 June 2027, 2 events: Trip, Dentist"
        );
        let feb17 = y.ordinal(1, 17) as usize;
        let titles: Vec<_> = cov[feb17].iter().map(|&i| &ev[i as usize].title).collect();
        assert_eq!(titles, ["Ski week", "Exam", "Party"]);
        assert_eq!(cov[y.ordinal(1, 16) as usize].len(), 1);
    }

    #[test]
    fn synthetic_is_deterministic() {
        let a = synthetic_events(2000);
        let b = synthetic_events(2000);
        assert_eq!(a.len(), 2000);
        assert!(a.iter().zip(&b).all(|(x, y)| x.first == y.first));
        assert!(a.iter().all(|e| e.last <= 364 && e.first <= e.last));
    }
}
