fn main() {
    //exercise1();
    //exercises2();
    //exercise3();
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