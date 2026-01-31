pub mod array_rust {

    //! # Array
    //!
    //! ## Technical Explanation
    //! An array is a linear data structure where elements
    //! are stored in contiguous memory locations.
    //!
    //! This allows O(1) random access using an index.
    //!
    //! ## Bahasa Bayi 🍼
    //! Array itu seperti rak sepatu:
    //! - Sepatu disusun berurutan
    //! - Tiap posisi punya nomor
    //! - Ambil sepatu pakai nomor → cepat
    //!
    //! ## Real-World Implementation
    //! - List produk di e-commerce
    //! - Time series data
    //! - Buffer (network, IO)
    //!
    //! ## Rust Perspective
    //! Rust memiliki:
    //! - Fixed-size array: [T; N]
    //! - Dynamic array: Vec<T>
    //! - Slice view: &[T]

    /// Returns a fixed-size array.
    pub fn fixed_array() -> [i32; 3] {
        [1, 2, 3]
    }

    /// Returns a dynamic array (Vec).
    pub fn dynamic_array() -> Vec<i32> {
        vec![1, 2, 3]
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn array_types_exist() {
            assert_eq!(fixed_array(), [1, 2, 3]);
            assert_eq!(dynamic_array().len(), 3);
        }
    }
}

pub mod overview {
    /*
    # Array Access & Iteration

    ## Technical Explanation
    Accessing an element by index in an array
    takes constant time O(1).
    Iterating through all elements takes linear time O(n).

    ## Bahasa Bayi 🍼
    Ambil satu data → langsung ketemu
    Cek semua data → satu per satu

    ## Real-World Example
    - Ambil produk ke-5 → cepat
    - Hitung total harga → harus keliling semua

    */
    /// Returns element at a given index.
    ///
    /// Time Complexity: O(1)
    pub fn access(arr: &[i32], index: usize) -> Option<i32> {
        arr.get(index).copied()
    }

    /// Returns sum of all elements.
    ///
    /// Time Complexity: O(n)
    pub fn iterate_sum(arr: &[i32]) -> i32 {
        let mut sum = 0;
        for &value in arr {
            println!("iterate_sum: value= {}", value); // 1 -> 2 -> 3 -> 4
            sum += value; // 1 -> +2 -> +3 -> +4
        }
        sum
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn access_is_constant_time() {
            let data = [10, 20, 30];
            assert_eq!(access(&data, 1), Some(20));
            assert_eq!(access(&data, 99), None);
        }

        #[test]
        fn iteration_is_linear_time() {
            let data = [1, 2, 3, 4];
            assert_eq!(iterate_sum(&data), 10);
        }
    }
}

pub mod mutations {
    //! # Array Mutation
    //!
    //! ## Technical Explanation
    //! In dynamic arrays (Vec), inserting or removing elements
    //! may require shifting elements, resulting in O(n).
    //!
    //! ## Bahasa Bayi 🍼
    //! Nyelipin barang di tengah rak:
    //! - Harus geser barang lain
    //! - Capek 😅
    //!
    //! ## Real-World Example
    //! - Insert item di tengah list → mahal
    //! - Append di akhir → murah

    /// Appends an element to the end.
    ///
    /// Amortized Time Complexity: O(1)
    pub fn push(vec: &mut Vec<i32>, value: i32) {
        vec.push(value);
    }

    /// Inserts an element at a given index.
    ///
    /// Time Complexity: O(n)
    pub fn insert(vec: &mut Vec<i32>, index: usize, value: i32) {
        vec.insert(index, value);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn push_is_fast() {
            let mut v = vec![1, 2];
            push(&mut v, 3);
            assert_eq!(v, vec![1, 2, 3]);
        }

        #[test]
        fn insert_is_linear() {
            let mut v = vec![1, 3];
            insert(&mut v, 1, 2);
            assert_eq!(v, vec![1, 2, 3]);
        }
    }
}
