use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use material3_locale::Locale;

pub(crate) const MONTHS_IN_YEAR: i32 = 12;
pub(crate) const LAST_YEAR: i32 = 9999;

const PERSIAN_EPOCH: i32 = 492_633;

const PERSIAN_MONTHS: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

const PERSIAN_MONTHS_LATIN: [&str; 12] = [
    "Farvardin",
    "Ordibehesht",
    "Khordad",
    "Tir",
    "Mordad",
    "Shahrivar",
    "Mehr",
    "Aban",
    "Azar",
    "Dey",
    "Bahman",
    "Esfand",
];

/// A day of the Gregorian calendar, from the year -9999 to 9999.
///
/// [`Calendar`] converts it from and to other calendars. As text it looks like `2026-03-09`.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// let date = Date::new(2026, 2, 28).plus_days(1);
/// assert_eq!((date.year(), date.month(), date.day()), (2026, 3, 1));
/// assert_eq!(date.to_string(), "2026-03-01");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

impl Date {
    /// The first day, 1 January -9999.
    pub const MIN: Self = Self::new(-LAST_YEAR, 1, 1);
    /// The last day, 31 December 9999.
    pub const MAX: Self = Self::new(LAST_YEAR, 12, 31);

    /// Creates a date. Months and days are counted from 1.
    ///
    /// # Panics
    ///
    /// Panics if there is no such day or if the year is not in -9999..=9999.
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        assert!(year >= -LAST_YEAR && year <= LAST_YEAR, "years go from -9999 to 9999");
        assert!(month >= 1 && month <= 12, "months are counted from 1 to 12");
        let length = Calendar::Gregorian.month_length(year, month);
        assert!(day >= 1 && day <= length, "the month has no such day");
        Self { year, month, day }
    }

    /// Returns the year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the month, from 1 to 12.
    pub const fn month(self) -> u32 {
        self.month
    }

    /// Returns the day of the month, counted from 1.
    pub const fn day(self) -> u32 {
        self.day
    }

    /// Returns the current day in a time zone that is `utc_offset` hours ahead of UTC.
    pub fn today(utc_offset: f32) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64());
        Self::from_days(((now / 3600.0 + f64::from(utc_offset)) / 24.0).floor() as i32)
    }

    /// Returns the number of days since 1 January 1970. It is negative for earlier days.
    pub const fn days(self) -> i32 {
        let (year, month) = match self.month {
            1 | 2 => (self.year - 1, self.month + 9),
            _ => (self.year, self.month - 3),
        };
        let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
        let day_of_year = (153 * month + 2) / 5 + self.day;
        365 * year + leap_days + day_of_year as i32 - 719_469
    }

    /// Returns the day that is `days` days after 1 January 1970, limited to [`MIN`](Self::MIN) and
    /// [`MAX`](Self::MAX).
    pub const fn from_days(days: i32) -> Self {
        if days < Self::MIN.days() {
            return Self::MIN;
        } else if days > Self::MAX.days() {
            return Self::MAX;
        }
        let days = days + 719_468;
        let (era, day) = (days.div_euclid(146_097), days.rem_euclid(146_097));
        let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
        let day = (day - (365 * year + year / 4 - year / 100)) as u32;
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let year = 400 * era + year;
        match month {
            0..10 => Self { year, month: month + 3, day },
            _ => Self { year: year + 1, month: month - 9, day },
        }
    }

    /// Returns the day that is `days` days later, or earlier if `days` is negative.
    ///
    /// The result is limited to [`MIN`](Self::MIN) and [`MAX`](Self::MAX).
    pub const fn plus_days(self, days: i32) -> Self {
        Self::from_days(self.days().saturating_add(days))
    }

    /// Returns the day of the week, from 0 for Sunday to 6 for Saturday.
    pub const fn weekday(self) -> usize {
        (self.days() + 4).rem_euclid(7) as usize
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A calendar, which divides time into years, months and days.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// let new_year = Calendar::Persian.date(1405, 1, 1).unwrap();
/// assert_eq!(new_year, Date::new(2026, 3, 21));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Calendar {
    /// The Gregorian calendar.
    #[default]
    Gregorian,
    /// The Persian solar calendar, which starts the year in March.
    Persian,
}

impl Calendar {
    /// Returns the usual calendar of a language: the Persian one for Persian, else the Gregorian
    /// one.
    pub fn of(locale: &Locale) -> Self {
        if locale.tag == "fa" { Self::Persian } else { Self::Gregorian }
    }

    /// Returns the date of a day in this calendar, or `None` if there is no such day.
    ///
    /// Months and days are counted from 1.
    pub fn date(self, year: i32, month: u32, day: u32) -> Option<Date> {
        let exists = (-LAST_YEAR..=LAST_YEAR).contains(&year)
            && (1..=12).contains(&month)
            && (1..=self.month_length(year, month)).contains(&day);
        let date = exists.then(|| self.join(year, month, day))?;
        (self.split(date) == (year, month, day)).then_some(date)
    }

    pub(crate) fn join(self, year: i32, month: u32, day: u32) -> Date {
        match self {
            Self::Gregorian => Date { year, month, day },
            Self::Persian => {
                let months = month as i32 - 1;
                let days_before = 30 * months + months.min(6);
                Date::from_days(persian_new_year(year) + days_before + day as i32 - 1)
            }
        }
    }

    /// Returns the year, the month and the day of `date` in this calendar.
    pub fn split(self, date: Date) -> (i32, u32, u32) {
        match self {
            Self::Gregorian => (date.year, date.month, date.day),
            Self::Persian => {
                let days = date.days();
                let year = (33 * (days + PERSIAN_EPOCH) + 11).div_euclid(12_053);
                let day = (days - persian_new_year(year)) as u32;
                let (month, day) = match day {
                    0..186 => (day / 31, day % 31),
                    _ => (6 + (day - 186) / 30, (day - 186) % 30),
                };
                (year, month + 1, day + 1)
            }
        }
    }

    /// Returns the number of days in a month. `month` is counted from 1 to 12.
    pub const fn month_length(self, year: i32, month: u32) -> u32 {
        match (self, month) {
            (Self::Gregorian, 2) => {
                let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                if leap { 29 } else { 28 }
            }
            (Self::Gregorian, 4 | 6 | 9 | 11) => 30,
            (Self::Persian, 12) => {
                let year = year.rem_euclid(33);
                (persian_new_year(year + 1) - persian_new_year(year) - 336) as u32
            }
            (Self::Persian, 7..) => 30,
            _ => 31,
        }
    }

    /// Returns the date `months` months later, or earlier if `months` is negative.
    ///
    /// If that month is too short for the day, the result is its last day.
    pub fn plus_months(self, date: Date, months: i32) -> Date {
        let (year, month, day) = self.split(date);
        let index = (MONTHS_IN_YEAR * year + month as i32 - 1).saturating_add(months);
        let year = index.div_euclid(MONTHS_IN_YEAR).clamp(-LAST_YEAR, LAST_YEAR);
        let month = index.rem_euclid(MONTHS_IN_YEAR) as u32 + 1;
        self.join(year, month, day.min(self.month_length(year, month)))
    }

    /// Returns `date` as text in the language of `locale`.
    ///
    /// In `pattern`, `y` stands for the year, `M` or `L` for the month, `d` for the day and `E` for
    /// the weekday. Repeated letters set the smallest number of digits. Months are written as names
    /// from three letters on, short with `MMM` and whole with `MMMM`, and weekdays are whole with
    /// `EEEE`. Text between single quotes stays as it is.
    ///
    /// # Examples
    ///
    /// ```
    /// # use material3_components::*;
    /// let date = Date::new(2026, 3, 9);
    /// let english = Locale::find("en").unwrap();
    /// assert_eq!(Calendar::Gregorian.format(date, "d MMMM y", english), "9 March 2026");
    /// ```
    pub fn format(self, date: Date, pattern: &str, locale: &Locale) -> String {
        let (year, month, day) = self.split(date);
        let mut text = String::new();
        for piece in pieces(pattern) {
            match piece {
                Piece::Text(piece) => text += piece,
                Piece::Field(letter, width) => match names(self, locale, letter, width) {
                    Some(names) => {
                        let weekday = matches!(letter, 'E' | 'c');
                        text += names[if weekday { date.weekday() } else { month as usize - 1 }];
                    }
                    None if letter == 'y' => text += &locale.number(format!("{year:0width$}")),
                    None => {
                        let number = if letter == 'd' { day } else { month };
                        text += &locale.number(format!("{number:0width$}"));
                    }
                },
            }
        }
        text
    }

    pub(crate) fn month_title(self, date: Date, locale: &Locale) -> String {
        let title = self.format(date, locale.patterns.month, locale);
        let mut letters = title.chars();
        match letters.next() {
            Some(first) if locale.capital_titles => first.to_uppercase().chain(letters).collect(),
            _ => title,
        }
    }

    /// Reads a date from `text`, which must match `pattern` as in [`format`](Self::format).
    ///
    /// Returns `None` if the text does not match, there is no such day, or the pattern has no year,
    /// month or day.
    pub fn parse(self, text: &str, pattern: &str, locale: &Locale) -> Option<Date> {
        let (mut year, mut month, mut day) = (None, None, None);
        let mut rest = text;
        for piece in pieces(pattern) {
            match piece {
                Piece::Text(piece) => rest = rest.strip_prefix(piece)?,
                Piece::Field(letter, width) => {
                    let value = match names(self, locale, letter, width) {
                        Some(names) => take_name(&mut rest, names)? as i32 + 1,
                        None => take_number(&mut rest, width)?,
                    };
                    match letter {
                        'y' => year = Some(value),
                        'M' | 'L' => month = Some(value as u32),
                        'd' => day = Some(value as u32),
                        _ => {}
                    }
                }
            }
        }
        if rest.is_empty() { self.date(year?, month?, day?) } else { None }
    }
}

const fn persian_new_year(year: i32) -> i32 {
    365 * year + (8 * year + 21).div_euclid(33) - PERSIAN_EPOCH
}

fn names(
    calendar: Calendar,
    locale: &Locale,
    letter: char,
    width: usize,
) -> Option<&[&'static str]> {
    Some(match (letter, width) {
        ('E' | 'c', 4) => &locale.weekdays,
        ('E' | 'c', _) => &locale.weekdays_short,
        ('M' | 'L', 1 | 2) | ('y' | 'd', _) => return None,
        _ if calendar == Calendar::Persian => match locale.tag {
            "fa" | "ar" | "ur" => &PERSIAN_MONTHS,
            _ => &PERSIAN_MONTHS_LATIN,
        },
        (_, 3) => &locale.months_short,
        ('L', _) => &locale.months,
        _ => &locale.months_in_date,
    })
}

enum Piece<'a> {
    Field(char, usize),
    Text(&'a str),
}

fn pieces(pattern: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    for (i, part) in pattern.split('\'').enumerate() {
        if i % 2 == 1 {
            pieces.push(Piece::Text(part));
            continue;
        }
        let mut rest = part;
        while let Some(first) = rest.chars().next() {
            let field = first.is_ascii_alphabetic();
            let end = if field {
                rest.find(|c| c != first)
            } else {
                rest.find(|c: char| c.is_ascii_alphabetic())
            };
            let (piece, tail) = rest.split_at(end.unwrap_or(rest.len()));
            pieces.push(match first {
                'G' => Piece::Text("ค.ศ."),
                _ if field => Piece::Field(first, piece.len()),
                _ => Piece::Text(piece),
            });
            rest = tail;
        }
    }
    pieces
}

fn take_name(text: &mut &str, names: &[&str]) -> Option<usize> {
    let matches = names.iter().enumerate().filter(|(_, name)| text.starts_with(**name));
    let (i, name) = matches.max_by_key(|(_, name)| name.len())?;
    *text = &text[name.len()..];
    Some(i)
}

fn take_number(text: &mut &str, width: usize) -> Option<i32> {
    let most = if width == 1 { 9 } else { width };
    let digits =
        text.char_indices().map_while(|(at, c)| Some((at + c.len_utf8(), Locale::digit(c)?)));
    let (mut number, mut count, mut end) = (0, 0, 0);
    for (after, digit) in digits.take(most) {
        number = 10 * number + digit as i32;
        count += 1;
        end = after;
    }
    *text = &text[end..];
    (count == most || (width == 1 && count > 0)).then_some(number)
}
