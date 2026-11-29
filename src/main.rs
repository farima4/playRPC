use rand::RngExt;
use std::io;

enum MatchResults {
    BadInput,
    PlayerWon,
    ComputerWon,
    Draw,
}

fn process_game(player: &str, computer: &str) -> MatchResults {
    if player == computer {
        MatchResults::Draw
    } else if player == "rock" {
        if computer == "paper" {
            MatchResults::ComputerWon
        } else {
            MatchResults::PlayerWon
        }
    } else if player == "paper" {
        if computer == "rock" {
            MatchResults::PlayerWon
        } else {
            MatchResults::ComputerWon
        }
    } else if player == "scissors" {
        if computer == "rock" {
            MatchResults::ComputerWon
        } else {
            MatchResults::PlayerWon
        }
    } else {
        MatchResults::BadInput
    }
}

fn main() {
    println!("Rock Paper Scissors!");
    println!(
        "You will play against the computer, now chose your moves! enter \"quit\" when you wish to end the game!"
    );

    let mut wins: i32 = 0;
    let mut loses: i32 = 0;
    let mut input;

    let mut rng = rand::rng();

    let options = ["rock", "paper", "scissors"];

    loop {
        //print!("\nI play:");
        input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read the line!");
        input = input.to_lowercase();
        input = input.trim().to_string();

        if input == "quit" {
            if wins + loses == 0 {
                println!("You played no games in this session!");
                break;
            }
            println!(
                "You ended the game with a {}% win ratio!",
                format!("{:.2}", (wins as f64 / (wins + loses) as f64) * 100.0)
            );
            break;
        }

        let computer = options[rng.random_range(0..3)];

        println!("You: {}\nComputer: {}\n", &input, &computer);

        let results = process_game(&input, &computer);

        match results {
            MatchResults::BadInput => {
                println!(
                    "Bad Input detected! You must choose between \"rock\", \"paper\", \"scissors\" and \"quit\"!"
                );
            }
            MatchResults::Draw => {
                println!(
                    "It's a tie! You are now at {} wins, {} loses!",
                    &wins, &loses
                );
            }
            MatchResults::PlayerWon => {
                wins += 1;
                println!("You Won! You are now at {} wins, {} loses!", &wins, &loses);
            }
            MatchResults::ComputerWon => {
                loses += 1;
                println!("You Lost! You are now at {} wins, {} loses!", &wins, &loses);
            }
        }
        print!("\x1B[2J\x1B[1;1H");
    }
}
