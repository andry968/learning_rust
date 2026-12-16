fn main() {
    println!("BASIC");
    let c: char = 'a';
    let emoji: char = '👻';
    let no: i32 = 10;
    let flo: f64 = 10.5;
    let word: String = "Example 1".to_string();
    let word2: &str = "Example 2😹";
    let reff: &String = &word; //only can use string1, the 2nd cant cz it mean &&str (Error)
    let value: bool = true;
    let mut changeable: i32 = 20;

    changeable = 10;

    println!(
        "Char: {} \nEmoji: {} \nInteger: {} \nFloat: {} \nString Explicit: {} \nString simple: {} \nString reference: {} \nBoolean: {} \nMutable: {}\n",
        c, emoji, no, flo, word, word2, reff, value, changeable
    );

    // Array
    println!("ARRAY");
    let random: [i32; 3] = [20, 40, 80];
    println!("First num: {} \nSecond num: {}\n", random[0], random[1]);

    let data: [&str; 2] = ["Ipan", "Indonesia"];
    println!("Name: {} \nFrom: {}\n", data[0], data[1]);
    // Cant do different data type in one line of array

    // Tuple
    println!("TUPLE");
    let pass: (&str, i32, bool) = ("Ipan", 238751, true);

    println!(
        "Name: {} \nPassword: {} \nValidate: {}\n", pass.0, pass.1, pass.2
    );
    // Or
    /*
    println!("Name: {}", pass.0);
    println!("Password: {}", pass.1);
    println!("Validate: {}", pass.2);
    */

    // Casting
    println!("CASTING");
    let float: f64 = 32.7;
    let int: i32 = float as i32;
    println!("Float: {} \nInteger: {}", float, int);
}
