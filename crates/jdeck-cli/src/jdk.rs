use crate::{json_str, profile_home, CliError};
use jdeck_core::{
    config::ConfigStore,
    doctor::{self, Status},
    projects,
    selection::{self, SelectionSource},
    shims,
};
use std::env;

pub(crate) fn current(config: &jdeck_core::model::Config, json: bool) -> Result<(), CliError> {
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
    if json {
        let alias = selected
            .jdk
            .alias
            .as_deref()
            .map(json_str)
            .unwrap_or_else(|| "null".into());
        let src_path = source_path
            .map(|p| json_str(&p.to_string_lossy()))
            .unwrap_or_else(|| "null".into());
        println!(
            "{{\n  \"id\": {},\n  \"version\": {},\n  \"major\": {},\n  \"alias\": {alias},\n  \"source\": {},\n  \"source_path\": {src_path},\n  \"jdk_home\": {}\n}}",
            json_str(&selected.jdk.id),
            json_str(&selected.jdk.version),
            selected.jdk.major_version,
            json_str(source),
            json_str(&selected.jdk.path.to_string_lossy()),
        );
        return Ok(());
    }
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

pub(crate) fn doctor_summary(store: &ConfigStore, strict: bool) -> Result<(), CliError> {
    let report = doctor::diagnose(store, &profile_home()?)?;
    let passed = report
        .checks
        .iter()
        .filter(|c| matches!(c.status, Status::Passed))
        .count();
    let warning = report
        .checks
        .iter()
        .filter(|c| matches!(c.status, Status::Warning))
        .count();
    let error = report
        .checks
        .iter()
        .filter(|c| matches!(c.status, Status::Error))
        .count();
    println!(
        "score={} passed={passed} warning={warning} error={error}",
        report.score
    );
    if strict && (warning > 0 || error > 0) {
        return Err(CliError::runtime("doctor checks did not pass"));
    }
    Ok(())
}

pub(crate) fn doctor_fix(store: &ConfigStore, dry_run: bool) -> Result<(), CliError> {
    let profile = profile_home()?;
    let report = doctor::diagnose(store, &profile)?;
    let fixable: Vec<_> = report
        .checks
        .iter()
        .filter(|check| check.can_fix && !matches!(check.status, Status::Passed))
        .collect();
    if dry_run {
        println!("dry_run=true");
        println!("fixable={}", fixable.len());
        for check in fixable {
            println!("would_fix={}\t{}", check.id, check.title);
        }
        return Ok(());
    }
    let shims_dir = store.home().join("shims");
    let source = shims_dir.join(format!("java{}", std::env::consts::EXE_SUFFIX));
    let mut fixed = 0usize;
    for check in fixable {
        match doctor::fix(store, &profile, &source, &check.id) {
            Ok(_) => {
                println!("fixed={}", check.id);
                fixed += 1;
            }
            Err(error) => {
                eprintln!("warning: failed to fix {}: {error}", check.id);
            }
        }
    }
    let after = doctor::diagnose(store, &profile)?;
    println!("fixed_count={fixed}");
    println!("score_before={}", report.score);
    println!("score_after={}", after.score);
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
    let store = ConfigStore::user_default()?;
    if let [action, target, flags @ ..] = arguments {
        if action == "show" {
            let json = match flags {
                [] => false,
                [flag] if flag == "--json" => true,
                _ => {
                    return Err(CliError::usage(
                        "Usage: jdeck-cli projects show <path|name> [--json]",
                    ));
                }
            };
            let items = projects::list_projects(&store)?;
            let matched: Vec<_> = items
                .iter()
                .filter(|item| {
                    let path_str = item.binding.path.to_string_lossy();
                    let name = item
                        .binding
                        .path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    path_str == *target || name.eq_ignore_ascii_case(target)
                })
                .collect();
            let item = match matched.as_slice() {
                [one] => *one,
                [] => {
                    return Err(CliError::usage(format!(
                        "No bound project matches '{target}'."
                    )));
                }
                _ => {
                    return Err(CliError::usage(format!(
                        "Multiple bound projects match '{target}'; specify the full path."
                    )));
                }
            };
            if json {
                println!(
                    "{}",
                    projects::list_projects_to_pretty_json(std::slice::from_ref(item))?
                );
            } else {
                println!("path={}", item.binding.path.display());
                println!("jdk_id={}", item.binding.jdk_id);
                println!(
                    "maven_id={}",
                    item.binding.maven_id.as_deref().unwrap_or("")
                );
                println!(
                    "gradle_id={}",
                    item.binding.gradle_id.as_deref().unwrap_or("")
                );
                println!("tag={}", item.binding.tag.as_deref().unwrap_or(""));
                println!("exists={}", item.directory_exists);
            }
            return Ok(());
        }
    }
    if let [action, target, value] = arguments {
        if action == "tag" {
            let items = projects::list_projects(&store)?;
            let matched: Vec<_> = items
                .iter()
                .filter(|item| {
                    let path_str = item.binding.path.to_string_lossy();
                    let name = item
                        .binding
                        .path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    path_str == *target || name.eq_ignore_ascii_case(target)
                })
                .collect();
            let selected = match matched.as_slice() {
                [one] => one.binding.path.clone(),
                [] => {
                    return Err(CliError::usage(format!(
                        "No bound project matches '{target}'."
                    )));
                }
                _ => {
                    return Err(CliError::usage(format!(
                        "Multiple bound projects match '{target}'; specify the full path."
                    )));
                }
            };
            let new_tag = if value == "--clear" {
                None
            } else {
                Some(value.as_str())
            };
            projects::bind_project_tag(&store, &selected, new_tag)?;
            println!("project={}", selected.display());
            println!("tag={}", new_tag.unwrap_or(""));
            return Ok(());
        }
    }
    let (json, drift, tag_filter) = match arguments {
        [] => (false, false, None),
        [flag] if flag == "--json" => (true, false, None),
        [flag] if flag == "--drift" => (false, true, None),
        [flag, tag] if flag == "--tag" => (false, false, Some(tag.as_str())),
        [flag, tag, fmt] if flag == "--tag" && fmt == "--json" => (true, false, Some(tag.as_str())),
        [fmt, flag, tag] if fmt == "--json" && flag == "--tag" => (true, false, Some(tag.as_str())),
        _ => {
            return Err(CliError::usage(
                "Usage: jdeck-cli projects [--json|--drift|--tag <tag> [--json]|tag <path|name> <tag|--clear>]",
            ));
        }
    };
    let config = store.load()?;
    let mut items = projects::list_projects(&store)?;
    if let Some(tag) = tag_filter {
        items.retain(|item| {
            item.binding
                .tag
                .as_deref()
                .is_some_and(|existing| existing.eq_ignore_ascii_case(tag))
        });
    }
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
        let mut line = format!(
            "{}\t{}",
            project.binding.path.display(),
            project.binding.jdk_id
        );
        if let Some(maven_id) = &project.binding.maven_id {
            line.push_str(&format!("\tmaven={maven_id}"));
        }
        if let Some(tag) = &project.binding.tag {
            line.push_str(&format!("\ttag={tag}"));
        }
        println!("{line}");
    }
    Ok(())
}
