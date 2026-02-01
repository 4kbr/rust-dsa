//! # Asymptotic Notation
//!
//! ## Technical
//! - Big-O (O): upper bound, worst-case , deskripsi: to describe the performance or complexity of an algorithm
//! - Big-Ω (Ω): lower bound, best-case , deskripsi: to describe an algorithm's lower bound
//! - Big-Θ (Θ): tight bound, exact growth (average-case typical) , deskripsi: to describe an asymptotic tight bound on a function
//!
//! ## Bahasa Bayi 🍼
//! - O → paling capek, harus cek semua data
//! - Ω → paling santai, ketemu di awal
//! - Θ → rata-rata capeknya, biasanya sekitar setengah
//!
//! ## Real-World Example 🌍
//! - Searching unsorted list → O(n) worst-case, Ω(1) best-case, Θ(n) average-case
//! - Sorting sorted array → O(n) best-case (optimized), O(n log n) worst-case

/// Linear search example for asymptotic notation
pub fn linear_search(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &v) in arr.iter().enumerate() {
        if v == target {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymptotic_example() {
        println!("asymptotic_notation: start");

        let data = vec![1, 2, 3, 4, 5];

        // Best case: first element (Ω)
        println!("best case (Ω): {:?}", linear_search(&data, 1)); // best case (Ω): Some(0)

        // Worst case: last element or not found (O)
        println!("worst case (O): {:?}", linear_search(&data, 5)); // worst case (O): Some(4)
        println!("not found (O): {:?}", linear_search(&data, 99)); // not found (O): None

        // Average case: not directly measurable in simple code
        println!("average case (Θ): ~n/2 steps");

        assert_eq!(linear_search(&data, 3), Some(2));
    }
}
