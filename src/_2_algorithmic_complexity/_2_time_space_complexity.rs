//! # Time vs Space Complexity
//!
//! ## Technical Explanation
//! - Time Complexity: how execution time grows
//! - Space Complexity: how memory usage grows
//!
//! Often there is a trade-off between the two.
//!
//! ## Bahasa Bayi 🍼
//! Mau cepat tapi boros memori?
//! Atau hemat memori tapi lama?
//!
//! ## Real-World Example
//! - Cache → tambah space, kurangi time
//! - Streaming → kurangi space, tambah time

/// O(n) time, O(1) space
pub fn sum_no_extra_space(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for &v in arr {
        sum += v;
    }
    sum
}

/// O(n) time, O(n) space
pub fn sum_with_extra_space(arr: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &v in arr {
        result.push(v * 2);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_time_space() {
        println!("time_vs_space: start");

        let data = vec![1, 2, 3];
        println!("input = {:?}", data); // input = [1, 2, 3]

        let sum = sum_no_extra_space(&data);
        println!("sum_no_extra_space result = {}", sum); // sum_no_extra_space result = 6

        let doubled = sum_with_extra_space(&data);
        println!("sum_with_extra_space result = {:?}", doubled); // sum_with_extra_space result = [2, 4, 6]

        assert_eq!(sum, 6);
        assert_eq!(doubled, vec![2, 4, 6]);
    }
}
