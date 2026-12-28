use crate::{no_arguments, profile_home, CliError};
use jdeck_core::{
    config::ConfigStore, gradle, jvm, maven, projects, selection, snapshot, terminal,
};
use std::{env, fs};

pub(crate) fn handle_status(arguments: &[String]) -> Result<(), CliError> {
    no_arguments(arguments, "jdeck-cli status")?;
    let store = ConfigStore::user_default()?;
    let config = store.load()?;
    let cwd = env::current_dir()?;
    let profile = profile_home()?;
    let jdk = selection::resolve(&config, &cwd, env::var_os("JDECK_JAVA_VERSION").as_deref())
        .ok()
        .map(|selected| format!("{} ({})", selected.jdk.version, selected.jdk.id))
        .unwrap_or_else(|| "none".into());
    let mvn =
        selection::resolve_maven(&config, &cwd, env::var_os("JDECK_MAVEN_VERSION").as_deref())
            .ok()
            .map(|selected| selected.version.clone())
            .unwrap_or_else(|| "none".into());
    let grd = selection::resolve_gradle(
        &config,
        &cwd,
        env::var_os("JDECK_GRADLE_VERSION").as_deref(),
    )
    .ok()
    .map(|selected| selected.version.clone())
    .unwrap_or_else(|| "none".into());
    let mvn_mirror = maven::inspect_maven(&profile)
        .map(|s| crate::format_mirror_preset(s.preset))
        .unwrap_or("unknown");
    let grd_mirror = gradle::inspect_gradle(&profile, &store)
        .map(|s| crate::format_mirror_preset(s.preset))
        .unwrap_or("unknown");
    let term = terminal::status(&store)
        .map(|s| {
            if cfg!(windows) {
                format!(
                    "cmd={},ps={}",
                    s.cmd.cmd_autorun_installed, s.powershell.installed
                )
            } else {
                format!("unix={}", s.unix.installed)
            }
        })
        .unwrap_or_else(|_| "unknown".into());
    println!("jdk={jdk}");
    println!("maven={mvn}\tmirror={mvn_mirror}");
    println!("gradle={grd}\tmirror={grd_mirror}");
    println!("terminal={term}");
    Ok(())
}

pub(crate) fn handle_init(arguments: &[String]) -> Result<(), CliError> {
    let mut java_version: Option<String> = None;
    let mut maven_version: Option<String> = None;
    let mut gradle_version: Option<String> = None;
    let mut force = false;
    let mut index = 0;
    while index < arguments.len() {
        match arguments[index].as_str() {
            "--jdk" => {
                let Some(val) = arguments.get(index + 1) else {
                    return Err(CliError::usage(
                                "Usage: jdeck-cli init [--jdk <id|major>] [--maven <id|ver>] [--gradle <id|ver>] [--force]",
                            ));
                };
                java_version = Some(val.clone());
                index += 2;
            }
            "--maven" => {
                let Some(val) = arguments.get(index + 1) else {
                    return Err(CliError::usage(
                                "Usage: jdeck-cli init [--jdk <id|major>] [--maven <id|ver>] [--gradle <id|ver>] [--force]",
                            ));
                };
                maven_version = Some(val.clone());
                index += 2;
            }
            "--gradle" => {
                let Some(val) = arguments.get(index + 1) else {
                    return Err(CliError::usage(
                                "Usage: jdeck-cli init [--jdk <id|major>] [--maven <id|ver>] [--gradle <id|ver>] [--force]",
                            ));
                };
                gradle_version = Some(val.clone());
                index += 2;
            }
            "--force" => {
                force = true;
                index += 1;
            }
            other => {
                return Err(CliError::usage(format!("Unknown init flag '{other}'")));
            }
        }
    }
    let target = projects::write_jdeck_json(
        &env::current_dir()?,
        java_version.as_deref(),
        maven_version.as_deref(),
        gradle_version.as_deref(),
        force,
    )?;
    println!("wrote={}", target.display());
    Ok(())
}

pub(crate) fn handle_ps(arguments: &[String]) -> Result<(), CliError> {
    no_arguments(arguments, "jdeck-cli ps")?;
    let store = ConfigStore::user_default()?;
    for process in jvm::list_jvm_processes(&store)? {
        let ports = if process.ports.is_empty() {
            "-".into()
        } else {
            process
                .ports
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        println!(
            "{}\t{}\tports={}\tmem={}MB\tjdk={}",
            process.pid,
            process.display_name,
            ports,
            process.memory_bytes / (1024 * 1024),
            process.jdk_name.as_deref().unwrap_or("-")
        );
    }
    Ok(())
}

pub(crate) fn handle_snapshot(arguments: &[String]) -> Result<(), CliError> {
    let (subcommand, rest) = arguments
        .split_first()
        .map(|(first, rest)| (first.as_str(), rest))
        .ok_or_else(|| CliError::usage("Usage: jdeck-cli snapshot <export|preview|apply>"))?;
    let store = ConfigStore::user_default()?;
    let profile = profile_home()?;
    match subcommand {
        "export" => {
            no_arguments(rest, "jdeck-cli snapshot export")?;
            let exported = snapshot::export_snapshot(&store, &profile)?;
            println!("{}", snapshot::to_pretty_json(&exported)?);
        }
        "preview" => {
            if rest.len() != 1 {
                return Err(CliError::usage("Usage: jdeck-cli snapshot preview <file>"));
            }
            let bytes = fs::read(&rest[0])?;
            let parsed = snapshot::parse_snapshot(&bytes)?;
            let preview = snapshot::preview_snapshot(&store, &profile, &parsed)?;
            for item in preview.items {
                println!(
                    "[{:?}]\t{}\t{}\t{}",
                    item.status, item.kind, item.label, item.detail
                );
            }
        }
        "apply" => {
            let Some((file, flags)) = rest.split_first() else {
                return Err(CliError::usage(
                            "Usage: jdeck-cli snapshot apply <file> [--mirrors] [--preferences] [--activate]",
                        ));
            };
            let mut options = snapshot::ApplyOptions {
                apply_mirrors: false,
                apply_preferences: false,
                activate_matching: false,
            };
            for flag in flags {
                match flag.as_str() {
                    "--mirrors" => options.apply_mirrors = true,
                    "--preferences" => options.apply_preferences = true,
                    "--activate" => options.activate_matching = true,
                    other => {
                        return Err(CliError::usage(format!(
                            "Unknown snapshot apply flag '{other}'"
                        )));
                    }
                }
            }
            let bytes = fs::read(file)?;
            let parsed = snapshot::parse_snapshot(&bytes)?;
            let result = snapshot::apply_snapshot(&store, &profile, &parsed, &options)?;
            println!("applied={}", result.applied.join(","));
            println!("skipped={}", result.skipped.join(","));
        }
        other => {
            return Err(CliError::usage(format!(
                "Unknown snapshot command '{other}'. Use export, preview or apply."
            )));
        }
    }
    Ok(())
}
