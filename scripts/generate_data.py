#!/usr/bin/env python3
"""Generate WordNet data for Rust word tool.

Extracts definitions, synonyms, and wordlist from NLTK WordNet
and saves as JSON for Rust to convert to binary format.
"""

import json
import sys
from pathlib import Path
from collections import defaultdict

try:
    from nltk.corpus import wordnet
except ImportError:
    print("Error: NLTK not installed. Run: pip install nltk", file=sys.stderr)
    sys.exit(1)

OUTPUT_DIR = Path(__file__).parent.parent / "data"


def pos_to_name(pos):
    """Convert WordNet POS tag to readable name."""
    return {'n': 'noun', 'v': 'verb', 'a': 'adjective', 'r': 'adverb', 's': 'adjective'}.get(pos, pos)


def generate_wordnet_data():
    """Extract all WordNet data."""
    print("Extracting WordNet data...")

    words = {}  # word -> {pos -> [{definition, examples}]}
    synonyms = {}  # word -> {pos -> [synonyms]}
    all_words = set()

    for synset in wordnet.all_synsets():
        pos = synset.pos()
        pos_name = pos_to_name(pos)
        definition = synset.definition()
        examples = synset.examples()

        # Get all lemma names for this synset
        lemma_names = [lemma.name().replace('_', ' ').lower() for lemma in synset.lemmas()]

        for lemma in synset.lemmas():
            word = lemma.name().replace('_', ' ').lower()
            all_words.add(word)

            # Add definition
            if word not in words:
                words[word] = {}
            if pos_name not in words[word]:
                words[word][pos_name] = []

            # Check if this exact definition already exists for this word/pos
            existing_defs = [d['definition'] for d in words[word][pos_name]]
            if definition not in existing_defs:
                entry = {'definition': definition}
                if examples:
                    entry['example'] = examples[0]
                words[word][pos_name].append(entry)

            # Add synonyms (other lemmas in the same synset)
            word_synonyms = [name for name in lemma_names if name != word]
            if word_synonyms:
                if word not in synonyms:
                    synonyms[word] = {}
                if pos_name not in synonyms[word]:
                    synonyms[word][pos_name] = set()
                synonyms[word][pos_name].update(word_synonyms)

    # Convert synonym sets to sorted lists
    for word in synonyms:
        for pos in synonyms[word]:
            synonyms[word][pos] = sorted(synonyms[word][pos])

    # Generate sorted wordlist (single words only for completion)
    wordlist = sorted([w for w in all_words if ' ' not in w])

    return words, synonyms, wordlist


def main():
    OUTPUT_DIR.mkdir(exist_ok=True)

    words, synonyms, wordlist = generate_wordnet_data()

    # Save definitions
    definitions_file = OUTPUT_DIR / "definitions.json"
    with open(definitions_file, 'w', encoding='utf-8') as f:
        json.dump(words, f, separators=(',', ':'))
    print(f"Saved {len(words)} word definitions to {definitions_file}")

    # Save synonyms
    synonyms_file = OUTPUT_DIR / "synonyms.json"
    with open(synonyms_file, 'w', encoding='utf-8') as f:
        json.dump(synonyms, f, separators=(',', ':'))
    print(f"Saved {len(synonyms)} word synonyms to {synonyms_file}")

    # Save wordlist
    wordlist_file = OUTPUT_DIR / "wordlist.json"
    with open(wordlist_file, 'w', encoding='utf-8') as f:
        json.dump(wordlist, f, separators=(',', ':'))
    print(f"Saved {len(wordlist)} words to {wordlist_file}")

    # Print stats
    total_defs = sum(sum(len(defs) for defs in pos.values()) for pos in words.values())
    print(f"\nTotal definitions: {total_defs}")
    print(f"Total words with synonyms: {len(synonyms)}")


if __name__ == "__main__":
    main()
