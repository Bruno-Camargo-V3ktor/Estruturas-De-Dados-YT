use crate::stack::Stack;

mod stack;

fn main() {
    let mut pilha1 = Stack::new();
    pilha1.push(10);
    pilha1.push(20);
    pilha1.push(30);

    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
}
