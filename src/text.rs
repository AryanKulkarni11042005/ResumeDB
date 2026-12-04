// text.rs
// Reads the text out of a resume file and splits text into words.

use std::collections::HashMap;
use std::path::Path;

// Very common words that do not help with searching.
const STOP_WORDS: [&str; 40] = [
    "a", "an", "the", "and", "or", "of", "to", "in", "on", "for", "with", "at", "by", "from",
    "is", "are", "was", "were", "be", "been", "as", "it", "this", "that", "these", "those", "i",
    "my", "me", "we", "our", "you", "your", "he", "she", "they", "their", "has", "have", "had",
];

// Returns the text inside a .pdf or .txt file.
pub fn extract_text(path: &str) -> Result<String, String> {
    let extension = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let text = if extension == "pdf" {
        // pdf-extract can panic on some broken PDFs, so we catch that.
        let path_copy = path.to_string();
        let result = std::panic::catch_unwind(move || pdf_extract::extract_text(&path_copy));
        match result {
            Ok(Ok(text)) => text,
            Ok(Err(e)) => return Err(format!("Could not read PDF: {e}")),
            Err(_) => return Err("Could not read PDF (the file may be broken).".to_string()),
        }
    } else if extension == "txt" {
        match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => return Err(format!("Could not read text file: {e}")),
        }
    } else {
        return Err("Only .pdf and .txt files are supported.".to_string());
    };

    if text.trim().is_empty() {
        return Err("No text found in this file. Scanned/image resumes are not supported.".to_string());
    }
    Ok(text)
}

// Turns text into a list of lowercase words, without stop words.
// Example: "Rust Developer at Google" -> ["rust", "developer", "google"]
pub fn tokenize(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let lower = text.to_lowercase();

    // Split on anything that is not a letter, digit, '+' or '#'
    // (so "c++" and "c#" stay as words).
    for word in lower.split(|c: char| !(c.is_alphanumeric() || c == '+' || c == '#')) {
        if word.len() < 2 {
            continue;
        }
        if STOP_WORDS.contains(&word) {
            continue;
        }
        words.push(word.to_string());
    }
    words
}

// Counts how many times each word appears.
// Example: ["rust", "go", "rust"] -> {"rust": 2, "go": 1}
pub fn count_words(words: &[String]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in words {
        *counts.entry(word.clone()).or_insert(0) += 1;
    }
    counts
}
