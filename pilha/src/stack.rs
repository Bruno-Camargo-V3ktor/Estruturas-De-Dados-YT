pub struct Stack<T> {
    elements: Vec<T>,
    tail: usize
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
        self.tail = self.elements.len() - 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if !self.elements.is_empty() {
            let element = self.elements.remove(self.tail);
            self.tail = self.tail.checked_sub(1).unwrap_or_default();
            Some(element)
        }
        else { None }
    }

    pub fn top(&self) -> Option<&T> {
        self.elements.get(self.tail)
    }

    pub fn is_empty(&self) -> bool {
        self.elements.len() == 0
    } 
}