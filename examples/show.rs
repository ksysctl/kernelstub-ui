//! Prints what the app would show: `cargo run --example show`
use kernelstub_ui::{boot::BootOptions, describe::describe, fl, localize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    localize::desktop();
    let boot = BootOptions::load()?;
    let explain = |option: &str| describe(option).unwrap_or_else(|| fl!("no-description"));

    println!("Your options");
    for c in &boot.configured {
        let state = if c.active { "active" } else { "after restart" };
        println!("  {} [{state}]\n      {}", c.option, explain(&c.option));
    }
    for (title, options) in [
        ("Managed by the system", &boot.system),
        ("Active but not saved", &boot.unsaved),
    ] {
        println!("{title}");
        for option in options {
            println!("  {option}\n      {}", explain(option));
        }
    }
    Ok(())
}
