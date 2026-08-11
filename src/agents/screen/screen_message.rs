use serde::{
    Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::SerializeStruct,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenMessage<const WIDTH: usize = 16, const HEIGHT: usize = 2> {
    buffer: [[char; WIDTH]; HEIGHT],
}

#[derive(Deserialize)]
struct ScreenMessageWire {
    title: String,
    content: Vec<String>,
}

impl<const WIDTH: usize, const HEIGHT: usize> Serialize for ScreenMessage<WIDTH, HEIGHT> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let title = row_to_string(self.title());
        let content: Vec<String> = self.content().iter().map(row_to_string).collect();
        let mut message = serializer.serialize_struct("ScreenMessage", 2)?;
        message.serialize_field("title", &title)?;
        message.serialize_field("content", &content)?;
        message.end()
    }
}

impl<'de, const WIDTH: usize, const HEIGHT: usize> Deserialize<'de>
    for ScreenMessage<WIDTH, HEIGHT>
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let message = ScreenMessageWire::deserialize(deserializer)?;
        Self::builder()
            .title(message.title)
            .content(message.content)
            .build()
            .map_err(D::Error::custom)
    }
}

impl<const WIDTH: usize, const HEIGHT: usize> ScreenMessage<WIDTH, HEIGHT> {
    pub const MAX_WIDTH: usize = WIDTH;
    pub const HEIGHT: usize = HEIGHT;

    #[must_use]
    pub fn builder() -> ScreenMessageBuilder<WIDTH, HEIGHT> {
        ScreenMessageBuilder::default()
    }

    #[must_use]
    pub fn error_builder() -> ScreenMessageBuilder<WIDTH, HEIGHT> {
        ScreenMessageBuilder::default().title("Error")
    }

    #[must_use]
    pub const fn title(&self) -> &[char; WIDTH] {
        &self.buffer[0]
    }

    #[must_use]
    pub fn content(&self) -> &[[char; WIDTH]] {
        &self.buffer[1..]
    }

    #[must_use]
    pub const fn buffer(&self) -> &[[char; WIDTH]; HEIGHT] {
        &self.buffer
    }

    pub(crate) const fn from_buffer(buffer: [[char; WIDTH]; HEIGHT]) -> Self {
        Self { buffer }
    }

    /// Centers a string within this message's display width.
    pub fn center_string(value: &str) -> Result<String, CenterError> {
        let string_len = value.chars().count();
        if string_len > WIDTH {
            return Err(CenterError::TooWide {
                string_len,
                width: WIDTH,
            });
        }

        let total_padding = WIDTH - string_len;
        let left = total_padding / 2;
        let right = total_padding - left;
        Ok(format!(
            "{}{}{}",
            " ".repeat(left),
            value,
            " ".repeat(right)
        ))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CenterError {
    TooWide { string_len: usize, width: usize },
}

impl std::fmt::Display for CenterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooWide { string_len, width } => write!(f, "{string_len}>{width}"),
        }
    }
}

impl std::error::Error for CenterError {}

#[derive(Debug, Default)]
pub struct ScreenMessageBuilder<const WIDTH: usize, const HEIGHT: usize> {
    title: Option<String>,
    content: Vec<String>,
}

impl<const WIDTH: usize, const HEIGHT: usize> ScreenMessageBuilder<WIDTH, HEIGHT> {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn content<I, S>(mut self, content: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.content = content.into_iter().map(Into::into).collect();
        self
    }

    pub fn build(self) -> Result<ScreenMessage<WIDTH, HEIGHT>, ScreenMessageBuildError> {
        let title = self.title.ok_or(ScreenMessageBuildError::MissingTitle)?;
        if self.content.is_empty() {
            return Err(ScreenMessageBuildError::MissingContent);
        }
        let max_content_rows = HEIGHT.saturating_sub(1);
        if self.content.len() > max_content_rows {
            return Err(ScreenMessageBuildError::TooManyContentRows {
                rows: self.content.len(),
                max_rows: max_content_rows,
            });
        }

        validate_message_field::<WIDTH>("title", &title)?;
        for content in &self.content {
            validate_message_field::<WIDTH>("content", content)?;
        }

        let mut content = self.content.into_iter();
        let rows = std::array::from_fn(|row| {
            if row == 0 {
                title.clone()
            } else {
                content.next().unwrap_or_default()
            }
        });
        let buffer = rows
            .each_ref()
            .map(|row| center_row::<WIDTH>(row).expect("message rows were validated above"));

        Ok(ScreenMessage { buffer })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenMessageBuildError {
    MissingTitle,
    MissingContent,
    TooManyContentRows {
        rows: usize,
        max_rows: usize,
    },
    TooWide {
        field: &'static str,
        width: usize,
        max_width: usize,
    },
}

impl ScreenMessageBuildError {
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::MissingTitle => "MissingTitle",
            Self::MissingContent => "MissingContent",
            Self::TooManyContentRows { .. } => "TooManyRows",
            Self::TooWide { .. } => "TooWide",
        }
    }
}

impl std::fmt::Display for ScreenMessageBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingTitle => write!(f, "screen message title is required"),
            Self::MissingContent => write!(f, "screen message content is required"),
            Self::TooManyContentRows { rows, max_rows } => write!(
                f,
                "screen message has {rows} content rows; maximum is {max_rows}"
            ),
            Self::TooWide {
                field,
                width,
                max_width,
            } => write!(
                f,
                "screen message {field} is {width} characters wide; maximum is {max_width}"
            ),
        }
    }
}

impl std::error::Error for ScreenMessageBuildError {}

fn validate_message_field<const WIDTH: usize>(
    field: &'static str,
    value: &str,
) -> Result<(), ScreenMessageBuildError> {
    let width = value.chars().count();
    if width > WIDTH {
        return Err(ScreenMessageBuildError::TooWide {
            field,
            width,
            max_width: WIDTH,
        });
    }
    Ok(())
}

fn center_row<const WIDTH: usize>(value: &str) -> Result<[char; WIDTH], CenterError> {
    let centered = ScreenMessage::<WIDTH>::center_string(value)?;
    let mut chars = centered.chars();
    Ok(std::array::from_fn(|_| chars.next().unwrap_or(' ')))
}

fn row_to_string<const WIDTH: usize>(row: &[char; WIDTH]) -> String {
    row.iter().collect::<String>().trim().to_owned()
}
