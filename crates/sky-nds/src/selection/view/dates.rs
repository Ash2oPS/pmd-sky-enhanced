//! Calendar labels only. File times never determine the current generation.
pub(super) struct Local {
    today: Option<u64>,
    offset: i32,
}

impl Local {
    pub(crate) fn new(now: Option<u64>, offset_minutes: i32) -> Self {
        let mut local = Self {
            today: None,
            offset: offset_minutes.clamp(-14 * 60, 14 * 60) * 60,
        };
        local.today = now.and_then(|t| local.shift(t)).map(|t| t / 86400);
        local
    }

    fn shift(&self, seconds: u64) -> Option<u64> {
        let local = seconds.checked_add_signed(i64::from(self.offset))?;
        (local < 253_402_300_800).then_some(local)
    }

    pub(super) fn format(&self, time: Option<u64>) -> String {
        let Some(local) = time.and_then(|t| self.shift(t)) else {
            return "Date inconnue".into();
        };
        let days = local / 86400;
        let prefix = match self.today.and_then(|d| d.checked_sub(days)) {
            Some(0) => "Aujourd'hui".to_owned(),
            Some(1) => "Hier".to_owned(),
            _ => {
                let (year, month, day) = ymd(days);
                let months = [
                    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.",
                    "oct.", "nov.", "déc.",
                ];
                if self.today.is_some_and(|t| ymd(t).0 == year) {
                    format!("{day} {}", months[month - 1])
                } else {
                    format!("{day:02}/{month:02}/{year:04}")
                }
            }
        };
        format!("{prefix} à {} h {:02}", local / 3600 % 24, local / 60 % 60)
    }
}

fn ymd(mut days: u64) -> (u64, usize, u64) {
    // Full 400 year Gregorian cycles followed by at most 399 iterations.
    let mut year = 1970 + days / 146097 * 400;
    days %= 146097;
    let leap = |year: u64| {
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    };
    loop {
        let length = 365 + u64::from(leap(year));
        if days < length {
            break;
        }
        days -= length;
        year += 1;
    }
    let months = [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut m = 0;
    while days >= months[m] {
        days -= months[m];
        m += 1
    }
    (year, m + 1, days + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offset_and_midnight() {
        assert_eq!(ymd(0), (1970, 1, 1));
        assert_eq!(ymd(11016), (2000, 2, 29));
        assert_eq!(ymd(47482), (2100, 1, 1));
        assert_eq!(ymd(47482 + 59), (2100, 3, 1));
        let local = Local::new(Some(86400), 60);
        assert_eq!(local.format(Some(83400)), "Aujourd'hui à 0 h 10");
        assert_eq!(local.format(Some(81600)), "Hier à 23 h 40");
        assert_eq!(local.format(Some(u64::MAX)), "Date inconnue");
    }
}
