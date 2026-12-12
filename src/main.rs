use std::env;

fn softmax(xs: &[f64]) -> Vec<f64> {
    if xs.is_empty() { return vec![]; }
    let max = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<_> = xs.iter().map(|x| (x - max).exp()).collect(); let sum: f64 = exps.iter().sum();
    exps.into_iter().map(|x| x / sum).collect()
}

fn main() {
    let values = [1000.0, 1001.0, 1002.0]; let out = softmax(&values);
    println!("softmax: {:.4?}", out);
    let _ = env::args();
}

#[cfg(test)]
mod tests { use super::*; #[test] fn sums_to_one_for_large_logits() { let p = softmax(&[1000.0, 1001.0]); assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12); assert!(p[1] > p[0]); } #[test] fn empty_is_empty() { assert!(softmax(&[]).is_empty()); } }
