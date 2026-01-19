//! Word definition and synonym lookup library.

pub mod data;
pub mod interactive;
pub mod wordlist;

use data::WORDNET;

/// Order for displaying parts of speech.
const POS_ORDER: &[&str] = &["noun", "verb", "adjective", "adverb"];

/// Look up and print definitions for a word.
pub fn lookup_definition(word: &str) {
    let word_lower = word.to_lowercase();

    match WORDNET.get_definitions(&word_lower) {
        Some(by_pos) if !by_pos.is_empty() => {
            println!("Word: {}", word);

            // Print in consistent order
            for pos in POS_ORDER {
                if let Some(defs) = by_pos.get(*pos) {
                    println!("\n{}:", pos);
                    for def in defs {
                        println!("- {}", def.definition);
                        if let Some(example) = &def.example {
                            println!("  Example: {}", example);
                        }
                    }
                }
            }

            // Print any other POS not in the standard order
            for (pos, defs) in by_pos {
                if !POS_ORDER.contains(&pos.as_str()) {
                    println!("\n{}:", pos);
                    for def in defs {
                        println!("- {}", def.definition);
                        if let Some(example) = &def.example {
                            println!("  Example: {}", example);
                        }
                    }
                }
            }
        }
        _ => {
            println!("Word not found.");
        }
    }
}

/// Look up and print synonyms for a word.
pub fn lookup_synonyms(word: &str) {
    let word_lower = word.to_lowercase();

    match WORDNET.get_synonyms(&word_lower) {
        Some(by_pos) if !by_pos.is_empty() => {
            // Check if there are any synonyms at all
            let has_synonyms = by_pos.values().any(|v| !v.is_empty());
            if !has_synonyms {
                println!("Word: {}", word);
                println!("No synonyms found.");
                return;
            }

            println!("Word: {}", word);

            // Print in consistent order
            for pos in POS_ORDER {
                if let Some(syns) = by_pos.get(*pos) {
                    if !syns.is_empty() {
                        println!("\n{}:", pos);
                        println!("{}", syns.join(", "));
                    }
                }
            }

            // Print any other POS not in the standard order
            for (pos, syns) in by_pos {
                if !POS_ORDER.contains(&pos.as_str()) && !syns.is_empty() {
                    println!("\n{}:", pos);
                    println!("{}", syns.join(", "));
                }
            }
        }
        _ => {
            // Check if the word exists in definitions but has no synonyms
            if WORDNET.get_definitions(&word_lower).is_some() {
                println!("Word: {}", word);
                println!("No synonyms found.");
            } else {
                println!("Word not found.");
            }
        }
    }
}
