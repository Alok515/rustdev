use rand::Rng;
use std::io::{self, Write};

fn read_trimmed_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}

fn ask_play_again() -> bool {
    loop {
        print!("Play again? (yes/no): ");
        io::stdout().flush().unwrap();
        let ans = read_trimmed_line();
        match ans.to_lowercase().as_str() {
            "yes" | "y" => return true,
            "no" | "n"  => return false,
            other => {
                println!("I didn't understand \"{}\". Please answer 'yes' or 'no'.", other);
            }
        }
    }
}

fn main() {
    println!("Welcome to the Guessing Game!");
    println!("I'll pick a number between 1 and 100. Try to guess it.");

    loop { // outer loop: play games until user says no
        let secret = rand::thread_rng().gen_range(1..=100);
        // Uncomment to debug:
        // println!("(debug) secret = {}", secret);

        let mut attempts = 0;
        println!("\nI have picked a number between 1 and 100. Enter your guesses.");
        println!("Type 'quit' any time to give up this round.");

        loop { // inner loop: guesses for current secret
            print!("Enter your guess: ");
            io::stdout().flush().unwrap();
            let input = read_trimmed_line();

            if input.eq_ignore_ascii_case("quit") {
                println!("You gave up. The number was {}.", secret);
                break;
            }

            let guess: u32 = match input.parse() {
                Ok(n) => n,
                Err(_) => {
                    println!("Please enter a valid integer between 1 and 100 (or 'quit').");
                    continue;
                }
            };

            attempts += 1;

            if guess < 1 || guess > 100 {
                println!("Out of range — guess between 1 and 100.");
                continue;
            }

            if guess < secret {
                println!("Too small!");
            } else if guess > secret {
                println!("Too big!");
            } else {
                println!("🎉 Correct! You guessed it in {} attempt{}.", attempts, if attempts == 1 { "" } else { "s" });
                break;
            }
        }

        // Ask whether to play again
        if !ask_play_again() {
            println!("Thanks for playing — goodbye!");
            break;
        }
    }
}
