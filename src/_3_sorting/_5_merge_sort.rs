//! # Merge Sort
//!
//! ## Technical Explanation
//! Merge Sort uses the Divide and Conquer paradigm:
//! 1. Divide the array into two halves
//! 2. Recursively sort each half
//! 3. Merge the two sorted halves
//!
//! Time Complexity: O(n log n)
//! Space Complexity: O(n)
//!
//! ## Bahasa Bayi 🍼
//! Pecah masalah besar jadi kecil-kecil,
//! rapihin masing-masing,
//! lalu gabung lagi dengan rapi.
//!
//! ## Real-World Insight
//! Dipakai ketika:
//! - Stabilitas sorting penting
//! - Data besar
//! - Sorting berbasis external memory

/// Sorts the array using Merge Sort.
///
/// This implementation prints each step to help visualize
/// the divide and merge process.
pub fn merge_sort(arr: &mut [i32]) {
    println!("\nmerge_sort called on: {:?}", arr);

    let length = arr.len();
    if length <= 1 {
        println!("array length <= 1, stop recursion");
        return;
    }

    // Tentukan titik tengah
    let mid_index = length / 2;
    println!("split at index {}", mid_index);

    // Pecah array menjadi dua bagian
    let mut left_half = arr[..mid_index].to_vec();
    let mut right_half = arr[mid_index..].to_vec();

    println!("left half  = {:?}", left_half);
    println!("right half = {:?}", right_half);

    // Rekursi ke masing-masing bagian
    merge_sort(&mut left_half);
    merge_sort(&mut right_half);

    // Gabungkan kembali ke array asli
    merge(arr, &left_half, &right_half);

    println!("merged result = {:?}", arr);
}

/// Merges two sorted arrays into the target array.
fn merge(target: &mut [i32], left: &[i32], right: &[i32]) {
    println!("\nmerge step → left: {:?}, right: {:?}", left, right);
    println!("target: {:?}", target);

    let mut left_index = 0;
    let mut right_index = 0;
    let mut target_index = 0;

    // Bandingkan elemen dari kiri dan kanan
    while left_index < left.len() && right_index < right.len() {
        println!("left_index = {} < left.len() = {}", left_index, left.len());
        println!(
            "right_index = {} < right.len() = {}",
            right_index,
            right.len()
        );

        if left[left_index] <= right[right_index] {
            println!(
                "left[left_index] = {} , lebih kecil dari right[right_index] = {}",
                left[left_index], right[right_index]
            );
            target[target_index] = left[left_index];
            println!(
                "isi target[{target_index}] dengan left[left_index] = {}",
                left[left_index]
            );
            left_index += 1;
        } else {
            println!(
                "left[left_index] = {} , TIDAK lebih kecil dari right[right_index] = {}",
                left[left_index], right[right_index]
            );
            target[target_index] = right[right_index];
            println!(
                "isi target[{target_index}] dengan right[right_index] = {}",
                right[right_index]
            );
            right_index += 1;
        }
        target_index += 1;
        println!("increment target_index += 1 become: {target_index}")
    }

    // Salin sisa elemen kiri (jika ada)
    while left_index < left.len() {
        println!("left_index = {left_index} < left.len() = {}", left.len());
        target[target_index] = left[left_index];
        left_index += 1;
        target_index += 1;
    }

    // Salin sisa elemen kanan (jika ada)
    while right_index < right.len() {
        println!(
            "right_index = {right_index} < right.len() = {}",
            right.len()
        );
        target[target_index] = right[right_index];
        right_index += 1;
        target_index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_sort_flow() {
        let mut data = vec![5, 3, 10, 4, 8];
        merge_sort(&mut data);
        assert_eq!(data, vec![3, 4, 5, 8, 10]);
    }
}
