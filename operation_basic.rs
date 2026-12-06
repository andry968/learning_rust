// Operation Aritmethic
// let = declaration
// mut = mutable (value changable)
// println = print
// ! = macro

fn main () {
    let mut balance = 1000;
    let topup = 500;
    let transaction = 200;

    println!("Start balance: {}", balance);

    balance = balance + topup;
    println!("Balance after topup: {}", balance);

    balance = balance - transaction;
    println!("Balance after transaction: {}", balance);
}
