use std::io::{self, Write};

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input
}

struct Stack<T> {
    data: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn size(&self) -> usize {
        self.data.len()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn push(&mut self, value: T) {
        self.data.push(value);
    }

    fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    fn top(&self) -> Option<&T> {
        self.data.last()
    }

    fn clear(&mut self) {
        self.data.clear();
    }

    fn print(&self)
    where
        T: std::fmt::Debug,
    {
        println!("Print stack elements:");

        if self.is_empty() {
            println!("Stack is empty");
            return;
        }

        for value in self.data.iter().rev() {
            println!("{:?}", value);
        }
    }
}

fn main() {
    let mut stack = Stack::<i32>::new();

    let input = read_input("Enter stack size: ");

    let n = match input.trim().parse::<usize>() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid stack size");
            return;
        }
    };

    if n > 0 {
        let input = read_input("Enter stack elements: ");

        let elements = match input
            .split_whitespace()
            .map(|value| value.parse::<i32>())
            .collect::<Result<Vec<i32>, _>>()
        {
            Ok(value) => value,
            Err(_) => {
                println!("Invalid stack element");
                return;
            }
        };

        if elements.len() != n {
            println!("Invalid number of elements");
            return;
        }

        for value in elements {
            stack.push(value);
        }
    }

    println!("\nInitial stack:");
    println!("Size: {}", stack.size());
    println!("Empty: {}", stack.is_empty());

    stack.print();

    match stack.top() {
        Some(value) => println!("Top element: {value}"),
        None => println!("Stack is empty"),
    }

    match stack.pop() {
        Some(value) => println!("Removed element: {value}"),
        None => println!("Nothing to remove"),
    }

    println!("\nStack after pop:");
    stack.print();

    println!("\nClearing stack...");
    stack.clear();

    println!("Size: {}", stack.size());
    println!("Empty: {}", stack.is_empty());

    stack.print();
}
