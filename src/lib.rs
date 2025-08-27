pub fn sum_indexing(v: &[u64]) -> u64 {
    let mut sum = 0;
    for i in 0..v.len() {
        sum += v[i];
    }
    sum
}

pub fn sum_iter(v: &[u64]) -> u64 {
    let mut sum = 0;
    for value in v.iter() {
        sum += *value;
    }
    sum
}
