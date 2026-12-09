use std::env;
use std::fs;
use std::process::ExitCode;

use arrr_u_seeing_treasure::{interpreter, lexer, parser};

fn main() -> ExitCode {
    let Some(path) = input_path() else {
        return ExitCode::from(2);
    };

    match run(&path) {
        Ok(chart) => {
            print!("{chart}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("arrr: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(path: &std::ffi::OsStr) -> Result<String, String> {
    let source = read_source(path)?;
    let tokens = lexer::lex(&source).map_err(|e| e.to_string())?;
    let program = parser::parse_tokens(tokens, &source).map_err(|e| e.to_string())?;
    let world = interpreter::interpret(&program).map_err(|e| e.to_string())?;
    world.render().map_err(|e| e.to_string())
}

fn input_path() -> Option<std::ffi::OsString> {
    let mut arguments = env::args_os().skip(1);
    let path = arguments.next();
    if path.is_none() || arguments.next().is_some() {
        eprintln!("usage: arrr-u-seeing-treasure <file.arrr>");
        return None;
    }
    path
}

fn read_source(path: &std::ffi::OsStr) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| {
        format!(
            "error: cannot read {}: {error}",
            std::path::Path::new(path).display()
        )
    })
}
