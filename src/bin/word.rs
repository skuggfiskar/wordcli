//! Word definition lookup CLI.

use clap::Parser;
use word::{interactive, lookup_definition};

#[derive(Parser)]
#[command(name = "word")]
#[command(about = "Look up word definitions")]
struct Args {
    /// Word to look up (omit for interactive mode)
    word: Option<String>,
}

fn main() {
    let args = Args::parse();

    match args.word {
        Some(word) => lookup_definition(&word),
        None => interactive::interactive_mode(lookup_definition, "word> ", "Word Lookup"),
    }
}
