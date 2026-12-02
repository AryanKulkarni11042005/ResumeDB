mod cosine;

use cosine::cosine_similarity;
fn main() {
    let a = vec![1.0, 2.0, 3.0];
    let b = vec![4.0, 5.0, 6.0];

    match cosine_similarity(&a, &b) {
        Some(sim) => println!("Cosine similarity: {sim:.4}"),   // 0.9746
        None => println!("Undefined for a zero vector"),
    }
}
