use std::fmt;
use std::io::{self, Write};

struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    count: usize,
}

impl<T> LinkedList<T> {
    fn new() -> Self {
        LinkedList {
            head: None,
            count: 0,
        }
    }

    fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    fn size(&self) -> usize {
        self.count
    }

    fn push_front(&mut self, value: T) {
        let new_head = Some(Box::new(Node {
            value,
            next: self.head.take(),
        }));
        self.head = new_head;
        self.count += 1;
    }

    fn pop_front(&mut self) -> Option<T> {
        let node = self.head.take()?;
        self.head = node.next;
        self.count -= 1;
        Some(node.value)
    }

    fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    fn front_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.value)
    }

    fn push_back(&mut self, value: T) {
        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }
        *current = Some(Box::new(Node { value, next: None }));
        self.count += 1;
    }

    fn back(&self) -> Option<&T> {
        let mut current = self.head.as_deref()?;

        while let Some(node) = current.next.as_deref() {
            current = node;
        }

        Some(&current.value)
    }

    fn back_mut(&mut self) -> Option<&mut T> {
        let mut current = self.head.as_deref_mut()?;

        while let Some(node) = current.next.as_deref_mut() {
            current = node;
        }

        Some(&mut current.value)
    }

    fn pop_back(&mut self) -> Option<T> {
        let mut current = &mut self.head;

        while current.as_ref()?.next.is_some() {
            current = &mut current.as_mut()?.next;
        }
        let node = current.take()?;
        self.count -= 1;

        Some(node.value)
    }

    fn clear(&mut self) {
        while self.pop_front().is_some() {}
    }

    fn iter<'a>(&'a self) -> Iter<'a, T> {
        Iter {
            current: self.head.as_deref(),
        }
    }

    fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            current: self.head.as_deref_mut(),
        }
    }

    fn reverse(&mut self) {
        let mut current = self.head.take();
        let mut previous = None;
        while let Some(mut node) = current {
            let next = node.next.take();
            node.next = previous;
            previous = Some(node);
            current = next;
        }

        self.head = previous;
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        self.clear();
    }
}

struct Iter<'a, T> {
    current: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current?;
        self.current = node.next.as_deref();
        Some(&node.value)
    }
}

struct IterMut<'a, T> {
    current: Option<&'a mut Node<T>>,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current.take()?;
        self.current = node.next.as_deref_mut();
        Some(&mut node.value)
    }
}

struct IntoIter<T> {
    list: LinkedList<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.list.pop_front()
    }
}

impl<'a, T> IntoIterator for &'a LinkedList<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut LinkedList<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T> IntoIterator for LinkedList<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { list: self }
    }
}

impl<T> FromIterator<T> for LinkedList<T> {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        let mut list = Self::new();
        list.extend(iter);
        list
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Extend<T> for LinkedList<T> {
    fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = T>,
    {
        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }

        for value in iter {
            let node = current.insert(Box::new(Node { value, next: None }));
            current = &mut node.next;
            self.count += 1;
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self).finish()
    }
}

fn main() {
    let mut input = String::new();

    print!("Enter list size: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let n = match input.trim().parse::<usize>() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid list size");
            return;
        }
    };

    input.clear();

    if n > 0 {
        print!("Enter list elements: ");
        io::stdout().flush().unwrap();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
    }

    let list = match input
        .split_whitespace()
        .map(|value| value.parse::<i32>())
        .collect::<Result<LinkedList<i32>, _>>()
    {
        Ok(list) => list,
        Err(_) => {
            println!("Invalid list element");
            return;
        }
    };

    if list.size() != n {
        println!("Invalid number of elements");
        return;
    }

    println!("Source list before split: {list:?}");

    let (positive, negative) = split_list(&list);

    println!("Positive list: {positive:?}");
    println!("Negative list: {negative:?}");

    println!("Source list after split: {list:?}");
}

fn split_list(source: &LinkedList<i32>) -> (LinkedList<i32>, LinkedList<i32>) {
    let mut positive = LinkedList::new();
    let mut negative = LinkedList::new();

    for &value in source {
        if value.is_positive() {
            positive.push_front(value);
        } else if value.is_negative() {
            negative.push_front(value);
        }
    }

    positive.reverse();
    negative.reverse();

    (positive, negative)
}
