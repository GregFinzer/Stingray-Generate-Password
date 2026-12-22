#![allow(non_snake_case)]

use super::*;

/// Rejects empty entries and words containing anything outside lowercase ASCII.
#[test]
fn Should_Reject_Invalid_Dictionary_Entries() {
    for entry in ["", "Apple", "two words", "café", "word1", "a-b"] {
        // Arrange
        let entries = ["apple", entry].into_iter().map(str::to_owned);

        // Act
        let result = group(entries);

        // Assert
        assert_eq!(
            result.unwrap_err().kind(),
            io::ErrorKind::InvalidData,
            "{entry}"
        );
    }
}

/// Requires popular words for every length from three through nine and longer English words.
#[test]
fn Should_Reject_Incomplete_Or_Oversized_Dictionary_Groups() {
    // Arrange
    let popular = "aaa\nbbbb\nccccc\ndddddd\neeeeeee\nffffffff\nggggggggg";
    let long = "abcdefghij";
    let oversized = format!("{popular}\n{long}");
    let cases = [
        ("aaa", long),
        ("aaa\nggggggggg", long),
        (oversized.as_str(), long),
        (popular, "short"),
    ];

    // Act
    let errors = cases.map(|(common, english)| {
        Dictionary::from_lists(common, english)
            .err()
            .map(|e| e.kind())
    });

    // Assert
    assert_eq!(errors, [Some(io::ErrorKind::InvalidData); 4]);
}
