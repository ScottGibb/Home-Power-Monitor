#[derive(Debug, PartialEq)]
pub enum CenterError {
    TooWide { string_len: usize, width: usize },
}

impl std::fmt::Display for CenterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CenterError::TooWide { string_len, width } => {
                write!(f, "{}>{}", string_len, width)
            }
        }
    }
}

impl std::error::Error for CenterError {}

/// Centers the string `s` in a string of length `size`, padding with spaces on both sides.
/// If `s` is longer than `size`, returns CenterError::TooWide.
pub fn center_string(s: &str, size: usize) -> Result<String, CenterError> {
    if s.len() > size {
        return Err(CenterError::TooWide {
            string_len: s.len(),
            width: size,
        });
    }
    let total_padding = size - s.len();
    let left = total_padding / 2;
    let right = total_padding - left;
    Ok(format!("{}{}{}", " ".repeat(left), s, " ".repeat(right)))
}

use std::vec;

use super::ui_display::{ScreenData, ScreenMessage};
use jsy_mk_194_rs::units::{kilowatt, kilowatt_hour, watt};

/// Converts ScreenData into a char array for display.
/// The char array must be mutable and have size N.
pub fn update_screen_buffer<const ROWS: usize, const COLS: usize>(
    screen_data: &ScreenData,
    char_array: &mut [[char; COLS]; ROWS],
) {
    for row in char_array.iter_mut() {
        row.fill(' ');
    }

    let lines: Vec<String> = match screen_data {
        ScreenData::Average(avg_power) => {
            let avg_power = avg_power.get::<watt>();
            let title = match center_string("Avg Power (W)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.2}", avg_power), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::Instantaneous(instant_power) => {
            let instant_power = instant_power.get::<watt>();
            let title = match center_string("Inst Power (W)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.2}", instant_power), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::DailyEnergy(energy) => {
            let energy = energy.get::<kilowatt_hour>();
            let title = match center_string("Daily (kWh)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.3}", energy), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::DailyCost(cost) => {
            let title = match center_string("Daily (£)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.2}", cost), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::Monthly(total_energy) => {
            let total_energy = total_energy.get::<kilowatt_hour>();
            let title = match center_string("Monthly (kWh)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.3}", total_energy), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::MonthlyCost(cost) => {
            let title = match center_string("Monthly (£)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.2}", cost), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::Yearly(total_energy) => {
            let total_energy = total_energy.get::<kilowatt_hour>();
            let title = match center_string("Yearly (kWh)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.3}", total_energy), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::YearlyCost(cost) => {
            let title = match center_string("Yearly (£)", COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let value = match center_string(&format!("{:.2}", cost), COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, value]
        }
        ScreenData::Message(screen_message) => {
            let (title, content) = match screen_message {
                ScreenMessage::Custom { title, content } => (title, content),
                ScreenMessage::Error(err) => (&"Error".to_owned(), err),
            };
            let title = match center_string(title, COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            let content = match center_string(content, COLS) {
                Ok(s) => s,
                Err(err) => format!("Err: {}", err),
            };
            vec![title, content]
        }
    };

    for (row, line) in lines.iter().enumerate().take(ROWS) {
        for (col, ch) in line.chars().enumerate().take(COLS) {
            char_array[row][col] = ch;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]

    fn test_center_even_width() {
        let s = "abc";
        let result = center_string(s, 8).unwrap();
        assert_eq!(result, "  abc   "); // 2 left, 3 right
        assert_eq!(result.len(), 8);

        let result2 = center_string(s, 10).unwrap();
        assert_eq!(result2, "   abc    "); // 3 left, 4 right
        assert_eq!(result2.len(), 10);
    }

    #[test]
    fn test_center_odd_width() {
        let s = "abc";
        let result = center_string(s, 7).unwrap();
        assert_eq!(result, "  abc  "); // 2 left, 2 right
        assert_eq!(result.len(), 7);

        let result2 = center_string(s, 9).unwrap();
        assert_eq!(result2, "   abc   "); // 3 left, 3 right
        assert_eq!(result2.len(), 9);
    }

    #[test]
    fn test_center_exact_width() {
        let s = "abcdef";
        let result = center_string(s, 6).unwrap();
        assert_eq!(result, "abcdef");
    }

    #[test]
    fn test_center_smaller_width() {
        let s = "abcdef";
        let result = center_string(s, 3);
        assert_eq!(
            result,
            Err(super::CenterError::TooWide {
                string_len: 6,
                width: 3
            })
        );
    }

    #[test]
    fn test_center_empty_string() {
        let s = "";
        let result = center_string(s, 4).unwrap();
        assert_eq!(result, "    ");
    }

    #[test]
    fn test_error_too_wide() {
        let s = "abcdefg";
        let result = center_string(s, 5);
        assert_eq!(
            result,
            Err(super::CenterError::TooWide {
                string_len: 7,
                width: 5
            })
        );
    }
}
