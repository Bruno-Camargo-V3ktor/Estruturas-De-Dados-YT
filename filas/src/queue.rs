pub struct Queue<T> {
    elements: Vec<Option<T>>,
    start: usize,
    end: usize,
    total: usize,
}

impl<T> Queue<T> {
    pub fn new(size: usize) -> Self {
        let mut elements = Vec::with_capacity(size);
        for _ in 0..size {
            elements.push(None);
        }

        Self { elements: elements, start: 0, end: 0, total: 0}
    }

    pub fn insert(&mut self, element: T) -> bool {
        if !self.is_full() {
            self.elements[self.end] = Some(element);
            self.end = self.increment_value(self.end);
            self.total += 1;
            true
        } else { false }
    }

    pub fn remove(&mut self) -> Option<T> {
        if !self.is_empty() {
            let value = self.elements[self.start].take();
            self.start = self.increment_value(self.start);
            self.total -= 1;
            value
        } else {
            None
        }
    }

    pub fn size(&self) -> usize {
        self.total
    }

    pub fn is_full(&self) -> bool {
        self.total == self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.total == 0    
    }

    fn increment_value(&self, value: usize) -> usize {
        if value+1 > self.elements.len() - 1 { 0 }
        else { value+1 }
    }  
}