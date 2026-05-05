
fn main() {
    //exercise1();
    //exercises2();
    //exercise3();
    //exercise4();
    //exercise5();
    exercise6();
}



fn exercise1() {
    let  x = 5;
    println!("The value of x is: {}", x);
    let  y = x + 1;
    println!("The value of y is: {}", y);

    let mut z = 40;
    println!("The value of z is: {}", z);

    z = 47;
    println!("The value of z is: {}", z);
}

fn exercises2(){
    let mut value_terminal = String::new();
    println!("Digite um valor:");

    std::io::stdin().read_line(&mut value_terminal).expect("Failed to read line");

    let value: i32 = value_terminal.trim().parse().expect("Please type a number");
    println!("The value you typed is: {}", value);

}

fn exercise3(){
    const MAX_POINTS: u32 = 100_000;
    println!("The value of MAX_POINTS is: {}", MAX_POINTS);
}

fn exercise4(){
    let mut input1 = String::new();
    let mut input2 = String::new();

    println!("Digite o primeiro número:");
    std::io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");

    println!("Digite o segundo número:");
    std::io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");

    let number1: i32 = input1.trim().parse().expect("Digite um número válido");
    let number2: i32 = input2.trim().parse().expect("Digite um número válido");

    let sum = number1 + number2;
    println!("The sum of {} and {} is: {}", number1, number2, sum);

    let difference = number1 - number2;
    println!("The difference of {} and {} is: {}", number1, number2, difference);

    let product = number1 * number2;
    println!("The product of {} and {} is: {}", number1, number2, product);

    if number2 != 0 {
        let quotient = number1 / number2;
        println!("The quotient of {} and {} is: {}", number1, number2, quotient);
    } else {
        println!("Cannot divide by zero");
    }
}

fn exercise5(){
    let mut input = String::new();
    println!("Digite uma letra:");

    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    let letter = input.trim();
    println!("The letter you typed is: {}", letter);

    if letter.len() != 1 {
        println!("Please type a single letter");
        return;
    }

    if teste(letter.chars().next().unwrap()) {
        println!("The letter {} is a lowercase vowel", letter);
    } else {
        println!("The letter {} is not a lowercase vowel", letter);
    }

    fn teste (c: char) -> bool {
        c.is_alphabetic() && c.is_lowercase() && (c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u')
    }
}

fn exercise6(){

    let mut input = String::new();
    println!("Digite um número decimal:");
    std::io::stdin().read_line(&mut input).expect("Failed to read line");

    let number: f32 = input.trim().parse().expect("Digite um número decimal válido");
    println!("The number you typed is: {}", number);

    println!("{} and the multiple of it is {}", number, number * 2.0);
    println!("{} and the half of it is {}", number, number / 2.0);
}