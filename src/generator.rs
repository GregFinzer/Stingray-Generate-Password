use crate::dictionary::Dictionary;
use crate::options::{Limits, Options, Position, Style};
use crate::syllables::{self, pick};
use rand::{Rng, seq::SliceRandom};

const POPULAR: Limits = Limits(3, 9);
const NONSENSE: Limits = Limits(3, 16);
const DIGITS: &[char] = &['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

struct Plan {
    words: usize,
    totals: Vec<usize>,
}

pub(crate) struct Generator<'a> {
    options: &'a Options,
    dictionary: &'a Dictionary,
    plans: Vec<Plan>,
    symbols: Vec<char>,
}

impl Limits {
    fn pick(self) -> usize {
        rand::rng().random_range(self.0..=self.1)
    }

    // Reserve room for the next group before sampling this one.
    fn reserve(self, total: Limits, next: Limits) -> Self {
        Self(
            self.0.max(total.0.saturating_sub(next.1)),
            self.1.min(total.1 - next.0),
        )
    }
}

impl Options {
    fn plans(&self, dictionary: &Dictionary) -> Vec<Plan> {
        let specials = self.available_specials();
        let required = self.length.0.saturating_sub(self.numbers.1 + specials.1);
        let minimum = required.max(self.lowercase.0 + self.uppercase.0);
        let Some(maximum) = self.length.1.checked_sub(self.numbers.0 + specials.0) else {
            return Vec::new();
        };
        let counts = if self.style == Style::Unreadable {
            0..=0
        } else {
            self.words.0.max(self.uppercase.0)..=self.words.1.min(self.uppercase.1)
        };
        let mut plans = Vec::new();
        for words in counts {
            let start = minimum.max(words + self.lowercase.0);
            let upper_limit = if self.style == Style::Unreadable {
                self.uppercase.1
            } else {
                words
            };
            let maximum = maximum.min(upper_limit + self.lowercase.1);
            let totals: Vec<_> = (start..=maximum)
                .filter(|&n| match self.style {
                    Style::Unreadable => true,
                    Style::AllWords => dictionary.can_make(words, n),
                    Style::PopularWords => (words * POPULAR.0..=words * POPULAR.1).contains(&n),
                    Style::ReadableNonsense => {
                        (words * NONSENSE.0..=words * NONSENSE.1).contains(&n)
                    }
                })
                .collect();
            if !totals.is_empty() {
                plans.push(Plan { words, totals });
            }
        }
        plans
    }
}

impl<'a> Generator<'a> {
    /// # Errors
    /// Rejects invalid ranges and combinations with no feasible password.
    pub fn new(options: &'a Options, dictionary: &'a Dictionary) -> Result<Self, String> {
        options.validate()?;
        let plans = options.plans(dictionary);
        if plans.is_empty() {
            return Err(
                "The counts cannot fit this length. Check word lengths, case and character counts."
                    .into(),
            );
        }
        Ok(Self {
            options,
            dictionary,
            plans,
            symbols: options.symbols.chars().collect(),
        })
    }

    pub fn generate(&self) -> String {
        let mut output = String::new();
        for index in 0..self.options.count {
            if index > 0 {
                output.push('\n');
            }
            self.append_password(&mut output);
        }
        output
    }

    fn append_password(&self, output: &mut String) {
        let options = self.options;
        let plan = pick(&self.plans);
        let total = *pick(&plan.totals);
        let letters = self.letters(total, plan.words);
        let extra = Limits(
            options.length.0.saturating_sub(total),
            options.length.1 - total,
        );
        let specials = options.available_specials();
        let numbers = options.numbers.reserve(extra, specials).pick();
        let symbols = specials.reserve(extra, Limits(numbers, numbers)).pick();
        let gaps = Gaps::new(&letters, options.style);
        let mut inserts = vec![String::new(); total + 1];
        for _ in 0..numbers {
            inserts[gaps.choose(options.number_position)].push(*pick(DIGITS));
        }
        for _ in 0..symbols {
            inserts[gaps.choose(options.special_position)].push(*pick(&self.symbols));
        }
        for (index, letter) in letters.chars().enumerate() {
            output.push_str(&inserts[index]);
            output.push(letter);
        }
        output.push_str(&inserts[total]);
    }

    fn letters(&self, total: usize, words: usize) -> String {
        if self.options.style == Style::Unreadable {
            let upper = self.options.uppercase;
            let count = upper
                .reserve(Limits(total, total), self.options.lowercase)
                .pick();
            let mut letters = Vec::with_capacity(total);
            for index in 0..total {
                let letter = rand::rng().random_range(b'a'..=b'z') as char;
                letters.push(if index < count {
                    letter.to_ascii_uppercase()
                } else {
                    letter
                });
            }
            letters.shuffle(&mut rand::rng());
            return letters.into_iter().collect();
        }
        let mut letters = String::with_capacity(total);
        for remaining in (0..words).rev() {
            let mut word = self.word(total - letters.len(), remaining);
            word[..1].make_ascii_uppercase();
            letters.push_str(&word);
        }
        letters
    }

    fn word(&self, available: usize, remaining: usize) -> String {
        let style = self.options.style;
        let length = if style == Style::AllWords {
            *pick(&self.dictionary.choices(remaining, available))
        } else {
            let range = if style == Style::PopularWords {
                POPULAR
            } else {
                NONSENSE
            };
            let rest = Limits(range.0 * remaining, range.1 * remaining);
            range.reserve(Limits(available, available), rest).pick()
        };
        if style != Style::ReadableNonsense {
            return pick(self.dictionary.words(style, length)).clone();
        }
        loop {
            let word = syllables::build(length);
            if !self.dictionary.contains(Style::AllWords, &word) {
                return word;
            }
        }
    }
}

struct Gaps {
    positions: Vec<usize>,
    length: usize,
}

impl Gaps {
    fn new(letters: &str, style: Style) -> Self {
        let mut positions = vec![0];
        for (i, letter) in letters.bytes().enumerate().skip(1) {
            if style == Style::Unreadable || letter.is_ascii_uppercase() {
                positions.push(i);
            }
        }
        if !letters.is_empty() {
            positions.push(letters.len());
        }
        Self {
            positions,
            length: letters.len(),
        }
    }

    fn fixed(&self, position: Position) -> Option<usize> {
        match position {
            Position::Left => Some(0),
            Position::Right => Some(self.length),
            Position::Center if self.positions.len() == 2 => Some(self.length / 2),
            Position::Center => Some(self.positions[self.positions.len() / 2]),
            Position::Random => None,
        }
    }

    fn choose(&self, position: Position) -> usize {
        self.fixed(position)
            .unwrap_or_else(|| *pick(&self.positions))
    }
}

impl Generator<'_> {
    /// # Errors
    /// Returns the first rule the candidate fails.
    pub fn check(&self, password: &str) -> Result<(), &'static str> {
        let options = self.options;
        let length = password.encode_utf16().count();
        if !options.length.contains(length) {
            return Err("Password length is outside the selected range.");
        }
        let letters: String = password.chars().filter(char::is_ascii_alphabetic).collect();
        let upper = letters.bytes().filter(u8::is_ascii_uppercase).count();
        let numbers = password.bytes().filter(u8::is_ascii_digit).count();
        if !options.numbers.contains(numbers) {
            return Err("Number count is outside the selected range.");
        }
        if !options
            .available_specials()
            .contains(length - letters.len() - numbers)
        {
            return Err("Special character count is outside the selected range.");
        }
        if !options.uppercase.contains(upper) {
            return Err("Uppercase count is outside the selected range.");
        }
        if letters.len() - upper < options.lowercase.0 {
            return Err("Too few lowercase letters.");
        }
        if letters.len() - upper > options.lowercase.1 {
            return Err("Too many lowercase letters.");
        }
        self.check_positions(password, &letters)?;
        self.check_words(&letters, upper)
    }

    fn check_positions(&self, password: &str, letters: &str) -> Result<(), &'static str> {
        let gaps = Gaps::new(letters, self.options.style);
        let mut gap = 0;
        for c in password.chars() {
            if c.is_ascii_alphabetic() {
                gap += 1;
                continue;
            }
            let (position, error) = if c.is_ascii_digit() {
                (self.options.number_position, "Check the number position.")
            } else if self.symbols.contains(&c) {
                (
                    self.options.special_position,
                    "Check the special character position.",
                )
            } else {
                return Err("The password contains a character outside the allowed set.");
            };
            if gaps.fixed(position).is_some_and(|expected| expected != gap) {
                return Err(error);
            }
        }
        Ok(())
    }

    fn check_words(&self, letters: &str, upper: usize) -> Result<(), &'static str> {
        let style = self.options.style;
        if style == Style::Unreadable {
            return Ok(());
        }
        if !letters.starts_with(|c: char| c.is_ascii_uppercase()) {
            return Err("Each word must start with a capital letter.");
        }
        if !self.options.words.contains(upper) {
            return Err("Word count is outside the selected range.");
        }
        let mut start = 0;
        for end in 1..=letters.len() {
            if end < letters.len() && letters.as_bytes()[end].is_ascii_lowercase() {
                continue;
            }
            let word = letters[start..end].to_ascii_lowercase();
            let known = self.dictionary.contains(style, &word);
            let valid = if style == Style::ReadableNonsense {
                NONSENSE.contains(word.len()) && syllables::pronounceable(&word) && !known
            } else {
                known
            };
            if !valid {
                return Err("A word does not match the selected word style.");
            }
            start = end;
        }
        Ok(())
    }
}
