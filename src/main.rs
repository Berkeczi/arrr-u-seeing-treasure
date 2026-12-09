use std::env;
use std::fs;
use std::process::ExitCode;

use arrr_u_seeing_treasure::{interpreter, lexer, parser};

fn main() -> ExitCode {
    let Some((path, show_tree)) = input_options() else {
        return ExitCode::from(2);
    };

    match run(&path, show_tree) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("arrr: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(path: &std::ffi::OsStr, show_tree: bool) -> Result<String, String> {
    let source = read_source(path)?;
    let tokens = lexer::lex(&source).map_err(|e| e.to_string())?;
    let program = parser::parse_tokens(tokens, &source).map_err(|e| e.to_string())?;
    let tree = show_tree.then(|| program.to_tree_string());
    let world = interpreter::interpret(&program).map_err(|e| e.to_string())?;
    let chart = world.render().map_err(|e| e.to_string())?;
    Ok(match tree {
        Some(tree) => format!("{tree}\n{chart}"),
        None => chart,
    })
}

fn input_options() -> Option<(std::ffi::OsString, bool)> {
    let mut path = None;
    let mut show_tree = false;

    for argument in env::args_os().skip(1) {
        if argument == "--tree" {
            if show_tree {
                eprintln!("usage: arrr-u-seeing-treasure [--tree] <file.arrr>");
                return None;
            }
            show_tree = true;
        } else if path.replace(argument).is_some() {
            eprintln!("usage: arrr-u-seeing-treasure [--tree] <file.arrr>");
            return None;
        }
    }

    let Some(path) = path else {
        eprintln!("usage: arrr-u-seeing-treasure [--tree] <file.arrr>");
        return None;
    };
    Some((path, show_tree))
}

fn read_source(path: &std::ffi::OsStr) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| {
        format!(
            "error: cannot read {}: {error}",
            std::path::Path::new(path).display()
        )
    })
}
