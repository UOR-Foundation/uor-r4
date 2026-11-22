//! An exact calendar for a conversation: dated events, no fuzzy matching.
//!
//! The model converts what the user said ("next Tuesday at 3") into a date and a time, because that
//! is a reading of the sentence. The store only accepts a valid ISO date and `HH:MM` time, keeps
//! events in date then time order, and answers a day, a range or the next event exactly. Today is
//! supplied by the caller, never read from the clock, so a run is reproducible.

/// A calendar date with no time zone and no clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

/// A time of day, 00:00 to 23:59.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    hour: u32,
    minute: u32,
}

fn leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Date {
    /// Parse `YYYY-MM-DD`, rejecting a month, a day or a shape that does not exist.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.split('-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        if year < 1900 || year > 2200 {
            return None;
        }
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Days since 1970-01-01, so dates compare and ranges count without a calendar library.
    pub fn days(&self) -> i64 {
        let (year, month) = if self.month <= 2 {
            (self.year - 1, self.month + 12)
        } else {
            (self.year, self.month)
        };
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let day_of_year = (153 * (month as i64 - 3) + 2) / 5 + self.day as i64 - 1;
        let day_of_era = year_of_era as i64 * 365 + year_of_era as i64 / 4
            - year_of_era as i64 / 100
            + day_of_year;
        era as i64 * 146_097 + day_of_era - 719_468
    }

    /// The date `days` days after 1970-01-01, the inverse of [`Date::days`].
    pub fn from_days(days: i64) -> Self {
        let shifted = days + 719_468;
        let era = if shifted >= 0 {
            shifted
        } else {
            shifted - 146_096
        } / 146_097;
        let day_of_era = shifted - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let year = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        Self {
            year: (year + if month <= 2 { 1 } else { 0 }) as i32,
            month: month as u32,
            day: day as u32,
        }
    }

    /// The weekday named by a full name or a three-letter abbreviation, 0 Sunday to 6 Saturday.
    pub fn weekday_from_name(name: &str) -> Option<u32> {
        let name = name.trim().to_lowercase();
        if name.len() < 3 {
            return None;
        }
        [
            "sunday",
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
        ]
        .iter()
        .position(|weekday| weekday.starts_with(&name[..3]))
        .map(|index| index as u32)
    }

    /// The first date on or after `today` that falls on `weekday`.
    ///
    /// The store does this rather than the model: asked to turn "Wednesday" into a date, a 14 B
    /// answered 2026-11-26, which is a Thursday, and the wrong date then looked authoritative.
    pub fn next_weekday(today: Date, weekday: u32) -> Self {
        let delta = (weekday as i64 - today.weekday() as i64).rem_euclid(7);
        Self::from_days(today.days() + delta)
    }

    /// 0 is Sunday, 1 Monday, and so on, matching how people say the day.
    pub fn weekday(&self) -> u32 {
        ((self.days() + 4).rem_euclid(7)) as u32
    }

    pub fn weekday_name(&self) -> &'static str {
        [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ][self.weekday() as usize]
    }
}

impl Time {
    /// Parse `HH:MM` on a 24-hour clock.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.split(':');
        let hour: u32 = parts.next()?.parse().ok()?;
        let minute: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() || hour > 23 || minute > 59 {
            return None;
        }
        Some(Self { hour, minute })
    }

    pub fn minutes(&self) -> u32 {
        self.hour * 60 + self.minute
    }

    pub fn hhmm(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// How often an event comes back. A repeating event keeps its first date; occurrences follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    None,
    Daily,
    Weekly,
}

impl Repeat {
    /// The gap in days between occurrences, or `None` for a one-off event.
    pub fn period(self) -> Option<i64> {
        match self {
            Repeat::None => None,
            Repeat::Daily => Some(1),
            Repeat::Weekly => Some(7),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "" | "none" | "once" => Some(Repeat::None),
            "daily" | "every day" | "everyday" => Some(Repeat::Daily),
            "weekly" | "every week" => Some(Repeat::Weekly),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Repeat::None => "once",
            Repeat::Daily => "daily",
            Repeat::Weekly => "weekly",
        }
    }
}

/// One dated event. The title is the user's words; the id is the store's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: u64,
    pub title: String,
    pub date: Date,
    pub time: Option<Time>,
    pub repeat: Repeat,
}

impl Event {
    /// The key events sort by: date, then time, with an undated time sorting first.
    fn key(&self) -> (i64, u32, u64) {
        (
            self.date.days(),
            self.time.map(|time| time.minutes()).unwrap_or(0),
            self.id,
        )
    }

    /// Whether this event happens on a date, allowing for its repeat rule.
    pub fn occurs_on(&self, date: Date) -> bool {
        match self.repeat.period() {
            None => self.date == date,
            Some(period) => date >= self.date && (date.days() - self.date.days()) % period == 0,
        }
    }

    /// The first date on or after `from` that this event happens on.
    pub fn first_on_or_after(&self, from: Date) -> Option<Date> {
        match self.repeat.period() {
            None => (self.date >= from).then_some(self.date),
            Some(period) => {
                if self.date >= from {
                    return Some(self.date);
                }
                let gap = from.days() - self.date.days();
                let remainder = gap % period;
                let delta = if remainder == 0 {
                    0
                } else {
                    period - remainder
                };
                Some(Date::from_days(from.days() + delta))
            }
        }
    }
}

/// A conversation's exact calendar. Session state, not model state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Calendar {
    events: Vec<Event>,
    next_id: u64,
}

impl Calendar {
    /// Add an event. An empty title or an impossible date is refused.
    pub fn add(&mut self, title: &str, date: Date, time: Option<Time>) -> Option<u64> {
        self.add_repeating(title, date, time, Repeat::None)
    }

    /// Add an event that comes back on a rule. The date is the first occurrence.
    pub fn add_repeating(
        &mut self,
        title: &str,
        date: Date,
        time: Option<Time>,
        repeat: Repeat,
    ) -> Option<u64> {
        let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
        if title.is_empty() {
            return None;
        }
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        self.events.push(Event {
            id,
            title,
            date,
            time,
            repeat,
        });
        self.events.sort_by_key(Event::key);
        Some(id)
    }

    /// Every event that happens on one day, in time order.
    pub fn day(&self, date: Date) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|event| event.occurs_on(date))
            .collect()
    }

    /// Every occurrence in an inclusive range of days, with the date it falls on.
    ///
    /// A repeating event yields one entry per occurrence inside the range and never more than the
    /// range can hold, so an old daily rule cannot be expanded without bound.
    pub fn range(&self, from: Date, to: Date) -> Vec<(Date, &Event)> {
        if to < from {
            return Vec::new();
        }
        let mut found: Vec<(Date, &Event)> = Vec::new();
        for event in &self.events {
            match event.repeat.period() {
                None => {
                    if event.date >= from && event.date <= to {
                        found.push((event.date, event));
                    }
                }
                Some(period) => {
                    let Some(mut date) = event.first_on_or_after(from) else {
                        continue;
                    };
                    while date <= to {
                        found.push((date, event));
                        date = Date::from_days(date.days() + period);
                    }
                }
            }
        }
        found.sort_by_key(|(date, event)| {
            (
                date.days(),
                event.time.map(|time| time.minutes()).unwrap_or(0),
                event.id,
            )
        });
        found
    }

    /// The first event on or after a date, and after a time on that date when one is given.
    pub fn next(&self, from: Date, after: Option<Time>) -> Option<(Date, &Event)> {
        self.events
            .iter()
            .filter_map(|event| {
                let date = event.first_on_or_after(from)?;
                if date == from {
                    if let (Some(after), Some(time)) = (after, event.time) {
                        if time < after {
                            // Today's occurrence has passed. A one-off is simply gone; a repeating
                            // event comes back one period later.
                            return event
                                .repeat
                                .period()
                                .map(|period| (Date::from_days(date.days() + period), event));
                        }
                    }
                }
                Some((date, event))
            })
            .min_by_key(|(date, event)| {
                (
                    date.days(),
                    event.time.map(|time| time.minutes()).unwrap_or(0),
                    event.id,
                )
            })
    }

    /// Remove one event by id. Returns whether it existed.
    pub fn cancel(&mut self, id: u64) -> bool {
        let before = self.events.len();
        self.events.retain(|event| event.id != id);
        self.events.len() != before
    }

    /// How many days separate two dates, signed: positive when `to` is later.
    ///
    /// A question that needs both stores ("how long after the dentist is the review?") asks for
    /// arithmetic over two stored dates, which the model does badly and the store does exactly.
    pub fn span(from: Date, to: Date) -> i64 {
        to.days() - from.days()
    }

    /// Every event, in date then time order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn reset(&mut self) {
        self.events.clear();
        self.next_id = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        Date::parse(text).expect("a valid date")
    }

    #[test]
    fn dates_parse_and_refuse_impossible_ones() {
        assert_eq!(date("2026-11-22").iso(), "2026-11-22");
        assert!(Date::parse("2026-02-29").is_none());
        assert!(Date::parse("2024-02-29").is_some());
        assert!(Date::parse("2026-13-01").is_none());
        assert!(Date::parse("2026-11-31").is_none());
        assert!(Date::parse("22-11-2026").is_none());
        assert!(Date::parse("soon").is_none());
    }

    #[test]
    fn a_weekday_resolves_to_the_right_date_from_today() {
        let today = date("2026-11-22"); // a Sunday
        let wednesday = Date::weekday_from_name("Wednesday").unwrap();
        assert_eq!(Date::next_weekday(today, wednesday).iso(), "2026-11-25");
        assert_eq!(
            Date::next_weekday(today, Date::weekday_from_name("sun").unwrap()).iso(),
            "2026-11-22"
        );
        assert_eq!(
            Date::next_weekday(today, Date::weekday_from_name("monday").unwrap()).iso(),
            "2026-11-23"
        );
        // Round trip through the day count.
        for offset in 0..400 {
            let day = Date::from_days(today.days() + offset);
            assert_eq!(day.days(), today.days() + offset);
        }
        assert!(Date::weekday_from_name("we").is_none());
        assert!(Date::weekday_from_name("funday").is_none());
    }

    #[test]
    fn weekdays_match_the_calendar() {
        // 2026-11-22 was a Sunday.
        assert_eq!(date("2026-11-22").weekday_name(), "Sunday");
        assert_eq!(date("2026-11-23").weekday_name(), "Monday");
        assert_eq!(date("2000-01-01").weekday_name(), "Saturday");
    }

    #[test]
    fn times_parse_and_refuse_impossible_ones() {
        assert_eq!(
            Time::parse("09:05").map(|t| t.hhmm()),
            Some("09:05".to_owned())
        );
        assert!(Time::parse("24:00").is_none());
        assert!(Time::parse("12:60").is_none());
        assert!(Time::parse("noon").is_none());
    }

    #[test]
    fn a_day_lists_only_that_days_events_in_time_order() {
        let mut calendar = Calendar::default();
        calendar.add("dentist", date("2026-11-25"), Time::parse("15:00"));
        calendar.add("standup", date("2026-11-25"), Time::parse("09:30"));
        calendar.add("other", date("2026-11-26"), None);
        let day: Vec<&str> = calendar
            .day(date("2026-11-25"))
            .iter()
            .map(|e| e.title.as_str())
            .collect();
        assert_eq!(day, vec!["standup", "dentist"]);
        assert_eq!(calendar.day(date("2026-11-27")).len(), 0);
    }

    #[test]
    fn next_event_is_the_first_one_not_yet_past() {
        let mut calendar = Calendar::default();
        calendar.add("dentist", date("2026-11-25"), Time::parse("15:00"));
        calendar.add("review", date("2026-11-27"), None);
        assert_eq!(
            calendar.next(date("2026-11-22"), None).unwrap().1.title,
            "dentist"
        );
        // On the day, after the time, it is the next day's event.
        assert_eq!(
            calendar
                .next(date("2026-11-25"), Time::parse("16:00"))
                .unwrap()
                .1
                .title,
            "review"
        );
        assert_eq!(
            calendar.next(date("2026-11-28"), None).map(|(_, e)| e.id),
            None
        );
    }

    #[test]
    fn a_weekly_event_comes_back_on_the_same_weekday() {
        let mut calendar = Calendar::default();
        calendar.add_repeating(
            "standup",
            date("2026-11-25"), // Wednesday
            Time::parse("09:00"),
            Repeat::Weekly,
        );
        assert_eq!(calendar.day(date("2026-11-25")).len(), 1);
        assert_eq!(calendar.day(date("2026-12-02")).len(), 1);
        assert_eq!(calendar.day(date("2026-12-09")).len(), 1);
        assert_eq!(calendar.day(date("2026-11-26")).len(), 0);
        // Before the first occurrence there is nothing.
        assert_eq!(calendar.day(date("2026-11-18")).len(), 0);
        let week = calendar.range(date("2026-11-25"), date("2026-12-16"));
        assert_eq!(week.len(), 4);
    }

    #[test]
    fn a_daily_event_fills_a_range_and_next_skips_a_passed_time() {
        let mut calendar = Calendar::default();
        calendar.add_repeating(
            "meds",
            date("2026-11-22"),
            Time::parse("08:00"),
            Repeat::Daily,
        );
        assert_eq!(calendar.day(date("2026-11-25")).len(), 1);
        assert_eq!(
            calendar.range(date("2026-11-22"), date("2026-11-24")).len(),
            3
        );
        // After 08:00 on the day, the next one is tomorrow.
        let (when, event) = calendar
            .next(date("2026-11-25"), Time::parse("09:00"))
            .unwrap();
        assert_eq!(when.iso(), "2026-11-26");
        assert_eq!(event.title, "meds");
        assert_eq!(
            calendar.next(date("2026-11-25"), None).unwrap().0.iso(),
            "2026-11-25"
        );
    }

    #[test]
    fn an_expansion_is_bounded_by_the_query() {
        let mut calendar = Calendar::default();
        calendar.add_repeating("tick", date("2020-01-01"), None, Repeat::Daily);
        // Six years is 2192 days; a range of one week must not build them all.
        assert_eq!(
            calendar.range(date("2026-11-22"), date("2026-11-28")).len(),
            7
        );
        assert_eq!(
            calendar.next(date("2026-11-22"), None).unwrap().0.iso(),
            "2026-11-22"
        );
    }

    #[test]
    fn a_span_counts_days_between_dates() {
        assert_eq!(Calendar::span(date("2026-11-25"), date("2026-11-30")), 5);
        assert_eq!(Calendar::span(date("2026-11-30"), date("2026-11-25")), -5);
        assert_eq!(Calendar::span(date("2026-11-25"), date("2026-12-04")), 9);
        assert_eq!(Calendar::span(date("2026-11-25"), date("2026-11-25")), 0);
        // Across a leap day, 2028 is a leap year.
        assert_eq!(Calendar::span(date("2028-02-28"), date("2028-03-01")), 2);
    }

    #[test]
    fn a_range_includes_both_ends() {
        let mut calendar = Calendar::default();
        calendar.add("a", date("2026-11-25"), None);
        calendar.add("b", date("2026-11-30"), None);
        calendar.add("c", date("2026-12-01"), None);
        let found: Vec<&str> = calendar
            .range(date("2026-11-25"), date("2026-11-30"))
            .iter()
            .map(|(_, event)| event.title.as_str())
            .collect();
        assert_eq!(found, vec!["a", "b"]);
    }

    #[test]
    fn adding_and_cancelling_keep_ids_stable() {
        let mut calendar = Calendar::default();
        let dentist = calendar.add("dentist", date("2026-11-25"), None).unwrap();
        let review = calendar.add("review", date("2026-11-27"), None).unwrap();
        assert!(dentist != review);
        assert!(calendar.cancel(dentist));
        assert!(!calendar.cancel(dentist));
        assert_eq!(calendar.events().len(), 1);
        assert_eq!(calendar.events()[0].id, review);
        assert!(calendar.add("   ", date("2026-11-25"), None).is_none());
    }
}
