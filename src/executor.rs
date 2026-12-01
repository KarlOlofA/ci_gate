use crate::arguments::Arguments;
use crate::repo_blacklist::gh_read;
use std::option::Option;

pub struct Executor {
    debug: bool,
    commands: Vec<Command>,
}

impl Executor {
    pub fn run(self) -> Result<(), String> {
        for cmd in self.commands {
            match (cmd.handler)(&[]) {
                Ok(o) => o,
                Err(e) => return Err(format!("Error: {}", e)),
            }
        }

        Ok(())
    }
}

struct Command {
    name: &'static str,
    handler: fn(&[String]) -> Result<(), String>,
}

pub fn build_executor(args: &Arguments) -> Result<Executor, String> {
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
