
pub fn inner_product(a: &[f64], b: &[f64]) -> f64{
    let mut inner_prod = 0.0;
    let n = a.len();
    if a.len() != b.len() {
        panic!("Vectors must have the same length");
    }
    for i in 0..n {
        inner_prod += a[i] * b[i];
    }
    inner_prod
}

pub fn magnitude(a: &[f64]) -> f64 {
    let mut sum_of_squares = 0.0;
    let n = a.len();
    for i in 0..n {
        sum_of_squares += a[i] * a[i];
    }

    sum_of_squares.sqrt()
}

pub fn cosine_similarity(a: &[f64], b: &[f64]) -> Option<f64>{
    let denom = magnitude(a) * magnitude(b);
    if denom == 0.0 {
        return None;
    }
    Some(inner_product(a,b) / denom)
}
