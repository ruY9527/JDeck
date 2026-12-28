use jdeck_core::{
    config::ConfigStore,
    doctor::{self, Status},
    gradle, jvm, maven, projects,
    selection::{self, SelectionSource},
    shims, snapshot,
};
use std::{env, fs, path::PathBuf};

const HELP: &str = "JDeck command-line interface

Usage:
  jdeck-cli --version
  jdeck-cli --help
  jdeck-cli ls | list
  jdeck-cli current
  jdeck-cli use <id|major>
  jdeck-cli local <id|major> [--file]
  jdeck-cli projects
  jdeck-cli maven ls | maven current | maven use <id|version> | maven local <id|version|--clear>
  jdeck-cli gradle ls | gradle current | gradle use <id|version> | gradle local <id|version|--clear>
  jdeck-cli ps
  jdeck-cli snapshot export | preview <file> | apply <file> [--mirrors] [--preferences] [--activate]
  jdeck-cli doctor

Commands:
  ls, list              List JDKs with effective/global markers
  current               Show the JDK selected for the current directory
  use <id|major>        Activate an exact ID or the latest matching major
  local <id|major>      Bind the current directory to a JDK
  local ... --file      Also create a managed .java-version file
  projects              List project bindings
  maven ls              List installed Maven versions
  maven current         Show the Maven selected for the current directory
  maven use <id|ver>    Activate an installed Maven globally
  maven local <id|ver>  Bind the current bound project to a Maven (--clear to inherit global)
  gradle ls             List installed Gradle versions
  gradle current        Show the Gradle selected for the current directory
  gradle use <id|ver>   Activate an installed Gradle globally
  gradle local <id|ver> Bind the current bound project to a Gradle (--clear to inherit global)
  ps                    List running JVM processes
  snapshot ...          Export, preview or apply a sanitized environment snapshot
  doctor                Run read-only diagnostics

Selection priority: JDECK_JAVA_VERSION > local version file > project > global.";

#[derive(Debug)]
struct CliError {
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

fn no_arguments(arguments: &[String], usage: &str) -> Result<(), CliError> {
    if arguments.is_empty() {
        Ok(())
    } else {
        Err(CliError::usage(format!("Usage: {usage}")))
    }
}

fn profile_home() -> Result<PathBuf, CliError> {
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

fn current(config: &jdeck_core::model::Config) -> Result<(), CliError> {
    let selected = selection::resolve(
        config,
        &env::current_dir()?,
        env::var_os("JDECK_JAVA_VERSION").as_deref(),
    )?;
    let (source, source_path) = match &selected.source {
        SelectionSource::Environment => ("env", None),
        SelectionSource::VersionFile(path) => {
            let source = if path.file_name().is_some_and(|name| name == ".jdeck.json") {
                ".jdeck.json"
            } else {
                ".java-version"
            };
            (source, Some(path))
        }
        SelectionSource::Project(path) => ("project", Some(path)),
        SelectionSource::Global => ("global", None),
    };
    println!("id={}", selected.jdk.id);
    println!("version={}", selected.jdk.version);
    println!("major={}", selected.jdk.major_version);
    println!("source={source}");
    if let Some(path) = source_path {
        println!("source_path={}", path.display());
    }
    println!("jdk_home={}", selected.jdk.path.display());
    Ok(())
}

fn maven_current(config: &jdeck_core::model::Config) -> Result<(), CliError> {
    let selected = selection::resolve_maven(
        config,
        &env::current_dir()?,
        env::var_os("JDECK_MAVEN_VERSION").as_deref(),
    )?;
    let source = if env::var_os("JDECK_MAVEN_VERSION").is_some() {
        "env"
    } else {
        let cwd = env::current_dir()?.canonicalize()?;
        let matched = config
            .projects
            .iter()
            .filter(|project| selection::contains_path(&project.path, &cwd))
            .max_by_key(|project| project.path.components().count());
        if matched.and_then(|project| project.maven_id.as_deref()) == Some(selected.id.as_str()) {
            "project"
        } else {
            "global"
        }
    };
    println!("id={}", selected.id);
    println!("version={}", selected.version);
    println!("source={source}");
    println!("maven_home={}", selected.path.display());
    Ok(())
}

fn gradle_current(config: &jdeck_core::model::Config) -> Result<(), CliError> {
    let selected = selection::resolve_gradle(
        config,
        &env::current_dir()?,
        env::var_os("JDECK_GRADLE_VERSION").as_deref(),
    )?;
    let source = if env::var_os("JDECK_GRADLE_VERSION").is_some() {
        "env"
    } else {
        let cwd = env::current_dir()?.canonicalize()?;
        let matched = config
            .projects
            .iter()
            .filter(|project| selection::contains_path(&project.path, &cwd))
            .max_by_key(|project| project.path.components().count());
        if matched.and_then(|project| project.gradle_id.as_deref()) == Some(selected.id.as_str()) {
            "project"
        } else {
            "global"
        }
    };
    println!("id={}", selected.id);
    println!("version={}", selected.version);
    println!("source={source}");
    println!("gradle_home={}", selected.path.display());
    Ok(())
}

fn doctor_report(store: &ConfigStore) -> Result<(), CliError> {
    let report = doctor::diagnose(store, &profile_home()?)?;
    println!("score={}", report.score);
    for check in report.checks {
        let status = match check.status {
            Status::Passed => "passed",
            Status::Warning => "warning",
            Status::Error => "error",
        };
        println!("[{status}] {}: {}", check.id, check.title);
        println!("  {}", check.detail);
    }
    Ok(())
}

fn run() -> Result<(), CliError> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some(command) = arguments.first() else {
        println!("{HELP}");
        return Ok(());
    };
    let arguments = &arguments[1..];
    match command.as_str() {
        "--help" => {
            no_arguments(arguments, "jdeck-cli --help")?;
            println!("{HELP}");
        }
        "--version" => {
            no_arguments(arguments, "jdeck-cli --version")?;
            println!("jdeck-cli {}", env!("CARGO_PKG_VERSION"));
        }
        "ls" | "list" => {
            no_arguments(arguments, "jdeck-cli ls | list")?;
            let store = ConfigStore::user_default()?;
            let config = store.load()?;
            let effective = match selection::resolve(
                &config,
                &env::current_dir()?,
                env::var_os("JDECK_JAVA_VERSION").as_deref(),
            ) {
                Ok(selection) => Some(selection),
                Err(jdeck_core::Error::Invalid(message))
                    if config.global_jdk_id.is_none()
                        && message == "No global JDK selected; select a JDK in JDeck first" =>
                {
                    None
                }
                Err(error) => return Err(error.into()),
            };
            let effective = effective.map(|selection| selection.jdk.id.as_str());
            for jdk in &config.jdks {
                let effective_marker = if effective == Some(jdk.id.as_str()) {
                    "*"
                } else {
                    "-"
                };
                let global_marker = if config.global_jdk_id.as_deref() == Some(&jdk.id) {
                    "*"
                } else {
                    "-"
                };
                println!(
                    "{}\t{}\t{}\teffective={}\tglobal={}",
                    jdk.id,
                    jdk.version,
                    jdk.path.display(),
                    effective_marker,
                    global_marker
                );
            }
        }
        "current" => {
            no_arguments(arguments, "jdeck-cli current")?;
            let store = ConfigStore::user_default()?;
            current(&store.load()?)?;
        }
        "use" => {
            if arguments.len() != 1 {
                return Err(CliError::usage("Usage: jdeck-cli use <id|major>"));
            }
            let store = ConfigStore::user_default()?;
            let config = store.load()?;
            let jdk = selection::select_jdk(&config, &arguments[0])?.clone();
            let activation = shims::activate_for_desktop(&store, &jdk.id, &profile_home()?)?;
            println!("selected={}", jdk.id);
            println!("version={}", jdk.version);
            println!("jdk_home={}", jdk.path.display());
            for warning in activation.warnings {
                eprintln!("warning: {warning}");
            }
        }
        "local" => {
            if arguments.is_empty()
                || arguments.len() > 2
                || arguments[0] == "--file"
                || arguments
                    .get(1)
                    .is_some_and(|argument| argument != "--file")
            {
                return Err(CliError::usage(
                    "Usage: jdeck-cli local <id|major> [--file]",
                ));
            }
            let write_file = arguments.len() == 2;
            let store = ConfigStore::user_default()?;
            let config = store.load()?;
            let jdk = selection::select_jdk(&config, &arguments[0])?.clone();
            let directory = env::current_dir()?;
            projects::bind_project(&store, &directory, &jdk.id, write_file)?;
            println!("project={}", directory.display());
            println!("id={}", jdk.id);
            println!("version_file={write_file}");
        }
        "projects" => {
            no_arguments(arguments, "jdeck-cli projects")?;
            let store = ConfigStore::user_default()?;
            for project in projects::list_projects(&store)? {
                if let Some(maven_id) = &project.binding.maven_id {
                    println!(
                        "{}\t{}\tmaven={}",
                        project.binding.path.display(),
                        project.binding.jdk_id,
                        maven_id
                    );
                } else {
                    println!(
                        "{}\t{}",
                        project.binding.path.display(),
                        project.binding.jdk_id
                    );
                }
            }
        }
        "maven" => {
            let (subcommand, rest) = arguments
                .split_first()
                .map(|(first, rest)| (first.as_str(), rest))
                .ok_or_else(|| CliError::usage("Usage: jdeck-cli maven <ls|current|use|local>"))?;
            let store = ConfigStore::user_default()?;
            match subcommand {
                "ls" | "list" => {
                    no_arguments(rest, "jdeck-cli maven ls")?;
                    let config = store.load()?;
                    let effective = selection::resolve_maven(
                        &config,
                        &env::current_dir()?,
                        env::var_os("JDECK_MAVEN_VERSION").as_deref(),
                    )
                    .ok()
                    .map(|selected| selected.id.clone());
                    for install in &config.mavens {
                        let effective_marker = if effective.as_deref() == Some(install.id.as_str())
                        {
                            "*"
                        } else {
                            "-"
                        };
                        let global_marker =
                            if config.active_maven_id.as_deref() == Some(&install.id) {
                                "*"
                            } else {
                                "-"
                            };
                        println!(
                            "{}\t{}\t{}\teffective={}\tglobal={}",
                            install.id,
                            install.version,
                            install.path.display(),
                            effective_marker,
                            global_marker
                        );
                    }
                }
                "current" => {
                    no_arguments(rest, "jdeck-cli maven current")?;
                    maven_current(&store.load()?)?;
                }
                "use" => {
                    if rest.len() != 1 {
                        return Err(CliError::usage("Usage: jdeck-cli maven use <id|version>"));
                    }
                    let config = store.load()?;
                    let install = selection::select_maven(&config, &rest[0])?.clone();
                    let updated = maven::activate_maven(&store, &install.id)?;
                    println!("selected={}", install.id);
                    println!("version={}", install.version);
                    println!("active={}", updated.active_maven_id.unwrap_or_default());
                }
                "local" => {
                    if rest.len() != 1 {
                        return Err(CliError::usage(
                            "Usage: jdeck-cli maven local <id|version|--clear>",
                        ));
                    }
                    let directory = env::current_dir()?;
                    if rest[0] == "--clear" {
                        projects::bind_project_maven(&store, &directory, None)?;
                        println!("project={}", directory.display());
                        println!("maven=global");
                    } else {
                        let config = store.load()?;
                        let install = selection::select_maven(&config, &rest[0])?.clone();
                        projects::bind_project_maven(&store, &directory, Some(&install.id))?;
                        println!("project={}", directory.display());
                        println!("maven={}", install.id);
                    }
                }
                other => {
                    return Err(CliError::usage(format!(
                        "Unknown maven command '{other}'. Use ls, current, use or local."
                    )));
                }
            }
        }
        "gradle" => {
            let (subcommand, rest) = arguments
                .split_first()
                .map(|(first, rest)| (first.as_str(), rest))
                .ok_or_else(|| CliError::usage("Usage: jdeck-cli gradle <ls|current|use|local>"))?;
            let store = ConfigStore::user_default()?;
            match subcommand {
                "ls" | "list" => {
                    no_arguments(rest, "jdeck-cli gradle ls")?;
                    let config = store.load()?;
                    let effective = selection::resolve_gradle(
                        &config,
                        &env::current_dir()?,
                        env::var_os("JDECK_GRADLE_VERSION").as_deref(),
                    )
                    .ok()
                    .map(|selected| selected.id.clone());
                    for install in &config.gradles {
                        let effective_marker = if effective.as_deref() == Some(install.id.as_str())
                        {
                            "*"
                        } else {
                            "-"
                        };
                        let global_marker =
                            if config.active_gradle_id.as_deref() == Some(&install.id) {
                                "*"
                            } else {
                                "-"
                            };
                        println!(
                            "{}\t{}\t{}\teffective={}\tglobal={}",
                            install.id,
                            install.version,
                            install.path.display(),
                            effective_marker,
                            global_marker
                        );
                    }
                }
                "current" => {
                    no_arguments(rest, "jdeck-cli gradle current")?;
                    gradle_current(&store.load()?)?;
                }
                "use" => {
                    if rest.len() != 1 {
                        return Err(CliError::usage("Usage: jdeck-cli gradle use <id|version>"));
                    }
                    let config = store.load()?;
                    let install = selection::select_gradle(&config, &rest[0])?.clone();
                    let updated = gradle::activate_gradle(&store, &install.id)?;
                    println!("selected={}", install.id);
                    println!("version={}", install.version);
                    println!("active={}", updated.active_gradle_id.unwrap_or_default());
                }
                "local" => {
                    if rest.len() != 1 {
                        return Err(CliError::usage(
                            "Usage: jdeck-cli gradle local <id|version|--clear>",
                        ));
                    }
                    let directory = env::current_dir()?;
                    if rest[0] == "--clear" {
                        projects::bind_project_gradle(&store, &directory, None)?;
                        println!("project={}", directory.display());
                        println!("gradle=global");
                    } else {
                        let config = store.load()?;
                        let install = selection::select_gradle(&config, &rest[0])?.clone();
                        projects::bind_project_gradle(&store, &directory, Some(&install.id))?;
                        println!("project={}", directory.display());
                        println!("gradle={}", install.id);
                    }
                }
                other => {
                    return Err(CliError::usage(format!(
                        "Unknown gradle command '{other}'. Use ls, current, use or local."
                    )));
                }
            }
        }
        "ps" => {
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
        }
        "snapshot" => {
            let (subcommand, rest) = arguments
                .split_first()
                .map(|(first, rest)| (first.as_str(), rest))
                .ok_or_else(|| {
                    CliError::usage("Usage: jdeck-cli snapshot <export|preview|apply>")
                })?;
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
        }
        "doctor" => {
            no_arguments(arguments, "jdeck-cli doctor")?;
            doctor_report(&ConfigStore::user_default()?)?;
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
