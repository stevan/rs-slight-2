//! `slight FILE [-- ARGS]` (D5).

use std::process::exit;

fn main() {
    let mut given = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let file = given.next();
    let after = given.next();
    let args: Vec<String> = given.collect();
    let file = match file {
        Some(file) if after.as_deref().is_none_or(|a| a == "--") => file,
        _ => {
            eprintln!("usage: slight FILE [-- ARGS]");
            exit(2);
        }
    };
    let source = match std::fs::read_to_string(&file) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("{file}: {e}");
            exit(2);
        }
    };
    let stress = std::env::var("SLIGHT_GC_STRESS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);

    let mut out = std::io::stdout().lock();
    let mut slight = slight::Slight::new(&mut out);
    slight.args(&args);
    slight.stress(stress);
    if let Err(message) = slight.run(&source) {
        eprintln!("{file}: {message}");
        exit(1);
    }
}
