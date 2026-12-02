//! Online acceptance against the real Foojay service, with an isolated profile.
use jdeck_core::{
    config::ConfigStore,
    download::{self, CatalogQuery},
    Error, Result,
};
use std::{path::PathBuf, sync::atomic::AtomicBool};
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        return Err(Error::Invalid(
            "Usage: validate_m4 <absolute-isolated-home> <catalog|install|doctor> [proxy-url]"
                .into(),
        ));
    }
    let home = PathBuf::from(&args[0]);
    if !home.is_absolute() {
        return Err(Error::Invalid(
            "An absolute isolated profile is required".into(),
        ));
    }
    let store = ConfigStore::new(home);
    store.initialize()?;
    if let Some(proxy) = args.get(2) {
        store.update(|c| {
            c.proxy.enabled = true;
            c.proxy.url = proxy.clone();
            Ok(())
        })?;
    }
    let cancel = AtomicBool::new(false);
    if args[1] == "doctor" {
        let profile = dirs::home_dir().ok_or_else(|| Error::Invalid("No user home".into()))?;
        println!(
            "{}",
            serde_json::to_string_pretty(&jdeck_core::doctor::diagnose(&store, &profile)?)?
        );
    } else {
        // A distribution may not publish the same Java major on every native
        // architecture. Empty catalog results permit a compatible fallback;
        // transport/protocol failures still fail acceptance immediately.
        let mut packages = vec![];
        for (distribution, version) in [("temurin", 17), ("temurin", 21), ("microsoft", 21)] {
            packages = download::catalog(
                &store,
                &CatalogQuery {
                    version: Some(version),
                    lts: true,
                    distribution: Some(distribution.into()),
                },
                &cancel,
            )?;
            if !packages.is_empty() {
                break;
            }
        }
        println!("{}", serde_json::to_string_pretty(&packages)?);
        if args[1] == "install" {
            let package = packages.first().ok_or_else(|| {
                Error::Invalid("No compatible Temurin / Microsoft OpenJDK package".into())
            })?;
            let jdk = download::install(&store, &package.id, &cancel, |event| {
                println!(
                    "{}",
                    serde_json::to_string(&event).unwrap_or_else(|e| e.to_string())
                )
            })?;
            let output = jdeck_core::platform::java_command(
                &jdk.path
                    .join(format!("bin/java{}", std::env::consts::EXE_SUFFIX)),
            )
            .arg("-version")
            .output()?;
            if !output.status.success() {
                return Err(Error::Invalid(
                    String::from_utf8_lossy(&output.stderr).into(),
                ));
            }
            println!(
                "Installed and executed {}: {}",
                jdk.path.display(),
                String::from_utf8_lossy(&output.stderr)
            );
        } else if args[1] != "catalog" {
            return Err(Error::Invalid("Expected catalog, install or doctor".into()));
        }
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("M4 acceptance failed: {error}");
        std::process::exit(1);
    }
}
