use crate::stack::Stack;

mod stack;

fn main() {
    let mut pilha1: Stack<u8> = Stack::new();
    pilha1.push(10);
    pilha1.push(20);
    pilha1.push(30);

    let valor_do_topo = pilha1.top();
    println!("{:?}", valor_do_topo);
    
    println!( "A pilha esta vazia: {}", pilha1.is_empty() );
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!("{:?}", pilha1.pop());
    println!( "A pilha esta vazia: {}", pilha1.is_empty() );
}