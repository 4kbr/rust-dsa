pub mod overview {
    //! # Linked List
    //!
    //! ## Technical Explanation
    //! A linked list is a linear data structure where each element
    //! (node) contains data and a reference (pointer) to the next node.
    //!
    //! Unlike arrays, elements are NOT stored contiguously in memory.
    //!
    //! ## Bahasa Bayi 🍼
    //! Linked list itu seperti gerbong kereta pintunya hanya ada di setiap sambungan, sementara pintu sampingnya tertutup:
    //! - Tiap gerbong tahu gerbong berikutnya
    //! - Mau ke gerbong ke-5? Harus lewat 1–4 dulu, karena pintu sampingnya tertutup
    //!
    //! ## Real-World Implementation
    //! - Undo/Redo
    //! - Playlist
    //! - Free list di memory allocator
    //!
    //! ## Trade-off
    //! - Access: O(n)
    //! - Insert/Delete (head): O(1)
    //! - Memory: extra pointer per node
    //!
    //! Jadi fondasi stack
    //! Jadi dasar tree & graph
    //! Penting untuk paham pointer logic

    /// Concept marker
    pub fn definition() -> &'static str {
        "Nodes connected via pointers"
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn linked_list_definition_exists() {
            assert_eq!(definition(), "Nodes connected via pointers");
        }
    }
}

pub mod singly {
    //! # Singly Linked List
    //!
    //! ## Technical Explanation
    //! Each node owns the next node using Box<T>,
    //! forming a recursive data structure.
    //!
    //! ## Bahasa Bayi 🍼
    //! Satu kotak pegang:
    //! - data
    //! - alamat kotak berikutnya (boleh kosong)

    #[derive(Debug)]
    pub struct Node {
        pub value: i32,
        pub next: Option<Box<Node>>,
    }

    #[derive(Debug)]
    pub struct SinglyLinkedList {
        pub head: Option<Box<Node>>,
    }

    impl SinglyLinkedList {
        pub fn new() -> Self {
            Self { head: None }
        }

        /// Insert value at the head.
        ///
        /// Time Complexity: O(1)
        pub fn push_front(&mut self, value: i32) {
            let new_node = Box::new(Node {
                value,
                next: self.head.take(), // ambil ownership
            });

            self.head = Some(new_node); // 
        }

        /// Remove and return head value.
        ///
        /// Time Complexity: O(1)
        pub fn pop_front(&mut self) -> Option<i32> {
            self.head.take().map(|node| {
                println!("pop_front: current node= {:?}", node);
                self.head = node.next;
                node.value
            })
        }

        /// Checks if a value exists.
        ///
        /// Time Complexity: O(n)
        pub fn contains(&self, target: i32) -> bool {
            let mut current = &self.head;

            while let Some(node) = current {
                println!("contains: target: {}, current = {:?}", target, current);
                if node.value == target {
                    println!("contains: found target");
                    return true;
                }
                current = &node.next;
            }

            false
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn push_and_pop() {
            println!("push_and_pop: start");
            let mut list = SinglyLinkedList::new();
            println!("push_and_pop: list = {:?}", list); // { head: None }

            list.push_front(1);
            println!("push_and_pop: after list.pust_front(1) = {:?}", list); // { head: Some(Node { value: 1, next: None }) }
            list.push_front(2);
            println!("push_and_pop: after list.pust_front(2) = {:?}", list); // { head: Some(Node { value: 2, next: Some(Node { value: 1, next: None }) }) }

            assert_eq!(list.pop_front(), Some(2));
            println!("push_and_pop: after list.pop_front() = {:?}", list); // { head: Some(Node { value: 1, next: None }) }
            assert_eq!(list.pop_front(), Some(1));
            println!("push_and_pop: after list.pop_front() = {:?}", list); // { head: None }
            assert_eq!(list.pop_front(), None);
            println!("push_and_pop: after list.pop_front() = {:?}", list); // { head: None }
        }

        #[test]
        fn contains_value() {
            println!("contains_value: start");
            let mut list = SinglyLinkedList::new(); // { head: None }
            println!("contains_value: list = {:?}", list);

            list.push_front(10);
            println!("contains_value: after list.push_front(10) = {:?}", list); // { head: Some(Node { value: 10, next: None }) }
            list.push_front(20);
            println!("contains_value: after list.push_front(20) = {:?}", list); // { head: Some(Node { value: 20, next: Some(Node { value: 10, next: None }) }) }

            assert!(list.contains(10));
            assert!(!list.contains(99));
        }
    }
}
