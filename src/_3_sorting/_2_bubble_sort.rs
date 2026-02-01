//! # Bubble Sort
//!
//! ## Technical Explanation
//! Repeatedly steps through the list,
//! compares adjacent elements, and swaps them if needed.
//!
//! Time Complexity:
//! - Best: O(n)
//! - Average: O(n²)
//! - Worst: O(n²)
//!
//! Space Complexity: O(1)
//!
//! ## Bahasa Bayi 🍼
//! Yang gede didorong pelan-pelan ke kanan.
//!
//! ## Real-World
//! Hampir tidak pernah dipakai di production.
//! Dipakai untuk belajar saja.

pub fn bubble_sort(arr: &mut [i32]) {
    println!("bubble_sort: start");
    let n = arr.len();
    println!("bubble_sort: n = {n}");

    for i in 0..n {
        let mut swapped = false;
        println!("bubble_sort: current i = {i}");

        for j in 0..n - 1 - i {
            println!("bubble_sort: current j = {j}");
            if arr[j] > arr[j + 1] {
                println!(
                    "bubble_sort: i={i}, index j = {j}, ditukar dengan index (j + 1) = {}",
                    (j + 1)
                );
                println!(
                    "bubble_sort: i={i}, value = {}, ditukar dengan value = {}",
                    arr[j],
                    arr[j + 1]
                );
                arr.swap(j, j + 1);
                swapped = true;
            } else {
                println!(
                    "bubble_sort: i={i}, skip penukaran, value = {}, tidak lebih besar dengan value = {}",
                    arr[j],
                    arr[j + 1]
                );
            }
        }
        println!("bubble_sort: current i = {i}, current arr = {:?}", arr);
        if !swapped {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_sort_steps() {
        println!("bubble_sort: start");

        let mut data = vec![5, 3, 4, 1, 2];
        println!("initial = {:?}", data); // initial = [5, 3, 4, 1, 2]

        bubble_sort(&mut data);
        println!("sorted = {:?}", data); // sorted = [1, 2, 3, 4, 5]

        assert_eq!(data, vec![1, 2, 3, 4, 5]);
    }
}
