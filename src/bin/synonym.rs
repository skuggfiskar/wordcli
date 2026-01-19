//! Synonym lookup CLI.

use clap::Parser;
use word::{interactive, lookup_synonyms};

#[derive(Parser)]
#[command(name = "synonym")]
#[command(about = "Look up word synonyms")]
struct Args {
    /// Word to look up (omit for interactive mode)
    word: Option<String>,
}

fn main() {
    let args = Args::parse();

    match args.word {
        Some(word) => lookup_synonyms(&word),
        None => interactive::interactive_mode(lookup_synonyms, "synonym> ", "Synonym Lookup"),
    }
}
