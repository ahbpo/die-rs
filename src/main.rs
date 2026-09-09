use rand::{self, RngExt};
use regex::{Match, Regex};
use std::io::Write;

#[cfg(test)]
mod tests;

const HELP_TEXT: &str = "\
Usage: die [OPTION] [NOTATION]

  -h, --help        display this text
  -v, --version     print program version
  -it               run interactively";

const VERSION: &str = "1.0.0";

const INTER_HELP: &str = "\
die interactive help (dih)

  help          display help
  quit, exit    exit the program
  XdY           roll a die";

fn main() {
    let mut args = std::env::args();
    if args.len() > 2 {
        println!("only input one argument per call\nfor multiple rolls try die -it");
        return;
    } else if args.len() == 1 {
        println!("for help, run \"die -h\"\nfor interactive mode, run \"die -it\"");
        return;
    }
    let arg = args.nth(1).unwrap();

    match arg.as_str() {
        "-h" | "--help" => {
            println!("{}", HELP_TEXT);
            return;
        }
        "-v" | "--version" => {
            println!("die version {}", VERSION);
            return;
        }
        "-it" => {
            interactive();
            return;
        }
        _ => {
            if !is_valid_notation(arg.as_str()) {
                return;
            }
        }
    }
    let die = Die::from_notation(arg.as_str()).unwrap();
    for i in die.roll() {
        println!("{}", i);
    }
}

fn interactive() {
    let stdin = std::io::stdin();
    let mut input: String;
    loop {
        print!("die> ");
        let _ = std::io::stdout().flush();

        input = String::new();
        match stdin.read_line(&mut input) {
            Ok(0) => {
                print!("\n");
                break;
            }
            Ok(_) => (),
            Err(e) => {
                eprintln!("error reading input: {}", e);
                continue;
            }
        };

        let action: &str = match input.split_whitespace().next() {
            Some(t) => t,
            None => continue,
        };
        match action {
            "h" | "help" => {
                println!("{}", INTER_HELP);
                continue;
            }
            "quit" | "exit" => break,
            _ => {
                if is_valid_notation(action) {
                    let die = Die::from_notation(action).unwrap();
                    if die.modifier == 1 {
                        println!("{}", die.roll_one());
                        continue;
                    } else {
                        for roll in die.roll() {
                            println!("{}", roll);
                        }
                    }
                }
            }
        }
    }
}

fn is_valid_notation(notation: &str) -> bool {
    Regex::new(r"^[0-9]*d[0-9]+$").unwrap().is_match(notation)
}

#[derive(Debug)]
struct Die {
    level: u32,
    modifier: u32,
}

impl Die {
    fn new(level: u32, modifier: u32) -> Die {
        Die { level, modifier }
    }

    fn from_notation(notation: &str) -> Result<Die, ()> {
        let re = Regex::new(r"^([0-9]*)d([0-9]+)$").unwrap();
        if !re.is_match(notation) {
            Err(())?
        }

        let caps = re.captures(notation).unwrap();
        // println!("{:?} {:?}", caps, caps.get(1).unwrap());
        let level: u32;
        let modifier: u32;

        level = match caps.get(2).unwrap().as_str().parse() {
            Ok(t) => t,
            Err(_) => return Err(()),
        };
        modifier = match caps.get(1).unwrap().as_str().parse() {
            Ok(t) => t,
            Err(_) => return Err(()),
        };

        Ok(Die::new(level, modifier))
    }

    fn roll(&self) -> Vec<u32> {
        let mut rng = rand::rng();
        let mut result = vec![];
        for _ in 1..=self.modifier {
            result.push(rng.random_range(1..=self.level));
        }
        result
    }

    fn roll_one(&self) -> u32 {
        let mut rng = rand::rng();
        rng.random_range(1..=self.level)
    }
}
