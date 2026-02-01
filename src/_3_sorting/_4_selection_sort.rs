//! # Selection Sort
//!
//! ## Technical Explanation
//! Selection sort works by repeatedly selecting
//! the smallest element from the unsorted part
//! and moving it to the front.
//!
//! Time Complexity: O(n²)
//! Space Complexity: O(1)
//!
//! ## Bahasa Bayi 🍼
//! Cari yang paling kecil,
//! tukar ke depan,
//! ulangi sampai habis.
//!
//! ## Real-World
//! Cocok untuk belajar logika sorting,
//! tapi jarang dipakai di production.

/// Sorts the array using selection sort (debug version)
///
/// This version prints each important step
/// to help understand how the algorithm works.
pub fn selection_sort_debug(arr: &mut [i32]) {
    let length = arr.len();

    println!("start: {:?}", arr);

    // Loop untuk setiap posisi di array
    for current_index in 0..length {
        // Anggap elemen pertama yang belum diurutkan
        // sebagai nilai minimum sementara
        let mut min_index = current_index;

        println!("\nPosisi {} → mulai cari nilai minimum", current_index);

        // Scan seluruh bagian kanan untuk mencari nilai terkecil
        for scan_index in (current_index + 1)..length {
            println!(
                "bandingkan arr[{}] = {} dengan min = {}",
                scan_index, arr[scan_index], arr[min_index]
            );

            if arr[scan_index] < arr[min_index] {
                min_index = scan_index;
                println!(
                    "→ nilai minimum baru ditemukan di index {} ({})",
                    min_index, arr[min_index]
                );
            }
        }

        // Tukar elemen minimum ke posisi depan
        if min_index != current_index {
            println!(
                "tukar arr[{}] = {} dengan arr[{}] = {}",
                current_index, arr[current_index], min_index, arr[min_index]
            );
            arr.swap(current_index, min_index);
        } else {
            println!("tidak perlu tukar, sudah minimum");
        }

        println!("state: {:?}", arr);
    }

    println!("\nfinal: {:?}", arr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_sort_steps() {
        let mut data = vec![64, 25, 12, 22, 11];
        selection_sort_debug(&mut data);
        assert_eq!(data, vec![11, 12, 22, 25, 64]);
    }
}
