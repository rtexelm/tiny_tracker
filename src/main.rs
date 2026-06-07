use std::fs::{OpenOptions, read_to_string};
use std::io;

enum UserAnswer {
    Yes,
    No,
}

fn add_to_log(ans: UserAnswer) -> io::Result<()> {
    // println!("Will log your response when the database is connected");
    use io::Write;

    // check if there is an entry for today's date
    // check if the last date is consecutive, if not enter false
    // create variable for the streak total
    // if there is none add entry and increment streak total

    let exercised = matches!(ans, UserAnswer::Yes);

    let today = chrono::Local::now().date_naive();
    let today_str = today.to_string();
    let yesterday = today - chrono::Duration::days(1);
    let yesterday_str = yesterday.to_string();

    let contents = read_to_string("exercise-log.txt").unwrap_or_default();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("exercise-log.txt")?;

    let is_consecutive = contents
        .lines()
        .last()
        .map_or(false, |line| line.starts_with(&yesterday_str));

    let already_logged = contents
        .lines()
        .last()
        .map_or(false, |line| line.starts_with(&today_str));

    let streak = if !exercised {
        0
    } else if !is_consecutive {
        1
    } else {
        contents
            .lines()
            .rev()
            .take_while(|line| line.ends_with("true"))
            .count()
            + 1
    };

    if already_logged {
        println!("Already logged for today, streak is {}", &streak);
        return Ok(());
    }

    if !is_consecutive {
        writeln!(file, "break")?
    };

    writeln!(file, "{}, {}", today, exercised)?;

    println!("Current streak: {} days", streak);

    Ok(())
}

fn main() -> io::Result<()> {
    // Program to track if you have exercised daily
    // Ask user
    // Add answer with date to db
    // output a response

    let question = "Have you exercised today?";
    let mut input = String::new();
    let answer: UserAnswer;

    println!("{}", question);

    // match the input and assign it a UserAnswer type
    loop {
        input.clear();
        io::stdin().read_line(&mut input)?;
        match input.trim().to_lowercase().as_str() {
            "y" => {
                answer = UserAnswer::Yes;
                break;
            }
            "n" => {
                answer = UserAnswer::No;
                break;
            }
            _ => {
                println!("You answered: {}", input.trim());
                println!("Cannot process that, enter only 'y' or 'n'");
            }
        }
    }

    add_to_log(answer)?;

    Ok(())
}
