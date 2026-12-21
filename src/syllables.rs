use rand::Rng;
use rand::seq::IndexedRandom;

const ONSETS: &[u8] = b"bcdfghjklmnprstvwz";
const VOWELS: &[u8] = b"aeiou";
const ENDINGS: &[u8] = b"bdfgklmnprstxz";
const CLUSTERS: &[&str] = &[
    "bl", "br", "ch", "cl", "cr", "dr", "fl", "fr", "gl", "gr", "pl", "pr", "sh", "sk", "sl", "sm",
    "sn", "sp", "st", "tr",
];

pub(crate) fn pick<T>(values: &[T]) -> &T {
    values
        .choose(&mut rand::rng())
        .expect("validated choices are nonempty")
}

pub(crate) fn build(length: usize) -> String {
    let mut word = String::with_capacity(length);
    while length - word.len() >= 2 {
        if length - word.len() > 3 && rand::rng().random_bool(0.5) {
            word.push_str(pick(CLUSTERS));
        } else {
            word.push(*pick(ONSETS) as char);
        }
        word.push(*pick(VOWELS) as char);
    }
    if word.len() < length {
        word.push(*pick(ENDINGS) as char);
    }
    word
}

/// The checker supplies only lowercase ASCII letters.
pub(crate) fn pronounceable(mut word: &str) -> bool {
    while word.len() >= 2 {
        let bytes = word.as_bytes();
        if ONSETS.contains(&bytes[0]) && VOWELS.contains(&bytes[1]) {
            word = &word[2..];
        } else if bytes.len() >= 3 && CLUSTERS.contains(&&word[..2]) && VOWELS.contains(&bytes[2]) {
            word = &word[3..];
        } else {
            return false;
        }
    }
    word.is_empty() || ENDINGS.contains(&word.as_bytes()[0])
}
