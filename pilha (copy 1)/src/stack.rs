pub struct Stack<T> {
    elements: Vec<T>,
    tail: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self {
            elements: vec![],
            tail: 0
        }
    }

    pub fn push(&mut self, e: T) {
        self.elements.push(e);
        self.tail += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.tail == 0 {
            return None;
        }

        let element = self.elements.remove(self.tail - 1);
        self.tail -= 1;

        return Some(element);
    }

    pub fn top(&self) -> Option<&T> {
        self.elements.get(self.tail - 1)
    }

    pub fn is_empty(&self) -> bool {
        self.tail == 0
    }
}