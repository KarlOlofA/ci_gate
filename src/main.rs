use dict::Dict;
use std::{env::args, vec};

struct Arguments {
    token: String,
    parameters: Dict<String>,
}

fn main() {
    let arguments = args();

    let mut funcs = vec![];

    for arg in arguments {
        let func = match arg.as_str() {
            "Arg" => "add func",
            _ => "Added nothing",
        };

        funcs.push(func.to_string());
    }

    for f in funcs {
        println!("{}", f);
    }
}
