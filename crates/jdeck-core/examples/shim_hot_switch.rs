//! Real JVM smoke test in an isolated JDeck home; does not edit user PATH/registry.
use jdeck_core::{config::ConfigStore, scan, shims};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

struct CurrentCleanup(PathBuf);
impl Drop for CurrentCleanup {
    fn drop(&mut self) {
        if fs::read_link(&self.0).is_ok() {
            #[cfg(target_os = "windows")]
            let _ = fs::remove_dir(&self.0);
            #[cfg(not(target_os = "windows"))]
            let _ = fs::remove_file(&self.0);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    let with_current = arguments.len() == 4 && arguments[3] == Path::new("--with-current");
    let shim_only = arguments.len() == 4 && arguments[3] == Path::new("--shim-only");
    if arguments.len() != 3 && !with_current && !shim_only {
        return Err("Usage: cargo run -p jdeck-core --example shim_hot_switch -- <shim-executable> <jdk-home-1> <jdk-home-2> [--with-current|--shim-only]".into());
    }
    let directory = tempfile::tempdir()?;
    let store = ConfigStore::new(directory.path().join("jdeck"));
    let _cleanup = CurrentCleanup(store.home().join("current"));
    store.initialize()?;
    let a = scan::import(&store, &arguments[1])?.jdks[0].clone();
    let config = scan::import(&store, &arguments[2])?;
    let b = config
        .jdks
        .iter()
        .find(|jdk| jdk.id != a.id)
        .ok_or("Two distinct JDK installations are required")?
        .clone();
    let deployment = shims::deploy(&store, &arguments[0])?;
    let mut path = vec![deployment.directory.clone()];
    path.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path = std::env::join_paths(path)?;
    let parent_java_home = std::env::var_os("JAVA_HOME");
    // One parent process, one unchanged child PATH: only config.json changes per run.
    for jdk in [&a, &b, &a] {
        if with_current || shim_only {
            let activation = if shim_only {
                shims::activate_for_desktop(&store, &jdk.id, directory.path())?
            } else {
                shims::activate(&store, &jdk.id, directory.path())?
            };
            if with_current {
                assert_eq!(
                    store.home().join("current").canonicalize()?,
                    jdk.path.canonicalize()?
                );
            }
            if let Some(warning) = activation.config.current_link_warning {
                println!("NOTICE: {warning}");
            }
        } else {
            store.update(|config| {
                config.global_jdk_id = Some(jdk.id.clone());
                Ok(())
            })?;
        }
        let start = Instant::now();
        let output = Command::new("java")
            .env("PATH", &path)
            .env_remove("JDECK_JAVA_VERSION")
            .args(["-XshowSettings:properties", "-version"])
            .current_dir(directory.path())
            .output()?;
        if !output.status.success() {
            return Err(format!(
                "Shim invocation failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let property = |name: &str| {
            text.lines()
                .find_map(|line| line.trim().strip_prefix(&format!("{name} = ")))
                .map(str::trim)
        };
        let java_home = property("java.home").ok_or("JVM did not report java.home")?;
        let version = property("java.version").ok_or("JVM did not report java.version")?;
        if Path::new(java_home).canonicalize()? != jdk.path.canonicalize()?
            || scan::major_version(version)? != jdk.major_version
        {
            return Err(format!(
                "Wrong JVM selected: {version} at {java_home}, expected {}",
                jdk.path.display()
            )
            .into());
        }
        println!(
            "Java {version} | java.home={java_home} | process including JVM startup: {:.2} ms",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
    assert_eq!(std::env::var_os("JAVA_HOME"), parent_java_home);
    assert!(fs::read_dir(store.home().join("shims"))?.count() >= 14);
    println!("PASS: actual Java {} -> {} -> {}, same parent and PATH; current-link validation: {}. No persistent user environment edits.", a.major_version, b.major_version, a.major_version, with_current);
    Ok(())
}
