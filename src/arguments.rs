pub struct Arguments {
    // Token will be the api we point the program towards (Github API token for instance)
    pub token: String,
    pub parameters: Vec<String>,
}

pub fn parse_arguments(args: &[String]) -> Result<Arguments, String> {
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
