// glove.rs
// GloVe gives every word a list of numbers (a vector).
// Words with similar meaning have similar vectors ("developer" ~ "engineer").
// A resume's embedding = the average of the vectors of all its words.
//
// The GloVe file is a plain text file, one word per line:
//   rust 0.123 -0.456 0.789 ...
// Download once (for example glove.6B.50d.txt) and pick it in Settings.
// After that everything works offline.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Glove {
    pub vectors: HashMap<String, Vec<f32>>,
    pub dim: usize,
}

// Reads a GloVe .txt file into memory.
pub fn load_glove(path: &str) -> Result<Glove, String> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(format!("Could not open GloVe file: {e}")),
    };
    let reader = BufReader::new(file);

    let mut vectors = HashMap::new();
    let mut dim = 0;

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue, // skip lines that are not valid text
        };
        let mut parts = line.split(' ');
        let word = match parts.next() {
            Some(w) => w.to_string(),
            None => continue,
        };

        let mut numbers = Vec::new();
        for part in parts {
            if let Ok(n) = part.parse::<f32>() {
                numbers.push(n);
            }
        }

        if dim == 0 {
            dim = numbers.len();
        }
        // Skip broken lines that have the wrong amount of numbers
        if numbers.len() == dim && dim > 0 {
            vectors.insert(word, numbers);
        }
    }

    if vectors.is_empty() {
        return Err("This does not look like a GloVe file.".to_string());
    }
    Ok(Glove { vectors, dim })
}

// Average of the word vectors, weighted by how many times each word appears.
// Words that are not in GloVe are ignored.
pub fn embed(glove: &Glove, counts: &HashMap<String, u32>) -> Vec<f64> {
    let mut sum = vec![0.0; glove.dim];
    let mut total = 0.0;

    for (word, count) in counts {
        if let Some(vector) = glove.vectors.get(word) {
            let weight = *count as f64;
            for i in 0..glove.dim {
                sum[i] += vector[i] as f64 * weight;
            }
            total += weight;
        }
    }

    if total > 0.0 {
        for i in 0..glove.dim {
            sum[i] /= total;
        }
    }
    sum
}
