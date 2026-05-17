use anyhow::Result;
use std::env;
use std::process::Command;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "ci" => run_ci(),
        "test" => run_tests(&args[1..]),
        _ => {
            print_help();
            Ok(())
        }
    }
}

fn print_help() {
    println!("xtask commands:");
    println!("  ci          run fmt + clippy + tests");
    println!("  test [args] cargo test passthrough");
}

fn run_ci() -> Result<()> {
    sh("cargo", &["fmt", "--all", "--check"])?;
    sh(
        "cargo",
        &["clippy", "--all-targets", "--", "-D", "warnings"],
    )?;
    sh("cargo", &["test", "--all"])?;
    Ok(())
}

fn run_tests(extra: &[String]) -> Result<()> {
    let mut args = vec!["test".to_string()];
    args.extend(extra.iter().cloned());
    let argv: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    sh("cargo", &argv)?;
    Ok(())
}

fn sh(program: &str, args: &[&str]) -> Result<()> {
    eprintln!("$ {} {}", program, args.join(" "));
    let status = Command::new(program).args(args).status()?;
    if !status.success() {
        anyhow::bail!("command failed: {} {:?}", program, args);
    }
    Ok(())
}
