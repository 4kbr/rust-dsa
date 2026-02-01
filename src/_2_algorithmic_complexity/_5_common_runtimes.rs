//! # Common Runtimes
//!
//! This module demonstrates common algorithmic time complexities.
//!
//! - O(1)   → Constant
//! - O(log n) → Logarithmic
//! - O(n)   → Linear
//! - O(n²)  → Quadratic / Polynomial
//! - O(2ⁿ)  → Exponential
//! - O(n!)  → Factorial

/// O(1) Constant: Always same number of operations
pub fn constant(_: &[i32]) -> i32 {
    let arrays = vec![0, 1, 2, 3, 4, 5];

    return arrays[4];
}

/// O(log n) Logarithmic: Reduces problem size by half each step
pub fn binary_search(arr: &[i32], target: i32) -> bool {
    let mut left = 0;
    let mut right = arr.len();

    while left < right {
        let mid = (left + right) / 2;
        if arr[mid] == target {
            return true;
        } else if arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid;
        }
    }

    false
}

/// O(n) Linear: Loop through all elements
pub fn linear_sum(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for &x in arr {
        sum += x;
    }
    sum
}

/// O(n²) Quadratic: Nested loop over all elements
pub fn quadratic_pairs(arr: &[i32]) -> Vec<(i32, i32)> {
    let mut result = Vec::new();
    for &a in arr {
        for &b in arr {
            result.push((a, b));
        }
    }
    result
}

/// O(2ⁿ) Exponential: Generates all subsets of n elements
pub fn exponential_subsets(arr: &[i32]) -> Vec<Vec<i32>> {
    let n = arr.len();
    let mut subsets = Vec::new();

    for i in 0..(1 << n) {
        let mut subset = Vec::new();
        for j in 0..n {
            if (i & (1 << j)) != 0 {
                subset.push(arr[j]);
            }
        }
        subsets.push(subset);
    }

    subsets
}

/// O(n!) Factorial: Generate all permutations of n elements
pub fn factorial_permutation(n: usize) -> usize {
    if n <= 1 {
        1
    } else {
        n * factorial_permutation(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_examples() {
        println!("common_runtimes: start");

        let data = vec![1, 2, 3, 4];

        // O(1)
        println!("constant = {}", constant(&data)); // constant = 4

        // O(log n)
        println!("binary_search(3) = {}", binary_search(&data, 3)); // binary_search(3) = true

        // O(n)
        println!("linear_sum = {}", linear_sum(&data)); // linear_sum = 10

        // O(n²)
        let pairs = quadratic_pairs(&data);
        println!("quadratic_pairs count = {}", pairs.len()); // quadratic_pairs count = 16

        // O(2ⁿ)
        let subsets = exponential_subsets(&data);
        println!("exponential_subsets count = {}", subsets.len()); // exponential_subsets count = 16

        // O(n!)
        println!("factorial(4) = {}", factorial_permutation(4)); // factorial(4) = 24

        assert_eq!(constant(&[1, 2, 3, 4, 5, 6]), 4);
        assert!(binary_search(&data, 3));
        assert_eq!(linear_sum(&data), 10);
        assert_eq!(factorial_permutation(4), 24);
        assert_eq!(pairs.len(), 16); // 4²
        assert_eq!(subsets.len(), 16); // 2⁴
    }
}
