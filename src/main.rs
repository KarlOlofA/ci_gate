mod arguments;
mod executor;
mod repo_blacklist;
use std::env::args;

use crate::executor::build_executor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = args();

    let arguments = match arguments::parse_arguments(&args.collect::<Vec<_>>()) {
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
