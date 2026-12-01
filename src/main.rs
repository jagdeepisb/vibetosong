use serde_json::{Value, json};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read},
    process::ExitCode,
};
use vibetosong::{format_plain, parse, repetition, validate, warnings};

const MAX_BYTES: u64 = 256 * 1024;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const USAGE: &str = "vibetosong <parse|repetition|validate|format> [--input FILE|-]\n\
                     Use --format json with parse, repetition or validate.\n\
                     Use --require SECTION with validate (repeatable).\n\
                     Use --style plain with format. The default input is stdin.";

struct Args {
    input: OsString,
    required: Vec<String>,
}

fn options(tool: &str, mut args: impl Iterator<Item = OsString>) -> Result<Args, String> {
    if !matches!(tool, "parse" | "repetition" | "validate" | "format") {
        return Err(format!("Unknown command: {tool}. Run --help for usage."));
    }
    let mut input = None;
    let mut required = Vec::new();
    while let Some(flag) = args.next() {
        let flag = flag.to_str().ok_or("Option names must be valid Unicode.")?;
        let mut read_value = || {
            args.next()
                .filter(|value| !value.to_str().is_some_and(|text| text.starts_with("--")))
                .ok_or_else(|| format!("Missing value for {flag}."))
        };
        match flag {
            "--input" if input.is_none() => input = Some(read_value()?),
            "--format" if tool != "format" && read_value()? == "json" => {}
            "--style" if tool == "format" && read_value()? == "plain" => {}
            "--require" if tool == "validate" => {
                let label = read_value()?
                    .into_string()
                    .map_err(|_| "Section names must be valid Unicode.")?;
                if label.trim().is_empty() || label.contains(['[', ']', '\n', '\r']) {
                    return Err("Use a section name such as Chorus, without brackets.".into());
                }
                required.push(label);
            }
            _ => return Err(format!("Unsupported or repeated option: {flag}.")),
        }
    }
    Ok(Args {
        input: input.unwrap_or_else(|| "-".into()),
        required,
    })
}

fn read_lyric(input: &OsStr) -> Result<String, String> {
    let reader: Box<dyn Read> = if input == "-" {
        Box::new(io::stdin().lock())
    } else {
        Box::new(File::open(input).map_err(|error| format!("Could not open input: {error}."))?)
    };
    let mut bytes = Vec::new();
    reader
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read input: {error}."))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("Input exceeds the {MAX_BYTES}-byte limit."));
    }
    String::from_utf8(bytes).map_err(|_| "Input must be UTF-8.".into())
}

fn envelope(
    tool: &str,
    status: &str,
    results: Value,
    warnings: &[String],
    errors: &[String],
) -> Value {
    let limitations: &[&str] = match tool {
        "parse" | "validate" => &["Only standalone [Section] headings are recognized."],
        "repetition" => &[
            "Tokenization uses Unicode letters and digits, without a language dictionary.",
            "Repeats can be intentional. The tool does not assess artistic quality or pronunciation.",
        ],
        _ => &[],
    };
    json!({
        "tool": tool,
        "tool_version": VERSION,
        "schema_version": 1,
        "status": status,
        "results": results,
        "warnings": warnings,
        "limitations": limitations,
        "errors": errors
    })
}

fn run(tool: &str, args: impl Iterator<Item = OsString>) -> Result<ExitCode, String> {
    let args = options(tool, args)?;
    let text = read_lyric(&args.input)?;
    let sections = parse(text.trim_start_matches('\u{feff}'));
    let notes = warnings(&sections);

    let (result, valid) = match tool {
        "parse" => (json!({ "sections": sections }), true),
        "repetition" => (json!(repetition(&sections)), true),
        "validate" => {
            let result = validate(&sections, &args.required);
            let valid = result.valid;
            (json!(result), valid)
        }
        "format" => {
            print!("{}", format_plain(&sections));
            return Ok(ExitCode::SUCCESS);
        }
        _ => unreachable!("options validates the tool name"),
    };

    let status = if valid { "ok" } else { "invalid" };
    println!("{}", envelope(tool, status, result, &notes, &[]));
    Ok(if valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(tool) = args.next() else {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    };
    let Some(tool) = tool.to_str() else {
        return command_error("", "Command names must be valid Unicode.".into());
    };
    match tool {
        "--help" | "-h" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("vibetosong {VERSION}");
            ExitCode::SUCCESS
        }
        _ => match run(tool, args) {
            Ok(code) => code,
            Err(error) => command_error(tool, error),
        },
    }
}

fn command_error(tool: &str, error: String) -> ExitCode {
    println!("{}", envelope(tool, "error", Value::Null, &[], &[error]));
    ExitCode::from(2)
}
