#include <iostream>
#include <utility>
#include <vector>

void printArray(const std::vector<int> &arr) {
  std::cout << "Array: ";

  bool first = true;

  for (int element : arr) {
    if (!first) {
      std::cout << ", ";
    }

    std::cout << element;
    first = false;
  }

  std::cout << "\n";
}

bool binarySearch(const std::vector<int> &arr, int target) {
  int left = 0;
  int right = static_cast<int>(arr.size()) - 1;

  while (left <= right) {
    int mid = left + (right - left) / 2;

    if (arr[mid] == target) {
      return true;
    }

    if (arr[mid] < target) {
      left = mid + 1;
    } else {
      right = mid - 1;
    }
  }

  return false;
}

void bubbleSort(std::vector<int> &arr) {
  int n = static_cast<int>(arr.size());

  for (int i = 0; i < n - 1; i++) {
    bool isSorted = true;

    for (int j = 0; j < n - i - 1; j++) {
      if (arr[j] > arr[j + 1]) {
        // int temp = arr[j];
        // arr[j] = arr[j + 1];
        // arr[j + 1] = temp;
        std::swap(arr[j], arr[j + 1]);

        isSorted = false;
      }
    }

    if (isSorted) {
      break;
    }
  }
}

void quickSort2(std::vector<int> &arr, int left, int right) {
  if (left >= right) {
    return;
  }

  int pivot = arr[left + (right - left) / 2];

  int i = left;
  int j = right;

  while (i <= j) {
    while (arr[i] < pivot) {
      i++;
    }

    while (arr[j] > pivot) {
      j--;
    }

    if (i <= j) {
      std::swap(arr[i], arr[j]);

      i++;
      j--;
    }
  }

  quickSort2(arr, left, j);
  quickSort2(arr, i, right);
}

int main() {
  int n;

  std::cout << "Enter array size: ";

  if (!(std::cin >> n) || n <= 0) {
    std::cout << "Invalid array size\n";
    return 1;
  }

  std::vector<int> arr(n);

  std::cout << "Enter array elements: ";

  for (int &element : arr) {
    if (!(std::cin >> element)) {
      std::cout << "Invalid array element\n";
      return 1;
    }
  }

  std::cout << "Before sort:\n";

  printArray(arr);

  std::cout << "After sort:\n";

  quickSort2(arr, 0, static_cast<int>(arr.size()) - 1);

  printArray(arr);

  int target;

  std::cout << "Enter search target: ";

  if (!(std::cin >> target)) {
    std::cout << "Invalid search target\n";
    return 1;
  }

  bool result = binarySearch(arr, target);

  if (result) {
    std::cout << "Element found\n";
  } else {
    std::cout << "Element not found\n";
  }

  return 0;
}

void selectionSort(std::vector<int> &arr) {
  int n = static_cast<int>(arr.size());

  for (int i = 0; i < n - 1; i++) {
    int smallestIdx = i;
    bool isSorted = true;

    for (int j = i + 1; j < n; j++) {
      if (arr[j] < arr[smallestIdx]) {
        smallestIdx = j;
      }

      if (arr[j - 1] > arr[j]) {
        isSorted = false;
      }
    }

    if (isSorted) {
      break;
    }

    int key = arr[smallestIdx];
    int j = smallestIdx - 1;

    while (j >= i) {
      arr[j + 1] = arr[j];
      j--;
    }
    arr[i] = key;

    // if (smallestIdx != i) {
    //   std::swap(arr[i], arr[smallestIdx]);
    // }

    // int temp = arr[i];
    // arr[i] = arr[smallestIdx];
    // arr[smallestIdx] = temp;
  }
}

void insertionSort(std::vector<int> &arr) {
  int n = static_cast<int>(arr.size());

  for (int i = 1; i < n; i++) {
    int key = arr[i];
    int j = i - 1;

    while (j >= 0 && key < arr[j]) {
      arr[j + 1] = arr[j];
      j--;
    }

    arr[j + 1] = key;
  }
}

std::vector<int> quickSort1(const std::vector<int> &arr) {
  if (arr.size() <= 1) {
    return arr;
  }

  int pivot = arr[arr.size() / 2];

  std::vector<int> less;
  std::vector<int> equal;
  std::vector<int> greater;

  for (int element : arr) {
    if (element == pivot) {
      equal.push_back(element);
      continue;
    }

    if (element < pivot) {
      less.push_back(element);
    } else {
      greater.push_back(element);
    }
  }

  less = quickSort1(less);
  greater = quickSort1(greater);

  less.reserve(arr.size());

  less.insert(less.end(), equal.begin(), equal.end());
  less.insert(less.end(), greater.begin(), greater.end());

  return less;
}
