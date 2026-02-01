//! # How to Calculate Complexity
//!
//! ## Rules (Technical)
//! 1. Ignore constants
//! 2. Drop lower-order terms
//! 3. Focus on dominant term
//!
//! ## Bahasa Bayi 🍼
//! Yang paling capek, itulah yang dihitung.

/// Single loop → O(n)
pub fn single_loop(n: usize) -> usize {
    let mut count = 0;
    for _ in 0..n {
        count += 1;
    }
    count
}

/// Nested loop → O(n²)
pub fn nested_loop(n: usize) -> usize {
    let mut count = 0;
    for _ in 0..n {
        for _ in 0..n {
            count += 1;
        }
    }
    count
}

/// Sequential loops → O(n)
pub fn sequential_loops(n: usize) -> usize {
    let mut count = 0;

    for _ in 0..n {
        count += 1;
    }
    for _ in 0..n {
        count += 1;
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_complexity() {
        println!("how_to_calculate: start");

        println!("single_loop(5) = {}", single_loop(5)); // single_loop(5) = 5
        println!("nested_loop(5) = {}", nested_loop(5)); // nested_loop(5) = 25
        println!("sequential_loops(5) = {}", sequential_loops(5)); // sequential_loops(5) = 10

        assert_eq!(single_loop(5), 5);
        assert_eq!(nested_loop(5), 25);
        assert_eq!(sequential_loops(5), 10);
    }
}
