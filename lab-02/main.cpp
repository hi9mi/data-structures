#include <iostream>
#include <stdexcept>
#include <vector>

template <typename T> class Stack {
private:
  std::vector<T> elements;

public:
  void push(const T &value) { elements.push_back(value); }

  bool empty() const { return elements.empty(); }

  std::size_t size() const { return elements.size(); }

  const T &top() const {
    if (empty()) {
      throw std::runtime_error("Stack is empty");
    }

    return elements.back();
  }

  void pop() {
    if (empty()) {
      throw std::runtime_error("Stack is empty");
    }

    elements.pop_back();
  }

  void clear() { elements.clear(); }

  void print() const {
    // int n = static_cast<int>(elements.size());
    // for (int i = n - 1; i >= 0; i--) {
    //   std::cout << elements[i] << "\n";
    // }
    if (empty()) {
      std::cout << "Stack is empty. Nothing to print\n";
      return;
    }

    for (auto it = elements.rbegin(); it != elements.rend(); it++) {
      std::cout << *it << "\n";
    }
  }
};

int main() {
  Stack<int> stack;

  int n;

  std::cout << "Enter stack size: ";

  if (!(std::cin >> n) || n < 0) {
    std::cout << "Invalid stack size\n";
    return 1;
  }

  if (n > 0) {
    std::cout << "Enter stack elements: ";

    for (int i = 0; i < n; i++) {
      int element;

      if (!(std::cin >> element)) {
        std::cout << "Invalid stack element\n";
        return 1;
      }

      stack.push(element);
    }
  }

  std::cout << "Stack size before print: " << stack.size() << "\n";

  stack.print();

  std::cout << "Stack size after print: " << stack.size() << "\n";

  std::cout << "Clearing stack...\n";

  stack.clear();

  std::cout << "Stack size after clear: " << stack.size() << "\n";

  if (stack.empty()) {
    std::cout << "Stack is empty\n";
  }

  return 0;
}
