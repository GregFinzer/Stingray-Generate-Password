use crate::options::{LENGTH_LIMIT, Style};
use flate2::read::GzDecoder;
use std::io::{self, Read};

const POPULAR: &str = include_str!("../assets/Popular.txt");
const ENGLISH: &[u8] = include_bytes!("../assets/English.gz");

pub(crate) struct Dictionary {
    popular: Vec<Vec<String>>,
    english: Vec<Vec<String>>,
    lengths: Vec<usize>,
    possible: Vec<Vec<bool>>,
}

fn group(words: impl Iterator<Item = String>) -> io::Result<Vec<Vec<String>>> {
    let mut groups = vec![Vec::new()];
    for word in words {
        if word.is_empty() || !word.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if word.len() >= groups.len() {
            groups.resize_with(word.len() + 1, Vec::new);
        }
        groups[word.len()].push(word);
    }
    for group in &mut groups {
        group.sort_unstable();
        group.dedup();
    }
    Ok(groups)
}

impl Dictionary {
    /// # Errors
    /// Returns an I/O error if either embedded dictionary is invalid.
    pub fn load() -> io::Result<Self> {
        let mut text = String::new();
        GzDecoder::new(ENGLISH).read_to_string(&mut text)?;
        Self::from_lists(POPULAR, &text)
    }

    fn from_lists(popular_words: &str, text: &str) -> io::Result<Self> {
        let popular = group(popular_words.lines().map(str::to_owned))?;
        let words = text.lines().chain(popular_words.lines());
        let english = group(words.map(str::to_ascii_lowercase))?;
        if popular.len() != 10 || popular[3..].iter().any(Vec::is_empty) || english.len() <= 10 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let lengths: Vec<_> = (1..english.len())
            .filter(|&n| !english[n].is_empty())
            .collect();
        let possible = reachable_lengths(&lengths);
        Ok(Self {
            popular,
            english,
            lengths,
            possible,
        })
    }

    pub fn words(&self, style: Style, length: usize) -> &[String] {
        let groups = if style == Style::PopularWords {
            &self.popular
        } else {
            &self.english
        };
        groups.get(length).map_or(&[], Vec::as_slice)
    }

    pub fn contains(&self, style: Style, word: &str) -> bool {
        self.words(style, word.len())
            .binary_search_by(|item| item.as_str().cmp(word))
            .is_ok()
    }

    pub fn can_make(&self, words: usize, letters: usize) -> bool {
        self.possible[words][letters]
    }

    pub fn choices(&self, remaining: usize, available: usize) -> Vec<usize> {
        self.lengths
            .iter()
            .copied()
            .filter(|&n| n <= available && self.can_make(remaining, available - n))
            .collect()
    }
}

// The English list has gaps near its longest words.
fn reachable_lengths(lengths: &[usize]) -> Vec<Vec<bool>> {
    let mut possible = vec![vec![false; LENGTH_LIMIT + 1]; LENGTH_LIMIT + 1];
    possible[0][0] = true;
    for count in 1..=LENGTH_LIMIT {
        for total in count..=LENGTH_LIMIT {
            possible[count][total] = lengths
                .iter()
                .any(|&n| n <= total && possible[count - 1][total - n]);
        }
    }
    possible
}

#[cfg(test)]
mod tests;
