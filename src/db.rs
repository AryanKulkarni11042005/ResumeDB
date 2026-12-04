// db.rs
// Saving and loading. Everything is stored as JSON files.
//
//   <config folder>/resumedb/config.json   -> which folder the user picked
//   <user's folder>/resumedb.json          -> list of resumes + embeddings
//   <user's folder>/<Company>_<Role>_<id>.pdf -> the resume files

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Config {
    pub storage_folder: String, // where resumes are kept
    pub glove_path: String,     // GloVe .txt file (empty = not set)
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Resume {
    pub id: u32,
    pub company: String,
    pub role: String,
    pub details: String,   // what the resume has (skills, notes, ...)
    pub file_name: String, // name of the file inside the storage folder
    pub word_counts: HashMap<String, u32>, // used for TF-IDF
    pub glove: Vec<f64>,   // GloVe embedding (empty if GloVe not loaded)
}

// ---------- Config ----------

fn config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or(PathBuf::from("."));
    base.join("resumedb").join("config.json")
}

pub fn load_config() -> Config {
    match std::fs::read_to_string(config_path()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Config::default(),
    }
}

pub fn save_config(config: &Config) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

// ---------- Resumes ----------

fn db_path(folder: &str) -> PathBuf {
    PathBuf::from(folder).join("resumedb.json")
}

pub fn load_resumes(folder: &str) -> Vec<Resume> {
    match std::fs::read_to_string(db_path(folder)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn save_resumes(folder: &str, resumes: &[Resume]) -> Result<(), String> {
    let text = serde_json::to_string(resumes).map_err(|e| e.to_string())?;
    std::fs::write(db_path(folder), text).map_err(|e| e.to_string())
}

// Keeps only letters and numbers so the name is safe on every OS.
// "Google Inc." -> "Google_Inc"
fn clean_name(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() { "Unknown".to_string() } else { out }
}

// Example: ("Google", "Backend Dev", 3, "pdf") -> "Google_Backend_Dev_3.pdf"
pub fn make_file_name(company: &str, role: &str, id: u32, extension: &str) -> String {
    format!("{}_{}_{}.{}", clean_name(company), clean_name(role), id, extension)
}
