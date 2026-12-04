// tfidf.rs
// TF-IDF: a word gets a high score when it appears a lot in ONE resume
// but not in every resume.
//
//   tf  = (times word appears in resume) / (total words in resume)
//   idf = ln((number of resumes + 1) / (resumes containing word + 1)) + 1
//   score = tf * idf

use std::collections::HashMap;

// Works out the idf value for every word, using all resumes.
pub fn compute_idf(all_counts: &[&HashMap<String, u32>]) -> HashMap<String, f64> {
    // How many resumes contain each word
    let mut doc_freq: HashMap<String, f64> = HashMap::new();
    for counts in all_counts {
        for word in counts.keys() {
            *doc_freq.entry(word.clone()).or_insert(0.0) += 1.0;
        }
    }

    let n = all_counts.len() as f64;
    let mut idf = HashMap::new();
    for (word, df) in doc_freq {
        let value = ((n + 1.0) / (df + 1.0)).ln() + 1.0;
        idf.insert(word, value);
    }
    idf
}

// Turns word counts into a TF-IDF vector (word -> score).
// Words that are not in `idf` (never seen in any resume) are skipped.
pub fn tfidf_vector(counts: &HashMap<String, u32>, idf: &HashMap<String, f64>) -> HashMap<String, f64> {
    let mut total = 0.0;
    for count in counts.values() {
        total += *count as f64;
    }

    let mut vector = HashMap::new();
    if total == 0.0 {
        return vector;
    }
    for (word, count) in counts {
        if let Some(idf_value) = idf.get(word) {
            let tf = *count as f64 / total;
            vector.insert(word.clone(), tf * idf_value);
        }
    }
    vector
}

// Cosine similarity for two word -> score maps.
// Same idea as cosine.rs but for "sparse" vectors stored in a HashMap.
pub fn sparse_cosine(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    let mut dot = 0.0;
    for (word, value_a) in a {
        if let Some(value_b) = b.get(word) {
            dot += value_a * value_b;
        }
    }

    let mut mag_a = 0.0;
    for value in a.values() {
        mag_a += value * value;
    }
    let mut mag_b = 0.0;
    for value in b.values() {
        mag_b += value * value;
    }

    let denom = mag_a.sqrt() * mag_b.sqrt();
    if denom == 0.0 {
        return 0.0;
    }
    dot / denom
}

// Run with: cargo test
#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{count_words, tokenize};

    #[test]
    fn best_resume_comes_first() {
        let rust_resume = count_words(&tokenize("Rust developer, built a database in Rust"));
        let web_resume = count_words(&tokenize("React frontend developer, JavaScript and CSS"));
        let all = vec![&rust_resume, &web_resume];
        let idf = compute_idf(&all);

        let query = tfidf_vector(&count_words(&tokenize("rust database")), &idf);
        let rust_score = sparse_cosine(&query, &tfidf_vector(&rust_resume, &idf));
        let web_score = sparse_cosine(&query, &tfidf_vector(&web_resume, &idf));
        assert!(rust_score > web_score);
    }
}
