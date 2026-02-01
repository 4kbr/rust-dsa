pub mod overview {
    //! # Hash Table
    //!
    //! ## Technical Explanation
    //! A hash table maps keys to values using a hash function.
    //! The hash function converts a key into an index.
    //! !!note: hash function itu intinya fungsi matematika untuk mengubah input (key) menjadi angka yang acak untuk setiap input (key) yang beda, tapi selalu sama jika input (key)-nya sama
    //!
    //!
    //! Average case:
    //! - Insert: O(1)
    //! - Lookup: O(1)
    //! - Delete: O(1)
    //!
    //! Worst case (collision heavy):
    //! - O(n)
    //!
    //! ## Bahasa Bayi 🍼
    //! Hash table itu seperti loker:
    //! - Kamu punya kunci
    //! - Kunci punya gantungan nomor loker-nya
    //! - Ambil barang langsung ke lokernya
    //!
    //! ## Real-World Usage
    //! - Cache (Redis, in-memory cache)
    //! - Session storage
    //! - Authorization lookup
    //! - Index di database
    //!
    //! ## Important Concept
    //! Performance depends heavily on:
    //! - Hash function
    //! - Load factor
    //! - Collision handling
    //!
    //! Tambahan:
    //! Collisions (Tabrakan) occur when the hash function returns the same output for two different inputs. 
    //! There are different methods to handle these collisions such as chaining and open addressing.

    pub fn definition() -> &'static str {
        "Key-value store with hash-based indexing"
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn hash_table_definition() {
            println!("hash_table_definition: start");
            let def = definition();
            println!("definition = {}", def);

            assert_eq!(def, "Key-value store with hash-based indexing");
        }
    }
}

pub mod hashmap {
    //! # HashMap
    //!
    //! ## Technical Explanation
    //! Rust's HashMap uses a hash function to map keys
    //! to buckets, handling collisions internally.
    //!
    //! ## Bahasa Bayi 🍼
    //! Masukin barang pakai nama → sistem cariin lokernya.
    //!
    //! ## Real-World Usage
    //! - Counting
    //! - Lookup table
    //! - Cache layer

    use std::collections::HashMap;

    #[derive(Debug)]
    pub struct Counter {
        map: HashMap<String, usize>,
    }

    impl Counter {
        pub fn new() -> Self {
            Self {
                map: HashMap::new(),
            }
        }

        /// Increment count for a key
        ///
        /// Average Time Complexity: O(1)
        pub fn increment(&mut self, key: &str) {
            let entry = self.map.entry(key.to_string()).or_insert(0);
            *entry += 1;
        }

        pub fn get(&self, key: &str) -> Option<usize> {
            self.map.get(key).copied()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn counter_behaviour() {
            println!("counter_behaviour: start");

            let mut counter = Counter::new();
            println!("initial counter = {:?}", counter); // initial counter = Counter { map: {} }

            counter.increment("apple");
            println!("after increment('apple') = {:?}", counter); // after increment('apple') = Counter { map: {"apple": 1} }

            counter.increment("banana");
            println!("after increment('banana') = {:?}", counter); // after increment('banana') = Counter { map: {"banana": 1, "apple": 1} }

            counter.increment("apple");
            println!("after increment('apple') again = {:?}", counter); // after increment('apple') again = Counter { map: {"banana": 1, "apple": 2} }

            assert_eq!(counter.get("apple"), Some(2));
            assert_eq!(counter.get("banana"), Some(1));
            assert_eq!(counter.get("unknown"), None);
        }
    }
}
