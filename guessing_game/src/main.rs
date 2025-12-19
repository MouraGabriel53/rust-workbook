//Cargo.lock file save all dependencies versions to, in the next builds, don't figure out versions again

//brings io module from local lib std
//crate::module::item
//:: - sintatic/logic separator (Namespace)
//:: - path to get an algorithm in the hard disk
use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("===== Welcome to Guessing Number Game =====");

    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    // println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess:");

        //by default all rust variables are immutable (after declare, the value won't changed)
        //add mut before variable name to become mutable
        let mut guess: String = String::new(); //String comes from Prelude

        //String::new() return an instance of type String (Associated Function). Isn't an object calling a method like this some.method(). Isn't a Class
        //new is an associated function of the String type. An associated function is a function that’s implemented on a type, in this case String
        //it's a associated function to the type String

        //Prelude it's a module (std::prelude::v1::*) that brings itens like String, Option and Result
        //without Prelude std::vec::Vec::new()
        //Prelude is automatic injeted by Rust

        io::stdin() //call the stdin function from the io module
            //calls the read_line method and also passing &mut guess as the argument to read_line to tell it what string to store the user input in
            //use reference to write the user typed data
            //make this reference mutable &mut
            //& load the memory address of the variable, mut allow to append the data in guess variable
            .read_line(&mut guess)
            //read_line return a Result type of enum (variants of a possible result, in ths case enums of Result are ok and Err)
            //Result could be an Err, expect catch this error and stop the program execution
            //If Result ok, expect return the user typed value
            .expect("Failed to read line"); //If some error occurs the program will crash (don't recommended use expect, you should write error handling correct)

        //convert guess to number, because guess was returned as String and cmp expect a number

        println!("You guessed: {guess}");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            //match is like switch case (arms pattern)
            Ordering::Less => println!("Too smal!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }

    //Test/Debug

    // println!("2 - Please input your guess:");

    // io::stdin().read_line(&mut guess).expect("Ops");

    // println!(
    //     "Debug to see that & append values (real memory value): {:?}",
    //     guess
    // );
}
