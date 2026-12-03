use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use b32core::{decode, encode};

enum Command {
    Encode { path: PathBuf, padding: bool, lowercase: bool },
    Decode { path: PathBuf },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => { eprintln!("b32: {message}"); ExitCode::FAILURE }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_help();
        return Ok(());
    }
    match parse_args(&args)? {
        Command::Encode { path, padding, lowercase } => {
            let data = read_input(&path)?;
            let encoded = encode(&data, padding, lowercase);
            let mut stdout = io::stdout().lock();
            stdout.write_all(encoded.as_bytes()).map_err(|error| error.to_string())?;
            stdout.write_all(b"\n").map_err(|error| error.to_string())?;
        }
        Command::Decode { path } => {
            let text = read_text(&path)?;
            let decoded = decode(text.trim()).map_err(|error| error.to_string())?;
            let mut stdout = io::stdout().lock();
            stdout.write_all(&decoded).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut index = 0;
    let verb = args.get(index).ok_or_else(|| "missing command".to_string())?;
    index += 1;
    match verb.as_str() {
        "encode" => {
            let mut padding = true;
            let mut lowercase = false;
            let mut path = None;
            while index < args.len() {
                match args[index].as_str() {
                    "--no-padding" => { padding = false; index += 1; }
                    "--lower" => { lowercase = true; index += 1; }
                    other if other.starts_with('-') && other != "-" => return Err(format!("unknown option: {other}")),
                    other => { if path.replace(PathBuf::from(other)).is_some() { return Err("too many input paths".to_string()); } index += 1; }
                }
            }
            let path = path.ok_or_else(|| "encode requires an input path".to_string())?;
            Ok(Command::Encode { path, padding, lowercase })
        }
        "decode" => {
            let mut path = None;
            while index < args.len() {
                match args[index].as_str() {
                    other if other.starts_with('-') && other != "-" => return Err(format!("unknown option: {other}")),
                    other => { if path.replace(PathBuf::from(other)).is_some() { return Err("too many input paths".to_string()); } index += 1; }
                }
            }
            let path = path.ok_or_else(|| "decode requires an input path".to_string())?;
            Ok(Command::Decode { path })
        }
        other => Err(format!("unknown command: {other}")),
    }
}

fn read_input(path: &PathBuf) -> Result<Vec<u8>, String> {
    if path.to_str() == Some("-") {
        let mut data = Vec::new();
        io::stdin().read_to_end(&mut data).map_err(|error| error.to_string())?;
        Ok(data)
    } else {
        fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
    }
}

fn read_text(path: &PathBuf) -> Result<String, String> {
    let data = read_input(path)?;
    String::from_utf8(data).map_err(|error| format!("input is not utf-8: {error}"))
}

fn print_help() {
    println!("b32 encode [--no-padding] [--lower] <file|->");
    println!("b32 decode <file|->");
    println!("Reads a file or standard input and writes to standard output.");
}
