use std::{env::args, vec};

struct Arguments {
    token: String,
    parameters: Vec<String>,
}

fn main() {
    let args = args();

    let arguments = match parse_arguments(&args.collect::<Vec<_>>()) {
        Ok(a) => a,
        _ => std::process::exit(1),
    };

    println!("{}", arguments.token);
    for p in arguments.parameters {
        println!("{}", p);
    }
}

fn parse_arguments(args: &[String]) -> Result<Arguments, String> {
    let mut out = Arguments {
        token: "".to_string(),
        parameters: vec![],
    };

    if args.len() < 2 {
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
