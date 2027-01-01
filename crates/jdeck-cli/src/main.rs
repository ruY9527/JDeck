mod jdk;
mod snapshot_cmd;
mod tools;

use jdeck_core::maven;
use std::{env, path::PathBuf};

const HELP: &str = "JDeck command-line interface

Usage:
  jdeck-cli --version
  jdeck-cli --help
  jdeck-cli ls | list [--json]
  jdeck-cli current [--json]
  jdeck-cli use <id|major>
  jdeck-cli local <id|major> [--file]
  jdeck-cli projects [--json|--drift|--tag <tag> [--json]|show <path|name> [--json]|tag <path|name> <tag|--clear>]
  jdeck-cli maven ls [--json] | maven current [--json] | maven use <id|version|alias> | maven local <id|version|--clear>
  jdeck-cli maven alias <id> <name|--clear> | maven note <id> <text|--clear>
  jdeck-cli maven mirror [official|aliyun|tencent|huawei]
  jdeck-cli maven cache scan | clean [--yes]
  jdeck-cli gradle ls [--json] | gradle current [--json] | gradle use <id|version|alias> | gradle local <id|version|--clear>
  jdeck-cli gradle alias <id> <name|--clear> | gradle note <id> <text|--clear>
  jdeck-cli gradle mirror [official|aliyun|tencent|huawei]
  jdeck-cli gradle cache ls | clean <dir> [--yes]
  jdeck-cli init [--jdk <id|major>] [--maven <id|ver>] [--gradle <id|ver>] [--force]
  jdeck-cli ps [--json]
  jdeck-cli status [--disk] [--json|--compact]
  jdeck-cli env [--shell sh|pwsh|cmd|--json]
  jdeck-cli jdk import <dir> | jdk path <sel> | jdk show <id|major|alias> [--json] | jdk rm <id> [--yes] | jdk alias <id> <name|--clear> | jdk note <id> <text|--clear>
  jdeck-cli completions <bash|zsh|pwsh>
  jdeck-cli mirror bench
  jdeck-cli backups [--json | --kind <env|maven|gradle> [--json] | prune --keep <N> [--yes]]
  jdeck-cli snapshot export [--out <file> [--force]] | diff <file> | preview <file> | apply <file> [--mirrors] [--preferences] [--activate] [--metadata]
  jdeck-cli doctor [--json] [--strict] [--fix [--yes]]

Commands:
  ls, list [--json]     List JDKs with effective/global markers (or JSON)
  current [--json]      Show the JDK selected for the current directory
  use <id|major>        Activate an exact ID or the latest matching major
  local <id|major>      Bind the current directory to a JDK
  local ... --file      Also create a managed .java-version file
  projects [...]        List, filter (--tag), inspect (--drift) or tag projects
  maven ls [--json]     List installed Maven versions (or JSON)
  maven current         Show the Maven selected for the current directory
  maven use <id|ver>    Activate an installed Maven globally
  maven local <id|ver>  Bind the current bound project to a Maven (--clear to inherit global)
  maven mirror [preset] Show or switch Maven mirror (official/aliyun/tencent/huawei)
  maven cache ...       Scan or clean stale Maven metadata files (--yes to delete)
  gradle ls [--json]    List installed Gradle versions (or JSON)
  gradle current        Show the Gradle selected for the current directory
  gradle use <id|ver>   Activate an installed Gradle globally
  gradle local <id|ver> Bind the current bound project to a Gradle (--clear to inherit global)
  gradle mirror [name]  Show or switch Gradle mirror (official/aliyun/tencent/huawei)
  gradle cache ...      List or clean Gradle cache subdirectories (--yes to delete)
  init                  Create a repository .jdeck.json toolchain file
  ps [--json]           List running JVM processes (optionally as JSON)
  status [--disk]       Show compact status (--json for JSON output)
  env [--shell name]    Print eval-ready environment exports (sh/pwsh/cmd)
  jdk import <dir>      Register an existing local JDK directory
  jdk rm <id> [--yes]   Remove a registered JDK (--yes to actually delete)
  jdk alias <id> <val>  Set or --clear a JDK alias
  jdk note <id> <text>  Set or --clear a JDK note
  completions <shell>   Print shell completions (bash/zsh/pwsh)
  mirror bench          Measure read-only HTTPS latency for curated mirrors
  backups [--json]      List or safely prune <JDECK_HOME>/backups/
  snapshot ...          Export, preview or apply a sanitized environment snapshot
  doctor [--json]       Run read-only diagnostics (--strict fails on warnings)

Selection priority: JDECK_JAVA_VERSION > local version file > project > global.";

pub(crate) fn parse_mirror_preset(name: &str) -> Result<maven::MirrorPreset, CliError> {
    match name.trim().to_ascii_lowercase().as_str() {
        "official" => Ok(maven::MirrorPreset::Official),
        "aliyun" => Ok(maven::MirrorPreset::Aliyun),
        "tencent" => Ok(maven::MirrorPreset::Tencent),
        "huawei" => Ok(maven::MirrorPreset::Huawei),
        other => Err(CliError::usage(format!(
            "Unknown mirror preset '{other}'. Use official, aliyun, tencent or huawei."
        ))),
    }
}

pub(crate) fn format_mirror_preset(preset: maven::MirrorPreset) -> &'static str {
    match preset {
        maven::MirrorPreset::Official => "official",
        maven::MirrorPreset::Aliyun => "aliyun",
        maven::MirrorPreset::Tencent => "tencent",
        maven::MirrorPreset::Huawei => "huawei",
        maven::MirrorPreset::Custom => "custom",
    }
}

#[derive(Debug)]

pub(crate) struct CliError {
    message: String,
    exit_code: i32,
}

impl CliError {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            exit_code: 2,
        }
    }

    fn runtime(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            exit_code: 1,
        }
    }
}

impl From<jdeck_core::Error> for CliError {
    fn from(error: jdeck_core::Error) -> Self {
        Self::runtime(error.to_string())
    }
}

impl From<std::io::Error> for CliError {
    fn from(error: std::io::Error) -> Self {
        Self::runtime(error.to_string())
    }
}

pub(crate) fn json_str(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn no_arguments(arguments: &[String], usage: &str) -> Result<(), CliError> {
    if arguments.is_empty() {
        Ok(())
    } else {
        Err(CliError::usage(format!("Usage: {usage}")))
    }
}

pub(crate) fn profile_home() -> Result<PathBuf, CliError> {
    let variable = if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    };
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| CliError::runtime(format!("{variable} must be an absolute path")))
}

fn run() -> Result<(), CliError> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        println!("{HELP}");
        return Ok(());
    };
    let arguments: Vec<String> = args.collect();
    match command.as_str() {
        "--version" | "-V" | "version" => {
            no_arguments(&arguments, "jdeck-cli --version")?;
            println!("jdeck-cli {}", env!("CARGO_PKG_VERSION"));
        }
        "--help" | "-h" | "help" => {
            no_arguments(&arguments, "jdeck-cli --help")?;
            println!("{HELP}");
        }
        "ls" | "list" => jdk::handle_ls(&arguments)?,
        "current" => {
            let json = match arguments.as_slice() {
                [] => false,
                [flag] if flag == "--json" => true,
                _ => return Err(CliError::usage("Usage: jdeck-cli current [--json]")),
            };
            jdk::current(
                &jdeck_core::config::ConfigStore::user_default()?.load()?,
                json,
            )?;
        }
        "use" => jdk::handle_use(&arguments)?,
        "local" => jdk::handle_local(&arguments)?,
        "projects" => jdk::handle_projects(&arguments)?,
        "maven" => tools::handle_maven(&arguments)?,
        "gradle" => tools::handle_gradle(&arguments)?,
        "init" => snapshot_cmd::handle_init(&arguments)?,
        "ps" => snapshot_cmd::handle_ps(&arguments)?,
        "status" => snapshot_cmd::handle_status(&arguments)?,
        "env" => snapshot_cmd::handle_env(&arguments)?,
        "jdk" => {
            let store = jdeck_core::config::ConfigStore::user_default()?;
            match arguments.as_slice() {
                [action, selector] if action == "path" => {
                    let config = store.load()?;
                    let jdk = jdeck_core::selection::select_jdk(&config, selector)?;
                    println!("{}", jdk.path.display());
                }
                [action, selector, flags @ ..] if action == "show" => {
                    let json = match flags {
                        [] => false,
                        [flag] if flag == "--json" => true,
                        _ => {
                            return Err(CliError::usage(
                                "Usage: jdeck-cli jdk show <id|major|alias> [--json]",
                            ));
                        }
                    };
                    let config = store.load()?;
                    let jdk = jdeck_core::selection::select_jdk(&config, selector)?;
                    let bound: Vec<_> = config
                        .projects
                        .iter()
                        .filter(|p| p.jdk_id == jdk.id)
                        .map(|p| p.path.to_string_lossy().into_owned())
                        .collect();
                    let is_global = config.global_jdk_id.as_deref() == Some(jdk.id.as_str());
                    if json {
                        let projects_json = bound
                            .iter()
                            .map(|p| json_str(p))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let alias = jdk
                            .alias
                            .as_deref()
                            .map(json_str)
                            .unwrap_or_else(|| "null".into());
                        let note = jdk
                            .note
                            .as_deref()
                            .map(json_str)
                            .unwrap_or_else(|| "null".into());
                        println!(
                            "{{\n  \"id\": {},\n  \"version\": {},\n  \"major\": {},\n  \"vendor\": {},\n  \"arch\": {},\n  \"alias\": {alias},\n  \"note\": {note},\n  \"is_global\": {is_global},\n  \"size_bytes\": {},\n  \"path\": {},\n  \"projects\": [{projects_json}]\n}}",
                            json_str(&jdk.id),
                            json_str(&jdk.version),
                            jdk.major_version,
                            json_str(&jdk.vendor),
                            json_str(&jdk.arch),
                            jdk.size_bytes,
                            json_str(&jdk.path.to_string_lossy()),
                        );
                    } else {
                        println!("id={}", jdk.id);
                        println!("version={}", jdk.version);
                        println!("vendor={}", jdk.vendor);
                        println!("arch={}", jdk.arch);
                        println!("alias={}", jdk.alias.as_deref().unwrap_or(""));
                        println!("note={}", jdk.note.as_deref().unwrap_or(""));
                        println!("global={is_global}");
                        println!("projects={}", bound.len());
                        println!("path={}", jdk.path.display());
                    }
                }
                [action, dir] if action == "import" => {
                    let path = PathBuf::from(dir);
                    let config = jdeck_core::scan::import(&store, &path)?;
                    println!("jdks={}", config.jdks.len());
                    println!("imported={}", path.display());
                }
                [action, id, flags @ ..] if action == "rm" => {
                    let confirmed = flags == ["--yes"];
                    if !confirmed && !flags.is_empty() {
                        return Err(CliError::usage("Usage: jdeck-cli jdk rm <id> [--yes]"));
                    }
                    if confirmed {
                        let mutation = jdeck_core::management::remove_jdk(&store, id)?;
                        println!("removed={id}");
                        println!("remaining={}", mutation.config.jdks.len());
                    } else {
                        let config = store.load()?;
                        let target = config
                            .jdks
                            .iter()
                            .find(|jdk| jdk.id == *id)
                            .ok_or_else(|| CliError::runtime(format!("JDK '{id}' not found")))?;
                        println!("dry_run=true");
                        println!("would_remove={}", target.id);
                        println!("path={}", target.path.display());
                    }
                }
                [action, id, value] if action == "alias" => {
                    let config = store.load()?;
                    let current = config
                        .jdks
                        .iter()
                        .find(|jdk| jdk.id == *id)
                        .ok_or_else(|| CliError::runtime(format!("JDK '{id}' not found")))?;
                    let next_alias = if value == "--clear" {
                        None
                    } else {
                        Some(value.clone())
                    };
                    jdeck_core::management::update_jdk_meta(
                        &store,
                        id,
                        next_alias.clone(),
                        current.note.clone(),
                    )?;
                    println!("id={id}");
                    println!("alias={}", next_alias.as_deref().unwrap_or(""));
                }
                [action, id, value] if action == "note" => {
                    let config = store.load()?;
                    let current = config
                        .jdks
                        .iter()
                        .find(|jdk| jdk.id == *id)
                        .ok_or_else(|| CliError::runtime(format!("JDK '{id}' not found")))?;
                    let next_note = if value == "--clear" {
                        None
                    } else {
                        Some(value.clone())
                    };
                    jdeck_core::management::update_jdk_meta(
                        &store,
                        id,
                        current.alias.clone(),
                        next_note.clone(),
                    )?;
                    println!("id={id}");
                    println!("note={}", next_note.as_deref().unwrap_or(""));
                }
                _ => {
                    return Err(CliError::usage(
                        "Usage: jdeck-cli jdk <import <dir>|rm <id> [--yes]|alias <id> <name|--clear>|note <id> <text|--clear>>",
                    ));
                }
            }
        }
        "completions" => snapshot_cmd::handle_completions(&arguments)?,
        "snapshot" => snapshot_cmd::handle_snapshot(&arguments)?,
        "backups" => {
            let store = jdeck_core::config::ConfigStore::user_default()?;
            match arguments.as_slice() {
                [] => {
                    let summary = jdeck_core::backups::list_backups(&store)?;
                    println!("dir={}", summary.directory.display());
                    println!("count={}", summary.count);
                    println!("bytes={}", summary.total_bytes);
                }
                [flag] if flag == "--json" => {
                    let summary = jdeck_core::backups::list_backups(&store)?;
                    println!("{}", jdeck_core::backups::backups_to_pretty_json(&summary)?);
                }
                [flag, kind, rest @ ..] if flag == "--kind" => {
                    let json = match rest {
                        [] => false,
                        [f] if f == "--json" => true,
                        _ => {
                            return Err(CliError::usage(
                                "Usage: jdeck-cli backups --kind <env|maven|gradle> [--json]",
                            ));
                        }
                    };
                    let mut summary = jdeck_core::backups::list_backups(&store)?;
                    summary
                        .entries
                        .retain(|entry| entry.kind.eq_ignore_ascii_case(kind));
                    summary.count = summary.entries.len();
                    summary.total_bytes = summary.entries.iter().map(|e| e.size_bytes).sum();
                    if json {
                        println!("{}", jdeck_core::backups::backups_to_pretty_json(&summary)?);
                    } else {
                        println!("kind={kind}");
                        println!("count={}", summary.count);
                        println!("bytes={}", summary.total_bytes);
                        for entry in &summary.entries {
                            println!("{}\t{}\t{}", entry.kind, entry.size_bytes, entry.name);
                        }
                    }
                }
                [action, flag, n, rest @ ..] if action == "prune" && flag == "--keep" => {
                    let keep = n.parse::<usize>().map_err(|_| {
                        CliError::usage("Usage: jdeck-cli backups prune --keep <N> [--yes]")
                    })?;
                    let confirmed = rest == ["--yes"];
                    if !confirmed && !rest.is_empty() {
                        return Err(CliError::usage(
                            "Usage: jdeck-cli backups prune --keep <N> [--yes]",
                        ));
                    }
                    let (count, bytes) =
                        jdeck_core::backups::prune_backups(&store, keep, !confirmed)?;
                    if confirmed {
                        println!("removed={count}");
                    } else {
                        println!("dry_run=true");
                        println!("would_remove={count}");
                    }
                    println!("bytes={bytes}");
                }
                _ => {
                    return Err(CliError::usage(
                        "Usage: jdeck-cli backups [prune --keep <N> [--yes]]",
                    ));
                }
            }
        }
        "mirror" => {
            if arguments.as_slice() != ["bench"] {
                return Err(CliError::usage("Usage: jdeck-cli mirror bench"));
            }
            let store = jdeck_core::config::ConfigStore::user_default()?;
            let config = store.load()?;
            for item in jdeck_core::mirror_probe::bench_mirrors(&config.proxy) {
                let latency = item
                    .latency_ms
                    .map(|ms| format!("{ms}ms"))
                    .unwrap_or_else(|| "unreachable".into());
                println!(
                    "{}\t{}\t{}",
                    format_mirror_preset(item.preset),
                    latency,
                    item.url
                );
            }
        }
        "doctor" => {
            let mut json = false;
            let mut strict = false;
            let mut fix = false;
            let mut yes = false;
            let mut summary = false;
            for flag in &arguments {
                match flag.as_str() {
                    "--json" => json = true,
                    "--strict" => strict = true,
                    "--fix" => fix = true,
                    "--yes" => yes = true,
                    "--summary" => summary = true,
                    _ => {
                        return Err(CliError::usage(
                            "Usage: jdeck-cli doctor [--json|--summary] [--strict] [--fix [--yes]]",
                        ))
                    }
                }
            }
            if yes && !fix {
                return Err(CliError::usage(
                    "Usage: jdeck-cli doctor [--json|--summary] [--strict] [--fix [--yes]]",
                ));
            }
            let store = jdeck_core::config::ConfigStore::user_default()?;
            if fix {
                jdk::doctor_fix(&store, !yes)?;
            } else if summary {
                jdk::doctor_summary(&store, strict)?;
            } else {
                jdk::doctor_report(&store, json, strict)?;
            }
        }
        _ => {
            return Err(CliError::usage(format!(
                "Unknown command '{command}'. Run 'jdeck-cli --help' for usage."
            )));
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("jdeck-cli: {}", error.message);
        std::process::exit(error.exit_code);
    }
}
