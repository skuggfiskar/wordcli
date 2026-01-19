//! Convert JSON WordNet data to compressed bincode format.
//!
//! Usage: cargo run --bin convert-data

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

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
    pub definitions: HashMap<String, HashMap<String, Vec<Definition>>>,
    pub synonyms: HashMap<String, HashMap<String, Vec<String>>>,
    pub wordlist: Vec<String>,
}

fn main() {
    let data_dir = Path::new("data");

    // Read JSON files
    println!("Reading definitions.json...");
    let definitions_json = fs::read_to_string(data_dir.join("definitions.json"))
        .expect("Failed to read definitions.json");
    let definitions: HashMap<String, HashMap<String, Vec<Definition>>> =
        serde_json::from_str(&definitions_json).expect("Failed to parse definitions.json");
    println!("  {} words with definitions", definitions.len());

    println!("Reading synonyms.json...");
    let synonyms_json =
        fs::read_to_string(data_dir.join("synonyms.json")).expect("Failed to read synonyms.json");
    let synonyms: HashMap<String, HashMap<String, Vec<String>>> =
        serde_json::from_str(&synonyms_json).expect("Failed to parse synonyms.json");
    println!("  {} words with synonyms", synonyms.len());

    println!("Reading wordlist.json...");
    let wordlist_json =
        fs::read_to_string(data_dir.join("wordlist.json")).expect("Failed to read wordlist.json");
    let wordlist: Vec<String> =
        serde_json::from_str(&wordlist_json).expect("Failed to parse wordlist.json");
    println!("  {} words in wordlist", wordlist.len());

    // Bundle into WordNetData
    let data = WordNetData {
        definitions,
        synonyms,
        wordlist,
    };

    // Serialize to bincode
    println!("Serializing to bincode...");
    let bincode_data = bincode::serialize(&data).expect("Failed to serialize data");
    println!("  {} bytes uncompressed", bincode_data.len());

    // Compress with LZ4
    println!("Compressing with LZ4...");
    let compressed = lz4_flex::compress_prepend_size(&bincode_data);
    println!("  {} bytes compressed", compressed.len());
    println!(
        "  {:.1}% compression ratio",
        (compressed.len() as f64 / bincode_data.len() as f64) * 100.0
    );

    // Write output
    let output_path = data_dir.join("wordnet.bin");
    fs::write(&output_path, &compressed).expect("Failed to write wordnet.bin");
    println!("Wrote {}", output_path.display());
}
