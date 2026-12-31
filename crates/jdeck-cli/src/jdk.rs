use crate::{profile_home, CliError};
use jdeck_core::{
    config::ConfigStore,
    doctor::{self, Status},
    projects,
    selection::{self, SelectionSource},
    shims,
};
use std::env;

pub(crate) fn current(config: &jdeck_core::model::Config) -> Result<(), CliError> {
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

pub(crate) fn doctor_report(store: &ConfigStore, json: bool, strict: bool) -> Result<(), CliError> {
    let report = doctor::diagnose(store, &profile_home()?)?;
    if json {
        println!("{}", doctor::report_to_pretty_json(&report)?);
    } else {
        println!("score={}", report.score);
        for check in &report.checks {
            let status = match check.status {
                Status::Passed => "passed",
                Status::Warning => "warning",
                Status::Error => "error",
            };
            println!("[{status}] {}: {}", check.id, check.title);
            println!("  {}", check.detail);
        }
    }
    let has_error = report
        .checks
        .iter()
        .any(|check| matches!(check.status, Status::Error));
    let has_warning = report
        .checks
        .iter()
        .any(|check| matches!(check.status, Status::Warning));
    if strict && (has_error || has_warning) {
        return Err(CliError::runtime("doctor checks did not pass"));
    }
    Ok(())
}

pub(crate) fn handle_ls(arguments: &[String]) -> Result<(), CliError> {
    let json = match arguments {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return Err(CliError::usage("Usage: jdeck-cli ls | list [--json]")),
    };
    let store = ConfigStore::user_default()?;
    let config = store.load()?;
    if json {
        println!("{}", jdeck_core::model::jdks_to_pretty_json(&config.jdks)?);
        return Ok(());
    }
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
        if let Some(alias) = &jdk.alias {
            println!(
                "{}\t{}\t{}\teffective={}\tglobal={}\talias={alias}",
                jdk.id,
                jdk.version,
                jdk.path.display(),
                effective_marker,
                global_marker
            );
        } else {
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
    Ok(())
}

pub(crate) fn handle_use(arguments: &[String]) -> Result<(), CliError> {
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
    Ok(())
}

pub(crate) fn handle_local(arguments: &[String]) -> Result<(), CliError> {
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
    Ok(())
}

pub(crate) fn handle_projects(arguments: &[String]) -> Result<(), CliError> {
    let (json, drift) = match arguments {
        [] => (false, false),
        [flag] if flag == "--json" => (true, false),
        [flag] if flag == "--drift" => (false, true),
        _ => {
            return Err(CliError::usage(
                "Usage: jdeck-cli projects [--json|--drift]",
            ));
        }
    };
    let store = ConfigStore::user_default()?;
    let config = store.load()?;
    let items = projects::list_projects(&store)?;
    if json {
        println!("{}", projects::list_projects_to_pretty_json(&items)?);
        return Ok(());
    }
    if drift {
        let drifts = projects::project_drifts(&items, &config);
        for (path, reasons) in &drifts {
            println!("{}\t{}", path.display(), reasons.join(","));
        }
        if !drifts.is_empty() {
            return Err(CliError::runtime("project configuration drift detected"));
        }
        return Ok(());
    }
    for project in items {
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
    Ok(())
}
