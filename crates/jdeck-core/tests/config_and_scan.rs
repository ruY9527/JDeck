use jdeck_core::{config::ConfigStore, model::JdkSource, scan};
use std::{fs, path::Path};

fn fixture(home: &Path, version: &str) {
    fs::create_dir_all(home.join("bin")).unwrap();
    for tool in ["java", "javac"] {
        fs::write(
            home.join(format!("bin/{tool}{}", std::env::consts::EXE_SUFFIX)),
            b"fixture executable: release parsing must not execute this",
        )
        .unwrap();
    }
    fs::write(
        home.join("release"),
        format!(
            "JAVA_VERSION=\"{version}\"\nIMPLEMENTOR=\"Eclipse Adoptium\"\nOS_ARCH=\"amd64\"\n"
        ),
    )
    .unwrap();
    if scan::major_version(version).unwrap() >= 9 {
        fs::create_dir_all(home.join("lib")).unwrap();
        fs::write(home.join("lib/modules"), b"runtime image fixture").unwrap();
    }
}

#[test]
fn atomic_config_updates_preserve_old_data_on_error() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().join("config"));
    let original = store.initialize().unwrap();
    assert_eq!(original.schema_version, 1);
    assert_eq!(store.load().unwrap(), original);
    assert!(store
        .update(|config| {
            config.schema_version = 999;
            Ok(())
        })
        .is_err());
    assert_eq!(store.load().unwrap(), original);
    assert!(store
        .update(|_| Err(jdeck_core::Error::Invalid("abort".into())))
        .is_err());
    assert_eq!(store.load().unwrap(), original);
}

#[test]
fn corrupt_and_future_configs_are_never_silently_overwritten() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().into());
    fs::write(store.path(), b"{broken}").unwrap();
    assert!(store.initialize().is_err());
    assert_eq!(fs::read(store.path()).unwrap(), b"{broken}");
    fs::write(
        store.path(),
        r#"{"schema_version":42,"global_jdk_id":null,"jdks_dir":"/tmp"}"#,
    )
    .unwrap();
    assert!(store.initialize().is_err());
}

#[test]
fn config_updates_are_serialized_across_threads() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().into());
    store.initialize().unwrap();
    std::thread::scope(|scope| {
        for i in 0..8 {
            let store = &store;
            scope.spawn(move || {
                store
                    .update(|config| {
                        config.proxy.url.push_str(&i.to_string());
                        Ok(())
                    })
                    .unwrap();
            });
        }
    });
    assert_eq!(store.load().unwrap().proxy.url.len(), 8);
}

#[test]
fn scanner_reads_release_without_executing_and_deduplicates_bundles() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("temurin 21.jdk/Contents/Home");
    fixture(&home, "21.0.5+11");
    let report = scan::scan_paths(&[
        temp.path().into(),
        home.clone(),
        home.parent().unwrap().into(),
    ]);
    assert_eq!(report.jdks.len(), 1);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let jdk = &report.jdks[0];
    assert_eq!(jdk.version, "21.0.5+11");
    assert_eq!(jdk.vendor, "Eclipse Adoptium");
    assert_eq!(jdk.arch, "x86_64");
    assert_eq!(jdk.major_version, 21);
    assert!(jdk.size_bytes > 0);
    assert_eq!(
        jdk.path.canonicalize().unwrap(),
        home.canonicalize().unwrap()
    );
}

#[test]
fn import_is_idempotent_and_preserves_managed_source_and_active_id() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("jdk");
    fixture(&home, "1.8.0_432");
    let store = ConfigStore::new(temp.path().join("config"));
    store.initialize().unwrap();
    let config = scan::import(&store, &home).unwrap();
    let id = config.jdks[0].id.clone();
    store
        .update(|config| {
            config.jdks[0].source = JdkSource::Managed;
            config.global_jdk_id = Some(id.clone());
            Ok(())
        })
        .unwrap();
    let config = scan::import(&store, &home).unwrap();
    assert_eq!(config.jdks.len(), 1);
    assert_eq!(config.jdks[0].source, JdkSource::Managed);
    assert_eq!(config.global_jdk_id, Some(id));
}

#[test]
fn missing_jdk_and_jre_only_directories_are_rejected() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("bin")).unwrap();
    fs::write(
        temp.path()
            .join(format!("bin/java{}", std::env::consts::EXE_SUFFIX)),
        "",
    )
    .unwrap();
    assert!(scan::inspect(temp.path(), JdkSource::Imported).is_err());
    assert!(scan::scan_paths(&[temp.path().join("missing")])
        .jdks
        .is_empty());
}

#[test]
fn runtime_build_version_and_arm_architecture_are_preserved() {
    let temp = tempfile::tempdir().unwrap();
    fixture(temp.path(), "21.0.5");
    fs::write(temp.path().join("release"), "JAVA_VERSION=\"21.0.5\"\nJAVA_RUNTIME_VERSION=\"21.0.5+11-LTS\"\nIMPLEMENTOR=\"Azul Systems, Inc.\"\nOS_ARCH=\"arm64\"\n").unwrap();
    let jdk = scan::inspect(temp.path(), JdkSource::Imported).unwrap();
    assert_eq!(jdk.version, "21.0.5+11-LTS");
    assert_eq!(jdk.arch, "aarch64");
    assert_eq!(jdk.vendor, "Azul Systems, Inc.");
}

#[test]
fn incomplete_modular_jdk_is_reported_and_cannot_be_imported() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("incomplete-jdk");
    fixture(&home, "15.0.10");
    fs::remove_file(home.join("lib/modules")).unwrap();
    let report = scan::scan_paths(std::slice::from_ref(&home));
    assert!(report.jdks.is_empty());
    assert_eq!(report.warnings.len(), 1);
    assert!(report.warnings[0].contains("lib"));
    assert!(report.warnings[0].contains("modules"));
    let store = ConfigStore::new(temp.path().join("config"));
    let original = store.initialize().unwrap();
    assert!(scan::import(&store, &home).is_err());
    assert_eq!(store.load().unwrap(), original);
}

#[test]
fn invalid_active_reference_and_duplicate_install_are_rejected() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().join("config"));
    store.initialize().unwrap();
    assert!(store
        .update(|config| {
            config.global_jdk_id = Some("missing".into());
            Ok(())
        })
        .is_err());
    fixture(&temp.path().join("jdk"), "25-ea");
    scan::import(&store, &temp.path().join("jdk")).unwrap();
    assert!(store
        .update(|config| {
            config.jdks.push(config.jdks[0].clone());
            Ok(())
        })
        .is_err());
}
