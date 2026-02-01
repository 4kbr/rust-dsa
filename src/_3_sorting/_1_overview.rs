//! # Sorting Algorithms — Overview
//!
//! ## Technical Explanation
//! Sorting arranges elements in a specific order
//! (usually ascending or descending).
//!
//! Sorting is fundamental for:
//! - Binary search
//! - Data normalization
//! - Efficient algorithms
//!
//! ## Bahasa Bayi 🍼
//! Sorting itu ngerapihin barang:
//! - Dari kecil ke besar atau sebaliknya
//! - Biar gampang nyari
//!
//! ## Real-World Usage
//! - Ranking
//! - Pagination
//! - Logs analysis

pub fn definition() -> &'static str {
    "Reordering data into a defined order"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorting_overview() {
        println!("sorting overview: start");
        let def = definition();
        println!("definition = {}", def);

        assert_eq!(def, "Reordering data into a defined order");
    }
}
