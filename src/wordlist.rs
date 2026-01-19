//! Wordlist functions for validation and completion.

pub use crate::data::NextCharOption;
use crate::data::WORDNET;

/// Check if a word exists in the wordlist using binary search. O(log n).
pub fn is_valid_word(word: &str) -> bool {
    WORDNET.is_valid_word(word)
}

/// Find words that start with the given prefix using binary search.
pub fn find_completions(prefix: &str, limit: usize) -> Vec<&'static str> {
    WORDNET.find_completions(prefix, limit)
}

/// Find next character options for a prefix with counts and completion status.
pub fn find_next_chars(prefix: &str) -> Vec<NextCharOption> {
    WORDNET.find_next_chars(prefix)
}
