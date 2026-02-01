//! # Algorithmic Complexity — Overview
//!
//! ## Technical Explanation
//! Algorithmic complexity measures how an algorithm's
//! performance scales as input size grows.
//!
//! It ignores:
//! - Hardware speed
//! - Programming language
//!
//! And focuses on:
//! - Growth rate
//!
//! ## Bahasa Bayi 🍼
//! Kalau data kecil, semua cepat.
//! Tapi kalau data gede banget, algoritma mana yang masih hidup?
//!
//! ## Real-World
//! - Code cepat di laptop ≠ scalable di production
//! - Complexity beats hardware

pub fn definition() -> &'static str {
    "Measurement of algorithm scalability"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_definition() {
        println!("complexity overview: start");
        let def = definition();
        println!("definition = {}", def);

        assert_eq!(def, "Measurement of algorithm scalability");
    }
}
