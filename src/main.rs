use std::option::Option;
use std::{env::args, vec};

struct Arguments {
    // Token will be the api we point the program towards (Github API token for instance)
    token: String,
    parameters: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = args();

    let arguments = match parse_arguments(&args.collect::<Vec<_>>()) {
        Ok(a) => a,
        Err(err) => {
            println!("Failed to parse arguments: {}", err);
            std::process::exit(1);
        }
    };

    if arguments.token.is_empty() {
        println!("No token present");
        std::process::exit(1);
    }

    let executor = match build_executor(&arguments) {
        Ok(e) => e,
        Err(err) => {
            print!("Failed to build executor: {}", err);
            std::process::exit(1);
        }
    };

    executor.run()?;

    Ok(())
}

fn parse_arguments(args: &[String]) -> Result<Arguments, String> {
    let mut out = Arguments {
        token: "".to_string(),
        parameters: vec![],
    };

    if args.len() < 3 {
        return Err("Too few arguments".to_string());
    }

    let iter = 1..args.len();
    for i in iter {
        if i == 1 {
            out.token = args[i].to_string();
            continue;
        }

        out.parameters.push(args[i].to_string());
    }

    Ok(out)
}

struct Command {
    name: &'static str,
    handler: fn(&[String]) -> Result<(), String>,
}

struct Executor {
    debug: bool,
    commands: Vec<Command>,
}

impl Executor {
    fn run(self) -> Result<(), String> {
        for cmd in self.commands {
            match (cmd.handler)(&[]) {
                Ok(o) => o,
                Err(e) => return Err(format!("Error: {}", e)),
            }
        }

        Ok(())
    }
}

fn gh_read(args: &[String]) -> Result<(), String> {
    let base = std::env::var("BASE_SHA").expect("BASE_SHA must be set by the workflow");
    let head = std::env::var("HEAD_SHA").expect("HEAD_SHA must be set by the workflow");

    let output = std::process::Command::new("git")
        .args(["diff", &format!("{base}..{head}")])
        .output();

    let op = match output {
        Ok(k) => k,
        Err(e) => return Err(e.to_string()),
    };

    let API_KEY = "testing gate";

    let changed: Vec<String> = String::from_utf8_lossy(&op.stdout)
        .lines()
        .map(str::to_string)
        .collect();

    for s in changed {
        match s.find("API") {
            Some(k) => return Err(format!("Contains API key: {}", k)),
            None => continue,
        };
    }

    Ok(())
}

fn build_executor(args: &Arguments) -> Result<Executor, String> {
    let mut executor = Executor {
        debug: false,
        commands: vec![],
    };

    for param in &args.parameters {
        let cmd: Option<Command> = match param.as_str() {
            "debug" => {
                executor.debug = true;
                continue;
            }
            "read" => Some(Command {
                name: "read",
                handler: gh_read,
            }),
            _ => None,
        };

        match cmd {
            Some(c) => executor.commands.push(c),
            None => continue,
        };
    }

    println!("Woompa woompa");

    Ok(executor)
}
