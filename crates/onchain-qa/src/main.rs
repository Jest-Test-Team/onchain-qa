//! `onchain-qa` command. All parsing and formatting is in `onchain_qa_core::cli`; this binary
//! only reads the files the command asks for and supplies randomness.

use std::io::Write;
use std::process::ExitCode;

use onchain_qa_core::cli::{Request, run};

fn entropy() -> Option<String> {
    let mut buf = [0u8; 20];
    getrandom::fill(&mut buf).ok()?;
    Some(buf.iter().map(|b| format!("{b:02x}")).collect())
}

fn main() -> ExitCode {
    let mut req = Request {
        args: std::env::args().skip(1).collect(),
        entropy: entropy(),
        ..Default::default()
    };
    let res = loop {
        let res = run(&req);
        if res.need_files.is_empty() {
            break res;
        }
        for path in res.need_files {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    req.files.insert(path, text);
                }
                Err(e) => {
                    eprintln!("error: cannot read {path}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    };
    let _ = std::io::stdout().write_all(res.stdout.as_bytes());
    let _ = std::io::stderr().write_all(res.stderr.as_bytes());
    ExitCode::from(res.exit.clamp(0, 255) as u8)
}
