use jdeck_core::{model::Config, scan};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read-only verification: never initializes or modifies the user's config.
    let home = dirs::home_dir().ok_or("No user home")?.join(".jdeck");
    let report = scan::scan_system(&Config::new(&home));
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
