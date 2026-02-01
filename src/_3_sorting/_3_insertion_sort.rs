//! # Insertion Sort
//!
//! ## Technical Explanation
//! Builds sorted array one element at a time
//! by inserting elements into their correct position.
//!
//! Time Complexity:
//! - Best: O(n)
//! - Average/Worst: O(n²)
//!
//! Space Complexity: O(1)
//!
//! ## Bahasa Bayi 🍼
//! Seperti nyusun kartu di tangan:
//! kartu baru diselipkan di posisi benar.
//!
//! ## Real-World
//! Sangat efisien untuk data kecil atau hampir terurut.

pub fn insertion_sort(arr: &mut [i32]) {
    println!("insertion_sort: start: {:?}", arr);

    // Mulai dari index 1 karena index 0 dianggap sudah "sorted"
    for i in 1..arr.len() {
        // Simpan elemen yang akan disisipkan
        let key = arr[i];

        // j adalah posisi pembanding di bagian kiri
        let mut j = i;

        println!("\nAmbil key = {} di index {}", key, i);

        // Geser elemen yang lebih besar dari key ke kanan
        while j > 0 && arr[j - 1] > key {
            println!("geser {} dari index {} ke index {}", arr[j - 1], j - 1, j);

            arr[j] = arr[j - 1]; // geser ke kanan
            j -= 1; // mundur ke kiri

            println!("state: {:?}", arr);
        }

        // Sisipkan key ke posisi yang benar
        arr[j] = key;
        println!("sisipkan key di index {} → {:?}", j, arr);
    }
    println!("\nfinal: {:?}", arr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertion_sort_steps() {
        println!("insertion_sort: start");

        let mut data = vec![10, 1, 25, 100, 4, 3, 52, 2, 1];
        println!("initial = {:?}", data);

        insertion_sort(&mut data);
        println!("sorted = {:?}", data);

        assert_eq!(data, vec![1, 1, 2, 3, 4, 10, 25, 52, 100]);
    }
}
