#include <iostream>
#include <utility>

template <typename T> struct Node {
  T value;
  Node<T> *next = nullptr;
};

template <typename T> class LinkedList {
private:
  Node<T> *head = nullptr;
  Node<T> *tail = nullptr;
  std::size_t count = 0;

  void swap(LinkedList<T> &other) noexcept {
    std::swap(head, other.head);
    std::swap(tail, other.tail);
    std::swap(count, other.count);
  }

public:
  class Iterator {
  private:
    const Node<T> *current;

  public:
    Iterator(const Node<T> *node) : current(node) {}

    const T &operator*() const { return current->value; }

    Iterator &operator++() {
      current = current->next;
      return *this;
    }

    bool operator!=(const Iterator &other) const {
      return current != other.current;
    }
  };

  LinkedList() = default;

  LinkedList(const LinkedList<T> &other) {
    try {
      const Node<T> *current = other.head;

      while (current) {
        push_back(current->value);
        current = current->next;
      }
    } catch (...) {
      clear();

      throw;
    }
  }

  LinkedList<T> &operator=(const LinkedList<T> &other) {
    if (this == &other) {
      return *this;
    }

    LinkedList<T> temp(other);

    swap(temp);

    return *this;
  }

  Iterator begin() const { return Iterator{head}; }

  Iterator end() const { return Iterator{nullptr}; }

  bool empty() const { return head == nullptr; }

  std::size_t size() const { return count; }

  void push_back(const T &value) {
    Node<T> *node = new Node<T>{value};

    if (empty()) {
      head = node;
    } else {
      tail->next = node;
    }

    tail = node;
    count++;
  }

  void print() const {
    if (empty()) {
      std::cout << "List is empty\n";
      return;
    }

    for (const auto &value : *this) {
      std::cout << value << "\n";
    }
  }

  void clear() {
    Node<T> *current = head;

    while (current) {
      Node<T> *currentNext = current->next;

      delete current;
      current = currentNext;
    }

    head = nullptr;
    tail = nullptr;
    count = 0;
  }

  ~LinkedList() { clear(); }
};

void splitList(const LinkedList<int> &source, LinkedList<int> &positive,
               LinkedList<int> &negative) {
  for (const auto &value : source) {
    if (value > 0) {
      positive.push_back(value);
    } else if (value < 0) {
      negative.push_back(value);
    }
  }
}

int main() {
  LinkedList<int> list;
  int n;
  std::cout << "Enter list size: ";

  if (!(std::cin >> n) || n < 0) {
    std::cout << "Invalid list size\n";
    return 1;
  }

  if (n > 0) {
    std::cout << "Enter list elements: ";

    for (int i = 0; i < n; i++) {
      int element;

      if (!(std::cin >> element)) {
        std::cout << "Invalid list element\n";
        return 1;
      }

      list.push_back(element);
    }
  }

  std::cout << "Source list before split: \n";
  list.print();

  LinkedList<int> positive;
  LinkedList<int> negative;

  splitList(list, positive, negative);

  std::cout << "Positive list: \n";
  positive.print();
  std::cout << "Negative list: \n";
  negative.print();

  std::cout << "Source list after split: \n";
  list.print();

  return 0;
}
