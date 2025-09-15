use crate::queue::Queue;

mod queue;

fn main() {
    let mut queue = Queue::new(4);
    
    queue.insert(10);
    queue.insert(20);
    queue.insert(30);
    queue.insert(40);

    println!("{:?}", queue.remove());
    println!("{:?}", queue.remove());
    println!("Size queue: {}", queue.size());

    queue.insert(10);
    queue.insert(20);
    println!("Size queue: {}", queue.size());

    println!("{:?}", queue.remove());
    println!("{:?}", queue.remove());
    println!("{:?}", queue.remove());
    println!("{:?}", queue.remove());
    println!("{:?}", queue.remove());
    println!("Size queue: {}", queue.size());
}
