use std::{collections::VecDeque, error::Error};

fn sliding_min(values: &[u64], k: usize) -> Vec<u64> {
    let mut deque = VecDeque::new();
    let mut out = Vec::new();

    for (i, &v) in values.iter().enumerate() {
        while deque.back().is_some_and(|&j| values[j] >= v) {
            deque.pop_back();
        }
        deque.push_back(i);
        if deque[0] + k <= i {
            deque.pop_front();
        }
        if i + 1 >= k {
            out.push(values[deque[0]]);
        }
    }
    out
}

struct Field {
    altitude: Vec<u64>,
    width: usize,
    height: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    Ok(())
}
