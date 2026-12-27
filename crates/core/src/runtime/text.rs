//! Immutable text that knows how many characters it has.

use std::fmt;
use std::ops::Range;

/// The character count makes `bahat` instant and tells whether the text is
/// plain ASCII, where the position of a character is also its byte offset.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Text {
    content: String,
    length: usize,
}

impl Text {
    pub fn as_str(&self) -> &str {
        &self.content
    }

    /// Number of characters (Unicode code points).
    pub fn length(&self) -> usize {
        self.length
    }

    pub fn push(&mut self, other: &Text) {
        self.content.push_str(&other.content);
        self.length += other.length;
    }

    pub fn character(&self, position: usize) -> Option<char> {
        if self.is_ascii() {
            self.content
                .as_bytes()
                .get(position)
                .map(|b| char::from(*b))
        } else {
            self.content.chars().nth(position)
        }
    }

    /// The characters in `range`, which must lie within the text.
    pub fn slice(&self, range: Range<usize>) -> Text {
        Text {
            length: range.len(),
            content: self.content[self.offset(range.start)..self.offset(range.end)].into(),
        }
    }

    fn is_ascii(&self) -> bool {
        self.length == self.content.len()
    }

    fn offset(&self, position: usize) -> usize {
        if self.is_ascii() {
            return position;
        }
        self.content
            .char_indices()
            .nth(position)
            .map_or(self.content.len(), |(offset, _)| offset)
    }
}

impl<T: Into<String>> From<T> for Text {
    fn from(content: T) -> Self {
        let content = content.into();
        Text {
            length: content.chars().count(),
            content,
        }
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.content)
    }
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.content, f)
    }
}
