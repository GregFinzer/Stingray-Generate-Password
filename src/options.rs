use serde::{Deserialize, Serialize};
use unicode_categories::UnicodeCategories;

pub(crate) const LENGTH_LIMIT: usize = 1024;
const BATCH_LIMIT: usize = 10_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum Style {
    AllWords,
    PopularWords,
    ReadableNonsense,
    Unreadable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum Position {
    Center,
    Left,
    Random,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) struct Limits(pub usize, pub usize);

impl Limits {
    pub fn contains(self, value: usize) -> bool {
        (self.0..=self.1).contains(&value)
    }

    fn validate(self, label: &str, minimum: usize) -> Result<(), String> {
        if self.0 < minimum || self.1 < minimum || self.0.max(self.1) > LENGTH_LIMIT {
            return Err(format!(
                "{label} must be between {minimum} and {LENGTH_LIMIT}."
            ));
        }
        if self.0 > self.1 {
            return Err(format!("{label} maximum must be at least the minimum."));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) struct Options {
    pub length: Limits,
    pub numbers: Limits,
    pub specials: Limits,
    pub uppercase: Limits,
    pub lowercase: usize,
    pub words: Limits,
    pub symbols: String,
    pub count: usize,
    pub style: Style,
    pub number_position: Position,
    pub special_position: Position,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            length: Limits(15, 20),
            numbers: Limits(2, 2),
            specials: Limits(1, 1),
            uppercase: Limits(1, LENGTH_LIMIT),
            lowercase: 1,
            words: Limits(2, 3),
            symbols: "@!$%+/=~".into(),
            count: 100,
            style: Style::ReadableNonsense,
            number_position: Position::Random,
            special_position: Position::Random,
        }
    }
}

impl Options {
    pub fn available_specials(&self) -> Limits {
        if self.symbols.is_empty() {
            Limits(0, 0)
        } else {
            self.specials
        }
    }

    /// # Errors
    /// Returns the first out-of-range setting or invalid symbol set.
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=BATCH_LIMIT).contains(&self.count) {
            return Err(format!(
                "Passwords to generate must be between 1 and {BATCH_LIMIT}."
            ));
        }
        Limits(self.lowercase, self.lowercase).validate("Minimum lowercase", 0)?;
        self.length.validate("Length", 1)?;
        self.numbers.validate("Numbers", 0)?;
        self.specials.validate("Special characters", 0)?;
        self.uppercase.validate("Uppercase letters", 0)?;
        self.words
            .validate("Words", usize::from(self.style != Style::Unreadable))?;
        if self.symbols.is_empty() && self.specials.0 > 0 {
            return Err("Enter valid special characters or set their minimum to zero.".into());
        }
        for symbol in self.symbols.chars() {
            if symbol.len_utf16() != 1 || !(symbol.is_punctuation() || symbol.is_symbol()) {
                return Err(
                    "Special characters must be punctuation or symbols without spaces.".into(),
                );
            }
        }
        Ok(())
    }
}
