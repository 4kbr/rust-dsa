//! # Algorithmic Complexity — Summary
//!
//! ## Core Truth
//! - Hardware scales slowly
//! - Data scales fast
//!
//! ## Mental Rules
//! 1. Always estimate complexity before coding
//! 2. Avoid nested loops unless justified
//! 3. Trade space for time consciously
//!
//! ## Order of Growth (Best → Worst)
//! O(1)
//! O(log n)
//! O(n)
//! O(n log n)
//! O(n²)
//! O(2ⁿ)
//! O(n!)

pub fn takeaway() -> &'static str {
    "Growth rate matters more than raw speed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_takeaway() {
        println!("complexity summary: start");
        let msg = takeaway();
        println!("takeaway = {}", msg);

        assert_eq!(msg, "Growth rate matters more than raw speed");
    }
}
