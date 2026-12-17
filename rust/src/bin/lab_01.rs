use std::cmp::Ordering::{Equal, Greater, Less};
use std::io::{self, Write};

fn main() {
    let mut input = read_input("Enter array size: ");

    let n = match input.trim().parse::<usize>() {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid array size");
            return;
        }
    };

    input = read_input("Enter array elements: ");

    let mut arr = match input
        .split_whitespace()
        .map(|value| value.parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()
    {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid array element");
            return;
        }
    };

    if arr.len() != n {
        println!("Invalid number of elements");
        return;
    }

    println!("Before sort: {:?}", arr);

    quick_sort(&mut arr);

    println!("After sort: {:?}", arr);

    input = read_input("Enter target element: ");

    let target = match input.trim().parse::<i32>() {
        Ok(value) => value,
        _ => {
            println!("Invalid target");
            return;
        }
    };

    match binary_search(&arr, &target) {
        Some(value) => println!("Element found, index equals: {value}"),
        None => println!("Element not found"),
    }
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input
}

fn bubble_sort<T: PartialOrd>(arr: &mut [T]) {
    let n = arr.len();

    if n < 2 {
        return;
    }

    for i in 0..n - 1 {
        let mut is_sorted = true;

        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                is_sorted = false;
            }
        }

        if is_sorted {
            break;
        }
    }
}

fn selection_sort<T: PartialOrd + std::fmt::Debug>(arr: &mut [T]) {
    let n = arr.len();

    if n < 2 {
        return;
    }

    for i in 0..n - 1 {
        let mut sm_idx = i;

        for j in (i + 1)..n {
            if arr[j] < arr[sm_idx] {
                sm_idx = j;
            }
        }

        if i != sm_idx {
            arr.swap(i, sm_idx);
        }
    }
}

fn insertion_sort<T: PartialOrd>(arr: &mut [T]) {
    let n = arr.len();

    for i in 1..n {
        let mut j = i;
        while j > 0 && arr[j] < arr[j - 1] {
            arr.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn quick_sort<T: PartialOrd>(arr: &mut [T]) {
    if arr.len() < 2 {
        return;
    }

    let pivot_idx = partition(arr);

    let (left, right) = arr.split_at_mut(pivot_idx);

    quick_sort(left);
    quick_sort(&mut right[1..]);
}

fn partition<T: PartialOrd>(arr: &mut [T]) -> usize {
    let n = arr.len();

    arr.swap(n / 2, n - 1);

    let (elements, pivot) = arr.split_at_mut(n - 1);

    let mut store_idx = 0;

    for i in 0..elements.len() {
        if elements[i] < pivot[0] {
            elements.swap(store_idx, i);
            store_idx += 1
        }
    }

    arr.swap(store_idx, n - 1);

    store_idx
}

fn binary_search<T: PartialOrd>(arr: &[T], target: &T) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();

    while left < right {
        let mid = left + (right - left) / 2;
        let current = &arr[mid];

        match current.partial_cmp(target) {
            Some(Equal) => return Some(mid),
            Some(Less) => left = mid + 1,
            Some(Greater) => right = mid,
            None => return None,
        }
    }

    None
}
