fn main() {
    //Variables (let)

    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    //variables (consts)

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("The value of const is: {THREE_HOURS_IN_SECONDS}");
    //always immutable
    //could be declared in any scope
    //only constant values (don't runtime values)

    //Shadowing

    let y = 5;

    let y = y + 1;

    // let y = 1000; //when add this line: warning unused variable: `y` ->  let y = y + 1;

    // y = 7; //runtime error, add mut (cannot assign twice to immutable variable)

    {
        let y = y * 2;
        println!("The value of x in the inner scope is: {y}");
    }

    println!("The value of x is: {y}");

    //Shadowing creates a new variable whith the same name
    //Shadowing thus spares us from having to come up with different names, such as spaces_str and spaces_num
    let spaces = "here spaces is type of string, but number above";
    // let spaces mut = "here spaces is type of string, but number above"; //runtime error, not allowed to mutate a variable's type
    println!("{spaces}");
    let spaces = spaces.len();
    println!("{spaces}");

    //Data types

    // let guess = "42".parse().expect("Not a number!"); //runtime error, type isn't especified
    let guess: u32 = "42".parse().expect("Not a number!");

    //Tuples

    let tup: (i32, f64, u8) = (500, 6.4, 1);

    //Arrays

    let arr: [i32; 5] = [1, 2, 3, 4, 5];

    let a = [3; 5]; //declared an array with five positions with value 3
}
