//! Interactive mode with tab completion using rustyline.

use crate::wordlist::{find_completions, find_next_chars, is_valid_word};
use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Editor, Helper, Result};
use std::borrow::Cow;

/// Helper that provides completion and highlighting for word lookup.
struct WordHelper;

impl Completer for WordHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> Result<(usize, Vec<Pair>)> {
        let prefix = &line[..pos];
        let completions = find_completions(prefix, 50);

        let pairs: Vec<Pair> = completions
            .into_iter()
            .map(|s| Pair {
                display: s.to_string(),
                replacement: s.to_string(),
            })
            .collect();

        Ok((0, pairs))
    }
}

impl Highlighter for WordHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        if is_valid_word(line.trim()) {
            // Green color for valid words
            Cow::Owned(format!("\x1b[32m{}\x1b[0m", line))
        } else {
            Cow::Borrowed(line)
        }
    }

    fn highlight_char(&self, _line: &str, _pos: usize, _forced: bool) -> bool {
        true // Always re-highlight
    }

    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        // Dim the hint text (ANSI escape code 2 = dim/faint)
        Cow::Owned(format!("\x1b[2m{}\x1b[0m", hint))
    }
}

impl Hinter for WordHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Option<String> {
        // Only hint when cursor is at the end of the line
        if pos < line.len() {
            return None;
        }

        let prefix = line.trim();
        if prefix.is_empty() {
            return None;
        }

        // Get completions for inline hint (Tab completion)
        let completions = find_completions(prefix, 1);

        // Get next character options for display
        let next_chars = find_next_chars(prefix);

        if completions.is_empty() && next_chars.is_empty() {
            return None;
        }

        let mut hint = String::new();

        // First line: inline suffix of first match (for Tab completion)
        if let Some(first) = completions.first() {
            if first.len() > prefix.len() {
                hint.push_str(&first[prefix.len()..]);
            }
        }

        // Next character options with counts (vertical list)
        if !next_chars.is_empty() {
            hint.push('\n');
            for opt in &next_chars {
                if opt.completes_word {
                    // Green for characters that complete a word
                    hint.push_str(&format!("  \x1b[32m{}\x1b[0m\x1b[2m ({})\n", opt.char, opt.count));
                } else {
                    hint.push_str(&format!("  {} ({})\n", opt.char, opt.count));
                }
            }
        }

        if hint.is_empty() {
            None
        } else {
            Some(hint)
        }
    }
}

impl Validator for WordHelper {}

impl Helper for WordHelper {}

/// Run an interactive loop with tab completion.
pub fn interactive_mode<F>(lookup_func: F, prompt: &str, title: &str)
where
    F: Fn(&str),
{
    let mut rl = Editor::new().expect("Failed to create editor");
    rl.set_helper(Some(WordHelper));

    println!("{} - Interactive Mode", title);
    println!("Type a word and press Tab for suggestions. Ctrl+D to exit.\n");

    loop {
        match rl.readline(prompt) {
            Ok(line) => {
                let word = line.trim();
                if !word.is_empty() {
                    lookup_func(word);
                    println!(); // Blank line after output
                }
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("\nGoodbye!");
                break;
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("\nGoodbye!");
                break;
            }
            Err(err) => {
                eprintln!("Error: {:?}", err);
                break;
            }
        }
    }
}
