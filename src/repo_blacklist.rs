const BLACKLIST: &[&str] = &["api", "key"];

pub fn gh_read(args: &[String]) -> Result<(), String> {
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
        if blacklist_value_validated(s) {
            return Err("Contains a blacklisted value".to_string());
        }
    }

    Ok(())
}

//Validates wether or not a blacklisted item is in the string and wether it holds a real value.
fn blacklist_value_validated(input: String) -> bool {
    let parsed = input.trim().to_lowercase();
    let mut chars: Vec<char> = parsed.chars().collect();

    if let Some(first) = chars.first()
        && (*first == '+' || *first == '-')
    {
        chars[0] = ' ';
    }

    let parsed_chars: String = chars.into_iter().collect();
    let usable = parsed_chars.trim().to_lowercase();

    let chars: Vec<char> = usable.chars().collect();

    if chars[0] == '/' && (chars[1] == '/' || chars[1] == '*') {
        return false;
    }

    let api_key_stuff = "test";

    println!("Parsed after edit ->{}<-", usable);
    println!("First two ->{}<-", &usable[0..3]);

    for b in BLACKLIST {
        let location = match usable.find(b) {
            Some(s) => s,
            None => continue,
        };

        if location > 0 {
            println!("Loc: {} \n{} | {}", input, usable, location);
            return true;
        }
    }

    false
}
