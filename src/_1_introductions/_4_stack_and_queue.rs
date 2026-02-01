pub mod stack {
    /*!
    # Stack (LIFO)

    ## Technical Explanation
    Stack is a linear data structure that follows
    Last In, First Out (LIFO).

    Push and pop operations are performed at the top.
    ### Mainly three basic operations are performed in the stack:
    - Push: adds an element to the collection.
    - Pop: removes an element from the collection. A pop can result in stack underflow if the stack is empty.
    - Peek or Top: returns the top item without removing it from the stack.

    ## Bahasa Bayi 🍼
    Stack itu seperti tumpukan piring:
    - Piring terakhir ditaruh
    - Diambil pertama

    ## Real-World Usage
    - Function call stack
    - Undo / Redo
    - Expression evaluation

    ## Rust Implementation
    Vec<T> is a perfect stack abstraction.

    penjelasan tambahan:
    - Satu ujung saja
    - Aman & simpel
    - Dipakai di mana-mana (tanpa sadar)
    */

    #[derive(Debug)]
    pub struct Stack {
        data: Vec<i32>,
    }

    impl Stack {
        pub fn new() -> Self {
            Self { data: Vec::new() }
        }

        /// Push value onto stack
        ///
        /// Time Complexity: O(1) amortized
        pub fn push(&mut self, value: i32) {
            self.data.push(value);
        }

        /// Pop value from stack
        ///
        /// Time Complexity: O(1)
        pub fn pop(&mut self) -> Option<i32> {
            self.data.pop()
        }

        /// Peek top value
        ///
        /// Time Complexity: O(1)
        pub fn peek(&self) -> Option<i32> {
            self.data.last().copied()
        }

        pub fn is_empty(&self) -> bool {
            self.data.is_empty()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn stack_operations() {
            println!("stack_operations: start");

            let mut stack = Stack::new();
            println!("initial stack = {:?}", stack); // Stack { data: [] }

            stack.push(10);
            println!("after push(10) = {:?}", stack); // Stack { data: [10] }

            stack.push(20);
            println!("after push(20) = {:?}", stack); // Stack { data: [10, 20] }

            assert_eq!(stack.peek(), Some(20));
            println!("after peek = {:?}", stack); // Stack { data: [10, 20] }

            assert_eq!(stack.pop(), Some(20));
            println!("after pop() = {:?}", stack); // Stack { data: [10] }

            assert_eq!(stack.pop(), Some(10));
            println!("after pop() = {:?}", stack); // Stack { data: [] }

            assert!(stack.is_empty());
            println!("final stack = {:?}", stack); // Stack { data: [] }
        }
    }
}

pub mod queue {
    /*!
    # Queue (FIFO)

    ## Technical Explanation
    Queue is a linear data structure that follows
    First In, First Out (FIFO).

    Elements are added ("enqueued") at the rear / back end and removed ("dequeued") from the front

    ## Bahasa Bayi 🍼
    Queue itu seperti antrian:
    - Datang duluan
    - Dilayani duluan

    ## Real-World Usage
    - Job queue
    - Message broker
    - Request handling

    ## Rust Implementation
    VecDeque<T> provides O(1) enqueue & dequeue.

    penjelasan tambahan:
    - Dua ujung
    - Fair (FIFO)
    - Tulang punggung sistem async & backend
    */

    use std::collections::VecDeque;

    #[derive(Debug)]
    pub struct Queue {
        data: VecDeque<i32>,
    }

    impl Queue {
        pub fn new() -> Self {
            Self {
                data: VecDeque::new(),
            }
        }

        /// Add element to the back
        ///
        /// Time Complexity: O(1)
        pub fn enqueue(&mut self, value: i32) {
            self.data.push_back(value);
        }

        /// Remove element from the front
        ///
        /// Time Complexity: O(1)
        pub fn dequeue(&mut self) -> Option<i32> {
            self.data.pop_front()
        }

        pub fn peek(&self) -> Option<i32> {
            self.data.front().copied()
        }

        pub fn is_empty(&self) -> bool {
            self.data.is_empty()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn queue_operations() {
            println!("queue_operations: start");

            let mut queue = Queue::new();
            println!("initial queue = {:?}", queue); // initial queue = Queue { data: [] }

            queue.enqueue(10);
            println!("after enqueue(10) = {:?}", queue); // after enqueue(10) = Queue { data: [10] }

            queue.enqueue(20);
            println!("after enqueue(20) = {:?}", queue); // after enqueue(20) = Queue { data: [10, 20] }

            assert_eq!(queue.peek(), Some(10));
            println!("after peek = {:?}", queue); // after peek = Queue { data: [10, 20] }

            assert_eq!(queue.dequeue(), Some(10));
            println!("after dequeue() = {:?}", queue); // after dequeue() = Queue { data: [20] }

            assert_eq!(queue.dequeue(), Some(20));
            println!("after dequeue() = {:?}", queue); // after dequeue() = Queue { data: [] }

            assert!(queue.is_empty());
            println!("final queue = {:?}", queue); // final queue = Queue { data: [] }
        }
    }
}
