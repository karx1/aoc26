use std::collections::HashMap;

fn main() {
    let inp = include_str!("../inp.txt");

    let nums: Vec<u32> = inp.lines().map(|s: &str| s.parse().unwrap()).collect();

    let mut freqs = HashMap::new();
    for num in nums {
        *freqs.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = freqs.iter().collect();
    pairs.sort_by(|(_, a), (_, b)| a.cmp(b));
    let product: u32 = pairs.into_iter().map(|x| x.0).take(3).product();
    println!("{}", product);
}
