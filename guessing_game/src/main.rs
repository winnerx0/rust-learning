use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {

    println!("Guessing game");

   loop {
       println!("Enter number to guess");
   
       let mut guess = String::new();
   
       let secret_number = rand::thread_rng().gen_range(1..=100);
       
       io::stdin()
           .read_line(&mut guess)
           .expect("Failed to read line");
   
       let guess: u32 = match guess.trim().parse() {
           Ok(num) => num,
           Err(_) => continue,
       };
   
       match guess.cmp(&secret_number) {
           Ordering::Less => println!("Too small"),
           Ordering::Greater => println!("Too big"),
           Ordering::Equal => {
               println!("You win");
               break;
           }
       }
       
       println!("You guessed {guess} and the number was {secret_number}")
   }
}
