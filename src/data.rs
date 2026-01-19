//! WordNet data structures and loading.

use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A next-character completion option with count and completion status.
#[derive(Debug, Clone)]
pub struct NextCharOption {
    pub char: char,
    pub count: usize,
    pub completes_word: bool,
}

/// A single definition entry with optional example.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Definition {
    pub definition: String,
    #[serde(default)]
    pub example: Option<String>,
}

/// All WordNet data bundled together.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordNetData {
    /// word -> pos -> definitions
    pub definitions: HashMap<String, HashMap<String, Vec<Definition>>>,
    /// word -> pos -> synonyms
    pub synonyms: HashMap<String, HashMap<String, Vec<String>>>,
    /// Sorted list of single words for completion
    pub wordlist: Vec<String>,
}

// Embed compressed data at compile time
const COMPRESSED_DATA: &[u8] = include_bytes!("../data/wordnet.bin");

lazy_static! {
    /// Global WordNet data, decompressed and deserialized on first access.
    pub static ref WORDNET: WordNetData = load_wordnet_data();
}

fn load_wordnet_data() -> WordNetData {
    let decompressed = lz4_flex::decompress_size_prepended(COMPRESSED_DATA)
        .expect("Failed to decompress WordNet data");
    bincode::deserialize(&decompressed).expect("Failed to deserialize WordNet data")
}

impl WordNetData {
    /// Get definitions for a word, grouped by part of speech.
    pub fn get_definitions(&self, word: &str) -> Option<&HashMap<String, Vec<Definition>>> {
        self.definitions.get(&word.to_lowercase())
    }

    /// Get synonyms for a word, grouped by part of speech.
    pub fn get_synonyms(&self, word: &str) -> Option<&HashMap<String, Vec<String>>> {
        self.synonyms.get(&word.to_lowercase())
    }

    /// Check if a word exists in the wordlist.
    pub fn is_valid_word(&self, word: &str) -> bool {
        if word.is_empty() {
            return false;
        }
        let word_lower = word.to_lowercase();
        self.wordlist.binary_search(&word_lower).is_ok()
    }

    /// Find completions for a prefix using binary search.
    pub fn find_completions(&self, prefix: &str, limit: usize) -> Vec<&str> {
        if prefix.is_empty() {
            return vec![];
        }

        let prefix_lower = prefix.to_lowercase();
        let start = match self.wordlist.binary_search(&prefix_lower) {
            Ok(i) => i,
            Err(i) => i,
        };

        // Collect more candidates than needed for reordering
        let mut candidates: Vec<&str> = self.wordlist[start..]
            .iter()
            .take_while(|w| w.starts_with(&prefix_lower))
            .take(limit * 4)
            .map(|s| s.as_str())
            .collect();

        // Sort: words without dashes first, then alphabetically within each group
        candidates.sort_by_key(|w| (w.contains('-'), *w));

        candidates.into_iter().take(limit).collect()
    }

    /// Find next character options for a prefix with counts and completion status.
    pub fn find_next_chars(&self, prefix: &str) -> Vec<NextCharOption> {
        if prefix.is_empty() {
            return vec![];
        }

        let prefix_lower = prefix.to_lowercase();
        let prefix_len = prefix_lower.len();

        let start = match self.wordlist.binary_search(&prefix_lower) {
            Ok(i) => i,
            Err(i) => i,
        };

        // Collect all words matching the prefix
        let matches: Vec<&str> = self.wordlist[start..]
            .iter()
            .take_while(|w| w.starts_with(&prefix_lower))
            .map(|s| s.as_str())
            .collect();

        if matches.is_empty() {
            return vec![];
        }

        // Group by next character
        let mut char_counts: std::collections::HashMap<char, (usize, bool)> =
            std::collections::HashMap::new();

        for word in matches {
            if word.len() == prefix_len {
                // Exact match - no next char, but prefix itself is a word
                continue;
            }

            let next_char = word[prefix_len..].chars().next().unwrap();
            let entry = char_counts.entry(next_char).or_insert((0, false));
            entry.0 += 1;

            // Check if prefix + next_char forms a complete word
            if word.len() == prefix_len + next_char.len_utf8() {
                entry.1 = true;
            }
        }

        // Convert to sorted vec
        let mut options: Vec<NextCharOption> = char_counts
            .into_iter()
            .map(|(c, (count, completes))| NextCharOption {
                char: c,
                count,
                completes_word: completes,
            })
            .collect();

        options.sort_by_key(|o| o.char);
        options
    }
}
