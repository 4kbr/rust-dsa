use std::collections::{HashMap, LinkedList, VecDeque};

/*
# What Are Data Structures?

## Technical Explanation
A data structure is a specialized format for organizing,
processing, retrieving, and storing data efficiently.

Different data structures are optimized for different
operations such as access, insertion, deletion, and search.

The five main types of basic data structures are: Arrays, Linked Lists, Stacks, Queues, and Hash Tables.

- Arrays: are static data structures that store elements of the same type in contiguous memory locations.
- Linked: Lists are dynamic data structures that store elements in individual nodes, with each node pointing to the next.
- Stacks: follow the Last-In-First-Out principle (LIFO) and primarily assist in function calls in most programming languages.
- Queues: operate on the First-In-First-Out principle (FIFO) and are commonly used in task scheduling.
- Hash Tables: store key-value pairs allowing for fast insertion, deletion, and search operations.


## Bahasa Bayi
Data structure itu cara kita "naruh barang".
Mau ditaruh di rak, laci, ditumpuk, dll
tergantung barangnya mau sering diambil, ditambah, atau dicari.

## Real-World Implementation
- Array → list produk
- HashMap → cache
- Tree → file system - (expert)
- Graph → social network, routing - (expert)

The wrong data structure leads to slow systems
even with fast hardware.
*/

/// Marker function to represent conceptual understanding.
///
/// This function does not perform logic,
/// it exists to enforce module compilation & testing.
pub fn data_structure_definition() -> &'static str {
    "A way to organize data efficiently"
}

pub fn array_example() -> &'static str {
    let a = [1, 2, 3];
    println!("array_example: {:?}", a);
    "array"
}

pub fn vector_example() -> &'static str {
    let v = vec![1, 2, 3];
    println!("vector_example: {:?}", v);
    "vector"
}

pub fn linked_list_example() -> &'static str {
    let mut ll: LinkedList<i32> = LinkedList::new();
    println!("linked_list_example: ll= {:?}", ll);
    ll.push_back(1);
    println!("linked_list_example: after push_back 1, ll= {:?}", ll);
    ll.push_back(2);
    println!("linked_list_example: after push_back 2, ll= {:?}", ll);
    ll.push_front(3);
    println!("linked_list_example: after push_front 3, ll= {:?}", ll);
    "linked_list"
}

pub fn queue_example() -> &'static str {
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(10);
    q.push_back(20);
    let popped = q.pop_front();
    println!(
        "queue_example: after pop -> {:?}, popped -> {:?}",
        q, popped
    );
    "queue"
}

pub fn stack_example() -> &'static str {
    let mut s: Vec<i32> = Vec::new();
    s.push(100);
    s.push(200);
    let popped = s.pop();
    println!(
        "stack_example: after pop -> {:?}, popped -> {:?}",
        s, popped
    );
    "stack"
}

pub fn hash_table_example() -> &'static str {
    let mut map: HashMap<&str, i32> = HashMap::new();
    map.insert("one", 1);
    map.insert("two", 2);
    println!("hash_table_example: full -> {:?}", map);
    if let Some(v) = map.get("one") {
        println!("hash_table_example: get(\"one\") -> {}", v);
    }
    "hash_table"
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_define_data_structure() {
        assert_eq!(
            data_structure_definition(),
            "A way to organize data efficiently"
        );
        assert_eq!(array_example(), "array");
        assert_eq!(array_example(), "array");
        assert_eq!(vector_example(), "vector");
        assert_eq!(linked_list_example(), "linked_list");
        assert_eq!(queue_example(), "queue");
        assert_eq!(stack_example(), "stack");
        assert_eq!(hash_table_example(), "hash_table");
    }
}
