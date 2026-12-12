// Operation Aritmethic
// let = declaration
// mut = mutable (value changable)
// println = print
// ! = macro

fn main () {
    let mut balance = 1000;
    let topup = 500;
    let transaction = 200;
    let jackpot = 10;
    let sharing = 4;
    let modulo = 3;

    println!("Start balance: {}", balance);

    balance = balance + topup;
    println!("Balance after topup: {}", balance);

    balance = balance - transaction;
    println!("Balance after transaction: {}", balance);

    balance *= jackpot;
    println!("Balance after hit the jackpot: {}", balance);

    balance /= sharing;
    println!("Balance after share with friends: {}", balance);

    balance %= modulo;
    println!("Left balance after modulo: {}", balance);
}

// Delete the comment on this section and type comment on the main function above to see this result
// Compound assignment
/*
fn main () {
    let mut balance = 1000;
    let topup = 500;
    let transaction = 200;
    let jackpot = 10;
    let sharing = 4;
    let modulo = 3;

    println!("Start balance: {}", balance);

    balance += topup;
    println!("Balance after topup: {}", balance);

    balance -= transaction;
    println!("Balance after transaction: {}", balance);

    balance *= jackpot;
    println!("Balance after hit the jackpot: {}", balance);

    balance /= sharing;
    println!("Balance after share with friends: {}", balance);

    balance %= modulo;
    println!("Left balance after modulo: {}", balance);
}
*/
