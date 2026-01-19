# wordcli

## Overview

A command-line tool for looking up English word definitions and synonyms. Uses embedded WordNet data for fully offline lookups - no internet connection or external dependencies required.

![Screenshot](./documentation/images/screenshot.png)

The screenshot shows two usage modes:
1. **Direct lookup**: `word hello` returns definitions grouped by part of speech with examples
2. **Interactive mode**: Running `word` without arguments enters a REPL where you type partial words and press Tab to see possible next characters with match counts (e.g., typing "hell" shows that adding "e" leads to 11 words, adding "o" leads to 1 word)

## Features

- Look up English word definitions quickly from the command line
- Find synonyms for any word
- Fully offline with embedded WordNet data (single binary distribution)
- Interactive mode with tab completion
- Green highlighting for valid words in interactive mode
- Displays definitions grouped by part of speech with usage examples

## Installation

### From Source

1. Ensure Rust is installed ([rustup.rs](https://rustup.rs))

2. Clone this repository and build:

   ```bash
   git clone https://github.com/skuggfiskar/wordcli.git
   cd wordcli
   cargo build --release
   ```

3. The binaries will be at `target/release/word` and `target/release/synonym`

4. (Optional) Copy to a directory in your PATH:

   ```bash
   sudo cp target/release/word target/release/synonym /usr/local/bin/
   ```

## Usage

### Direct Lookup

```bash
# Look up a word definition
word hello

# Look up synonyms
synonym happy
```

### Interactive Mode

Run without arguments to enter interactive mode with tab completion:

```bash
word      # Interactive definition lookup
synonym   # Interactive synonym lookup
```

In interactive mode:
- Type a word and press Enter to look it up
- Press Tab for completion suggestions
- Valid words are highlighted in green as you type
- Press Ctrl+D to exit

## Examples

```
$ word hello
Word: hello

noun:
- an expression of greeting
  Example: every morning they exchanged polite hellos

$ synonym happy
Word: happy

adjective:
felicitous, glad, well-chosen
```

## Regenerating WordNet Data

The WordNet data is pre-computed and embedded in the binary. To regenerate it (requires Python with NLTK):

```bash
# Install NLTK and download WordNet
pip install nltk
python -c "import nltk; nltk.download('wordnet')"

# Generate JSON data from WordNet
python scripts/generate_data.py

# Convert to compressed binary format
cargo run --bin convert-data

# Rebuild with new data
cargo build --release
```

## Contributing

Feel free to fork the repository, make improvements, or customize the tool to suit your needs. Pull requests for improvements and bug fixes are welcome!
