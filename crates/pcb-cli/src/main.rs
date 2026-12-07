use anyhow::Result;
use clap::Parser;
use pcb_core::{Matcher, Session, Status};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// In-game search pattern matched against the copied item text; arguments are joined by spaces
    #[arg(required = true)]
    pattern: Vec<String>,
}

fn main() -> Result<()> {
    let matcher: Matcher = Cli::parse().pattern.join(" ").parse()?;
    let pattern = matcher.to_string();
    let mut session = Session::start(matcher, |status| match status {
        Status::Failed(_) => eprintln!("warning: {status}"),
        _ => println!("{status}"),
    })?;
    println!("guarding: {pattern}");
    session.wait()?;
    Ok(())
}
