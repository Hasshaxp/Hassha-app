// The `hassha` command. The work is in `hassha::cli`, where the tests reach it.
use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let mut out = std::io::stdout().lock();
    let code = match hassha::cli::run(&args, &mut out) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("hassha: {}", e.message);
            1
        }
    };
    // a pipe gets the whole answer before the process ends
    let _ = out.flush();
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
