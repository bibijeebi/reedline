// Demonstration of abbreviation expansion
// cargo run --example abbreviations
//
// Type an abbreviation (like "gco" or "ll") and press Enter.
// The abbreviation will expand automatically before submission.
//
// Predefined abbreviations:
// - gco -> git checkout
// - gst -> git status
// - gp -> git push
// - gl -> git pull
// - ll -> ls -la
// - cls -> clear
//
// Try typing: "gco main" and press Enter
// It will expand to: "git checkout main"

use reedline::{AbbreviationExpander, DefaultAbbreviationExpander, DefaultPrompt, Reedline, Signal};
use std::io;

fn main() -> io::Result<()> {
    println!("Abbreviation Example");
    println!("====================");
    println!();
    println!("This example demonstrates Fish-style abbreviation expansion.");
    println!("Type an abbreviation and press Enter to see it expand.");
    println!();
    println!("Available abbreviations:");
    println!("  gco  -> git checkout");
    println!("  gst  -> git status");
    println!("  gp   -> git push");
    println!("  gl   -> git pull");
    println!("  ll   -> ls -la");
    println!("  cls  -> clear");
    println!();
    println!("Press Ctrl+D or Ctrl+C to exit.");
    println!();

    // Create and configure abbreviation expander
    let mut abbreviations = DefaultAbbreviationExpander::new();

    // Add common git abbreviations
    abbreviations.add("gco".to_string(), "git checkout".to_string());
    abbreviations.add("gst".to_string(), "git status".to_string());
    abbreviations.add("gp".to_string(), "git push".to_string());
    abbreviations.add("gl".to_string(), "git pull".to_string());
    abbreviations.add("glog".to_string(), "git log --oneline --graph".to_string());
    abbreviations.add("gd".to_string(), "git diff".to_string());
    abbreviations.add("ga".to_string(), "git add".to_string());
    abbreviations.add("gc".to_string(), "git commit".to_string());
    abbreviations.add("gcm".to_string(), "git commit -m".to_string());
    abbreviations.add("gb".to_string(), "git branch".to_string());

    // Add common shell abbreviations
    abbreviations.add("ll".to_string(), "ls -la".to_string());
    abbreviations.add("la".to_string(), "ls -A".to_string());
    abbreviations.add("l".to_string(), "ls -CF".to_string());
    abbreviations.add("cls".to_string(), "clear".to_string());

    // Add some docker abbreviations
    abbreviations.add("dps".to_string(), "docker ps".to_string());
    abbreviations.add("dim".to_string(), "docker images".to_string());
    abbreviations.add("dex".to_string(), "docker exec -it".to_string());

    // Create Reedline with abbreviation expander
    let mut line_editor = Reedline::create().with_abbreviation_expander(Box::new(abbreviations));

    let prompt = DefaultPrompt::default();

    loop {
        let sig = line_editor.read_line(&prompt)?;
        match sig {
            Signal::Success(buffer) => {
                println!("Expanded command: {buffer}");
                println!();
            }
            Signal::CtrlD | Signal::CtrlC => {
                println!("\nGoodbye!");
                break Ok(());
            }
        }
    }
}
