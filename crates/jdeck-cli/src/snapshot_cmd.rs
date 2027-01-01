use crate::{profile_home, CliError};
use jdeck_core::{
    config::ConfigStore, gradle, jvm, maven, projects, selection, snapshot, terminal,
};
use std::{env, fs};

pub(crate) fn handle_status(arguments: &[String]) -> Result<(), CliError> {
    let mut show_disk = false;
    let mut json = false;
    let mut compact = false;
    for flag in arguments {
        match flag.as_str() {
            "--disk" => show_disk = true,
            "--json" => json = true,
            "--compact" => compact = true,
            _ => {
                return Err(CliError::usage(
                    "Usage: jdeck-cli status [--disk] [--json|--compact]",
                ));
            }
        }
    }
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
    let disk_bytes = if show_disk {
        let jdk_bytes: u64 = config.jdks.iter().map(|j| j.size_bytes).sum();
        let mvn_bytes: u64 = config.mavens.iter().map(|m| m.size_bytes).sum();
        let grd_bytes: u64 = config.gradles.iter().map(|g| g.size_bytes).sum();
        let stale_bytes = maven::scan_maven_stale_files(&profile)
            .map(|r| r.total_bytes)
            .unwrap_or(0);
        Some(snapshot::CliStatusDisk {
            jdk: jdk_bytes,
            maven: mvn_bytes,
            gradle: grd_bytes,
            maven_stale: stale_bytes,
        })
    } else {
        None
    };
    if compact {
        let j = selection::resolve(&config, &cwd, env::var_os("JDECK_JAVA_VERSION").as_deref())
            .ok()
            .map(|s| s.jdk.major_version.to_string())
            .unwrap_or_else(|| "none".into());
        println!("java={j} mvn={mvn} grd={grd} mirror={mvn_mirror}");
        return Ok(());
    }
    if json {
        let payload = snapshot::CliStatus {
            jdk,
            maven: mvn,
            maven_mirror: mvn_mirror.into(),
            gradle: grd,
            gradle_mirror: grd_mirror.into(),
            terminal: term,
            disk_bytes,
        };
        println!("{}", snapshot::cli_status_to_pretty_json(&payload)?);
        return Ok(());
    }
    println!("jdk={jdk}");
    println!("maven={mvn}\tmirror={mvn_mirror}");
    println!("gradle={grd}\tmirror={grd_mirror}");
    println!("terminal={term}");
    if let Some(disk) = disk_bytes {
        println!(
            "disk_bytes\tjdk={}\tmaven={}\tgradle={}\tmaven_stale={}",
            disk.jdk, disk.maven, disk.gradle, disk.maven_stale
        );
    }
    Ok(())
}

pub(crate) fn handle_env(arguments: &[String]) -> Result<(), CliError> {
    let default_shell = if cfg!(windows) { "pwsh" } else { "sh" };
    let (shell, json) = match arguments {
        [] => (default_shell, false),
        [flag] if flag == "--json" => (default_shell, true),
        [flag, value] if flag == "--shell" => (value.as_str(), false),
        _ => {
            return Err(CliError::usage(
                "Usage: jdeck-cli env [--shell sh|pwsh|cmd|--json]",
            ));
        }
    };
    if !json && !matches!(shell, "sh" | "pwsh" | "cmd") {
        return Err(CliError::usage("Unknown shell. Use sh, pwsh or cmd."));
    }
    let store = ConfigStore::user_default()?;
    let config = store.load()?;
    let cwd = env::current_dir()?;
    let shims = store.home().join("shims");
    let jdk = selection::resolve(&config, &cwd, env::var_os("JDECK_JAVA_VERSION").as_deref())
        .ok()
        .map(|s| s.jdk.path.clone());
    let mvn =
        selection::resolve_maven(&config, &cwd, env::var_os("JDECK_MAVEN_VERSION").as_deref())
            .ok()
            .map(|s| s.path.clone());
    let grd = selection::resolve_gradle(
        &config,
        &cwd,
        env::var_os("JDECK_GRADLE_VERSION").as_deref(),
    )
    .ok()
    .map(|s| s.path.clone());
    if json {
        let fmt_opt = |opt: &Option<std::path::PathBuf>| {
            opt.as_ref()
                .map(|p| crate::json_str(&p.to_string_lossy()))
                .unwrap_or_else(|| "null".into())
        };
        println!(
            "{{\n  \"JAVA_HOME\": {},\n  \"M2_HOME\": {},\n  \"MAVEN_HOME\": {},\n  \"GRADLE_HOME\": {},\n  \"SHIMS_DIR\": {}\n}}",
            fmt_opt(&jdk),
            fmt_opt(&mvn),
            fmt_opt(&mvn),
            fmt_opt(&grd),
            crate::json_str(&shims.to_string_lossy()),
        );
        return Ok(());
    }
    match shell {
        "sh" => {
            if let Some(p) = jdk {
                println!("export JAVA_HOME='{}'", p.display());
            }
            if let Some(p) = mvn {
                println!("export M2_HOME='{}'", p.display());
                println!("export MAVEN_HOME='{}'", p.display());
            }
            if let Some(p) = grd {
                println!("export GRADLE_HOME='{}'", p.display());
            }
            println!("export PATH='{}':\"$PATH\"", shims.display());
        }
        "pwsh" => {
            if let Some(p) = jdk {
                println!("$env:JAVA_HOME = '{}'", p.display());
            }
            if let Some(p) = mvn {
                println!("$env:M2_HOME = '{}'", p.display());
                println!("$env:MAVEN_HOME = '{}'", p.display());
            }
            if let Some(p) = grd {
                println!("$env:GRADLE_HOME = '{}'", p.display());
            }
            println!("$env:PATH = '{};' + $env:PATH", shims.display());
        }
        "cmd" => {
            if let Some(p) = jdk {
                println!("set \"JAVA_HOME={}\"", p.display());
            }
            if let Some(p) = mvn {
                println!("set \"M2_HOME={}\"", p.display());
                println!("set \"MAVEN_HOME={}\"", p.display());
            }
            if let Some(p) = grd {
                println!("set \"GRADLE_HOME={}\"", p.display());
            }
            println!("set \"PATH={};%PATH%\"", shims.display());
        }
        _ => unreachable!(),
    }
    Ok(())
}

pub(crate) fn handle_completions(arguments: &[String]) -> Result<(), CliError> {
    let [shell] = arguments else {
        return Err(CliError::usage(
            "Usage: jdeck-cli completions <bash|zsh|pwsh>",
        ));
    };
    const CMDS: &str =
        "ls list current use local projects maven gradle init ps status env jdk snapshot doctor completions";
    match shell.as_str() {
        "bash" => println!(
            "_jdeck_cli() {{\n  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n  if [[ $COMP_CWORD -eq 1 ]]; then\n    COMPREPLY=( $(compgen -W \"{CMDS}\" -- \"$cur\") )\n  fi\n}}\ncomplete -F _jdeck_cli jdeck-cli"
        ),
        "zsh" => println!(
            "#compdef jdeck-cli\n_jdeck_cli() {{\n  local -a cmds=({CMDS})\n  if (( CURRENT == 2 )); then\n    compadd -a cmds\n  fi\n}}\ncompdef _jdeck_cli jdeck-cli"
        ),
        "pwsh" => {
            let quoted = CMDS
                .split(' ')
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "Register-ArgumentCompleter -Native -CommandName jdeck-cli -ScriptBlock {{\n  param($wordToComplete, $commandAst, $cursorPosition)\n  @({quoted}) | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) }}\n}}"
            );
        }
        other => {
            return Err(CliError::usage(format!(
                "Unknown shell '{other}'. Use bash, zsh or pwsh."
            )));
        }
    }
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
    let json = match arguments {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return Err(CliError::usage("Usage: jdeck-cli ps [--json]")),
    };
    let store = ConfigStore::user_default()?;
    let processes = jvm::list_jvm_processes(&store)?;
    if json {
        println!("{}", jvm::processes_to_pretty_json(&processes)?);
        return Ok(());
    }
    for process in processes {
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
            let mut out: Option<&str> = None;
            let mut force = false;
            let mut index = 0;
            while index < rest.len() {
                match rest[index].as_str() {
                    "--out" => {
                        let Some(path) = rest.get(index + 1) else {
                            return Err(CliError::usage(
                                "Usage: jdeck-cli snapshot export [--out <file> [--force]]",
                            ));
                        };
                        out = Some(path.as_str());
                        index += 2;
                    }
                    "--force" => {
                        force = true;
                        index += 1;
                    }
                    _ => {
                        return Err(CliError::usage(
                            "Usage: jdeck-cli snapshot export [--out <file> [--force]]",
                        ));
                    }
                }
            }
            let exported = snapshot::export_snapshot(&store, &profile)?;
            let pretty = snapshot::to_pretty_json(&exported)?;
            if let Some(path) = out {
                let target = std::path::Path::new(path);
                if target.exists() && !force {
                    return Err(CliError::runtime(format!(
                        "Refusing to overwrite existing snapshot file '{}' (pass --force)",
                        target.display()
                    )));
                }
                fs::write(target, pretty)?;
                println!("exported={}", target.display());
            } else {
                println!("{pretty}");
            }
        }
        "diff" => {
            if rest.len() != 1 {
                return Err(CliError::usage("Usage: jdeck-cli snapshot diff <file>"));
            }
            let bytes = fs::read(&rest[0])?;
            let parsed = snapshot::parse_snapshot(&bytes)?;
            let preview = snapshot::preview_snapshot(&store, &profile, &parsed)?;
            let diffs: Vec<_> = preview
                .items
                .iter()
                .filter(|item| item.status != snapshot::PreviewStatus::Ready)
                .collect();
            if diffs.is_empty() {
                println!("diff=none");
            } else {
                for item in diffs {
                    println!(
                        "[{:?}]\t{}\t{}\t{}",
                        item.status, item.kind, item.label, item.detail
                    );
                }
            }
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
                apply_metadata: false,
            };
            for flag in flags {
                match flag.as_str() {
                    "--mirrors" => options.apply_mirrors = true,
                    "--preferences" => options.apply_preferences = true,
                    "--activate" => options.activate_matching = true,
                    "--metadata" => options.apply_metadata = true,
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
                "Unknown snapshot command '{other}'. Use export, diff, preview or apply."
            )));
        }
    }
    Ok(())
}
