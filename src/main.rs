use std::time::Instant;

fn main() {
    let vec: Vec<u64> = (0..1_000_000).collect();

    // Iterator version
    let start = Instant::now();
    /*
    * Note:
    * The idiomatic way to sum values in Rust is:
    *     let sum_b: u64 = vec.iter().sum();
    * However, for benchmarking purposes, we use a manual `for` loop here.
    */
    let mut sum_b = 0;
    for value in vec.iter() {
        sum_b += value;
    }
    let duration_iter = start.elapsed();
    println!("Iterator sum = {}, time = {:?}", sum_b, duration_iter);
    // Indexing version
    let start = std::time::Instant::now();
    let mut sum_a = 0;
    for i in 0..vec.len() {
        sum_a += vec[i];
    }
    let duration_index = start.elapsed();
    println!("Indexing sum = {}, time = {:?}", sum_a, duration_index);

    let res = (duration_iter.as_secs_f64() / duration_index.as_secs_f64()) * 100.0;
    println!("Iterator time is {:.2}% of indexing time", res);
}
