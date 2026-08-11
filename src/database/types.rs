use chrono::Month;

#[derive(Debug, Clone, Copy)]
pub struct YearMonth {
    pub year: i32,
    pub month: Month,
}

impl YearMonth {
    #[must_use]
    pub const fn new(year: i32, month: Month) -> Self {
        Self { year, month }
    }
}
