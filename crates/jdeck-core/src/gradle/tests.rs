use super::script::{preset_slug, OFFICIAL};
use super::*;
use std::sync::atomic::AtomicBool;

fn workspace(name: &str) -> (PathBuf, ConfigStore, PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "jdeck-gradle-{name}-{}-{}",
        std::process::id(),
        unique_id()
    ));
    let store = ConfigStore::new(root.join("jdeck-home"));
    store.initialize().unwrap();
    let profile = root.join("profile");
    (root, store, profile)
}

// Every test reads and writes an explicit temporary Gradle home, so the real
// `~/.gradle` is never touched even when `GRADLE_USER_HOME` is set.
fn apply(store: &ConfigStore, profile: &Path, preset: MirrorPreset) -> Result<GradleStatus> {
    let home = profile.join(".gradle");
    apply_gradle_mirror_at(store, &home, GradleHomeSource::Default, preset)
}

fn inspect(store: &ConfigStore, profile: &Path) -> GradleStatus {
    let home = profile.join(".gradle");
    inspect_gradle_at(store, &home, GradleHomeSource::Default, None).unwrap()
}

fn restore(store: &ConfigStore, profile: &Path, id: &str) -> Result<GradleStatus> {
    let home = profile.join(".gradle");
    restore_gradle_backup_at(store, &home, GradleHomeSource::Default, id)
}

fn script_of(profile: &Path) -> PathBuf {
    profile.join(".gradle").join("init.d").join(SCRIPT_NAME)
}

#[test]
fn presets_generate_stable_scripts_that_replace_the_official_repositories() {
    assert!(generated_script(MirrorPreset::Official).is_none());
    assert!(generated_script(MirrorPreset::Custom).is_none());
    for preset in [
        MirrorPreset::Aliyun,
        MirrorPreset::Tencent,
        MirrorPreset::Huawei,
    ] {
        let script = generated_script(preset).unwrap();
        assert!(script.starts_with(MANAGED_MARKER));
        assert!(script.contains(&format!("// preset: {}", preset_slug(preset))));
        for address in OFFICIAL {
            assert!(script.contains(address), "missing upstream {address}");
        }
        for address in repositories(preset).unwrap() {
            assert!(script.contains(address), "{preset:?} missing {address}");
        }
        assert_eq!(generated_script(preset).as_deref(), Some(script.as_str()));
    }
    let aliyun = generated_script(MirrorPreset::Aliyun).unwrap();
    assert!(aliyun.contains("repository/google"));
    assert!(aliyun.contains("repository/gradle-plugin"));
    assert_eq!(
        detect_preset(Some(&generated_script(MirrorPreset::Tencent).unwrap())),
        MirrorPreset::Tencent
    );
    assert_eq!(detect_preset(None), MirrorPreset::Official);
    assert_eq!(detect_preset(Some("// other")), MirrorPreset::Custom);
}

#[test]
fn applying_a_preset_writes_one_script_and_is_idempotent() {
    let (root, store, profile) = workspace("apply");
    let status = apply(&store, &profile, MirrorPreset::Aliyun).unwrap();
    assert_eq!(status.preset, MirrorPreset::Aliyun);
    assert!(status.script_exists && status.script_owned);
    assert_eq!(status.backups.len(), 1);
    assert!(!status.backups[0].original_exists);
    let written = fs::read_to_string(script_of(&profile)).unwrap();
    assert!(written.starts_with(MANAGED_MARKER));
    assert_eq!(written.matches(MANAGED_MARKER).count(), 1);

    let again = apply(&store, &profile, MirrorPreset::Aliyun).unwrap();
    assert_eq!(fs::read_to_string(script_of(&profile)).unwrap(), written);
    assert_eq!(
        again.backups.len(),
        1,
        "an idempotent apply must not add a backup"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn switching_presets_replaces_the_managed_block_and_keeps_history() {
    let (root, store, profile) = workspace("switch");
    apply(&store, &profile, MirrorPreset::Aliyun).unwrap();
    let tencent = apply(&store, &profile, MirrorPreset::Tencent).unwrap();
    assert_eq!(tencent.preset, MirrorPreset::Tencent);
    let text = fs::read_to_string(script_of(&profile)).unwrap();
    assert!(text.contains("mirrors.cloud.tencent.com"));
    assert!(!text.contains("maven.aliyun.com"));
    assert_eq!(text.matches(MANAGED_MARKER).count(), 1);
    assert_eq!(tencent.backups.len(), 2);
    // The first backup captured an absent script, so only the second has a file.
    assert_eq!(
        tencent
            .backups
            .iter()
            .filter(|backup| backup.backup_path.is_some())
            .count(),
        1
    );

    let official = apply(&store, &profile, MirrorPreset::Official).unwrap();
    assert_eq!(official.preset, MirrorPreset::Official);
    assert!(!official.script_exists);
    assert!(!script_of(&profile).exists());
    assert_eq!(official.backups.len(), 3);
    assert!(official.repositories.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hand_edited_scripts_and_foreign_files_are_never_overwritten() {
    let (root, store, profile) = workspace("refuse");
    let script = script_of(&profile);
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    let hand_edited = format!("{MANAGED_MARKER}\n// preset: aliyun\n// my own tweak\n");
    fs::write(&script, &hand_edited).unwrap();
    let status = inspect(&store, &profile);
    assert_eq!(status.preset, MirrorPreset::Custom);
    assert!(status.script_owned);
    let error = apply(&store, &profile, MirrorPreset::Huawei)
        .unwrap_err()
        .to_string();
    assert!(error.contains("手工修改"), "{error}");
    assert_eq!(fs::read_to_string(&script).unwrap(), hand_edited);
    assert!(list_gradle_backups(&store).unwrap().is_empty());

    let foreign = "// someone else's init script\n";
    fs::write(&script, foreign).unwrap();
    let unmanaged = inspect(&store, &profile);
    assert!(!unmanaged.script_owned);
    assert_eq!(unmanaged.preset, MirrorPreset::Custom);
    let error = apply(&store, &profile, MirrorPreset::Aliyun)
        .unwrap_err()
        .to_string();
    assert!(error.contains("不是 JDeck"), "{error}");
    assert_eq!(fs::read_to_string(&script).unwrap(), foreign);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn restore_brings_back_the_previous_script_with_compare_before_restore() {
    let (root, store, profile) = workspace("restore");
    apply(&store, &profile, MirrorPreset::Aliyun).unwrap();
    let aliyun = fs::read_to_string(script_of(&profile)).unwrap();
    apply(&store, &profile, MirrorPreset::Tencent).unwrap();
    let tencent = list_gradle_backups(&store).unwrap().remove(0);
    let restored = restore(&store, &profile, &tencent.id).unwrap();
    assert_eq!(restored.preset, MirrorPreset::Aliyun);
    assert_eq!(fs::read_to_string(script_of(&profile)).unwrap(), aliyun);

    apply(&store, &profile, MirrorPreset::Tencent).unwrap();
    fs::write(script_of(&profile), "// later edit\n").unwrap();
    let latest = list_gradle_backups(&store).unwrap().remove(0);
    let error = restore(&store, &profile, &latest.id)
        .unwrap_err()
        .to_string();
    assert!(error.contains("后续编辑"), "{error}");
    assert_eq!(
        fs::read_to_string(script_of(&profile)).unwrap(),
        "// later edit\n"
    );
    assert!(restore(&store, &profile, "not-an-id").is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn restores_an_originally_absent_script_by_removing_the_managed_one() {
    let (root, store, profile) = workspace("restore-absent");
    apply(&store, &profile, MirrorPreset::Huawei).unwrap();
    let first = list_gradle_backups(&store).unwrap().remove(0);
    assert!(!first.original_exists);
    restore(&store, &profile, &first.id).unwrap();
    assert!(!script_of(&profile).exists());
    assert!(!inspect(&store, &profile).script_exists);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn gradle_user_home_is_respected_and_cache_size_is_measured() {
    let (root, store, profile) = workspace("home");
    let custom = root.join("custom-gradle-home");
    fs::create_dir_all(custom.join("caches").join("modules-2")).unwrap();
    fs::write(
        custom.join("caches").join("modules-2").join("artifact"),
        vec![0u8; 4096],
    )
    .unwrap();
    let (resolved, source) = resolve_home(&profile, Some(custom.clone().into_os_string()));
    assert_eq!(resolved, custom);
    assert_eq!(source, GradleHomeSource::Environment);
    let status = inspect_gradle_at(&store, &resolved, source, None).unwrap();
    assert_eq!(status.gradle_home, custom);
    assert_eq!(status.home_source, GradleHomeSource::Environment);
    assert_eq!(status.caches_size, Some(4096));
    assert_eq!(status.init_script, custom.join("init.d").join(SCRIPT_NAME));
    assert!(status.gradle_path.is_none());

    let (relative, relative_source) = resolve_home(&profile, Some(OsString::from("relative/path")));
    assert_eq!(relative, profile.join(".gradle"));
    assert_eq!(relative_source, GradleHomeSource::Default);
    let status = inspect_gradle_at(&store, &relative, relative_source, None).unwrap();
    assert_eq!(status.caches_size, None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn custom_preset_is_rejected_before_touching_anything() {
    let (root, store, profile) = workspace("custom");
    assert!(apply(&store, &profile, MirrorPreset::Custom).is_err());
    assert!(!script_of(&profile).exists());
    assert!(list_gradle_backups(&store).unwrap().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn backups_are_pruned_and_live_under_the_jdeck_home() {
    let (root, store, profile) = workspace("prune");
    for preset in [
        MirrorPreset::Aliyun,
        MirrorPreset::Tencent,
        MirrorPreset::Huawei,
    ] {
        apply(&store, &profile, preset).unwrap();
    }
    let backups = list_gradle_backups(&store).unwrap();
    assert_eq!(backups.len(), 3);
    for backup in &backups {
        let Some(path) = &backup.backup_path else {
            assert!(!backup.original_exists);
            continue;
        };
        assert!(backup.original_exists);
        assert_eq!(path.parent().unwrap(), store.home().join("backups"));
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("gradle-init-"), "{name}");
        assert!(name.ends_with(".gradle"), "{name}");
    }
    let files = fs::read_dir(store.home().join("backups"))
        .unwrap()
        .flatten()
        .filter(|entry| entry.path().extension().and_then(OsStr::to_str) == Some("gradle"))
        .count();
    // before/after snapshots: after(aliyun) + before/after(tencent) + before/after(huawei)
    assert_eq!(files, 5);
    fs::remove_dir_all(root).unwrap();
}

fn fake_gradle(root: &Path, version: &str) -> PathBuf {
    let path = root.join(format!("gradle-{version}"));
    fs::create_dir_all(path.join("bin")).unwrap();
    fs::create_dir_all(path.join("lib")).unwrap();
    fs::write(path.join("bin").join("gradle"), "#!/bin/sh\n").unwrap();
    #[cfg(target_os = "windows")]
    fs::write(path.join("bin").join("gradle.bat"), "@echo off\r\n").unwrap();
    fs::write(
        path.join("lib").join(format!("gradle-core-{version}.jar")),
        b"jar",
    )
    .unwrap();
    path
}

#[test]
fn gradle_version_import_activate_remove_and_cache_cleanup() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().join("jdeck"));
    store.initialize().unwrap();
    let path = fake_gradle(temp.path(), "8.10.2");
    assert_eq!(parse_gradle_core_version(&path).unwrap(), "8.10.2");
    let first = import_gradle(&store, &path).unwrap();
    let second = import_gradle(&store, &path).unwrap();
    assert_eq!(first.id, second.id);
    activate_gradle(&store, &first.id).unwrap();
    assert_eq!(active_gradle(&store).unwrap().unwrap().id, first.id);
    // Active Gradle cannot be removed.
    assert!(remove_gradle(&store, &first.id).is_err());

    let root = gradles_dir(&store).unwrap();
    let staging = root.join(".jdeck-staging");
    fs::create_dir_all(&staging).unwrap();
    let source = fake_gradle(&staging, "7.6.4");
    let managed =
        commit_gradle_install(&store, "7.6.4", &source, &root, &AtomicBool::new(false)).unwrap();
    assert!(managed.path.is_dir());
    remove_gradle(&store, &managed.id).unwrap();
    assert!(!managed.path.exists());

    // Cache listing and safe targeted cleanup.
    let home = temp.path().join("gradle-home");
    fs::create_dir_all(home.join("caches/modules-2")).unwrap();
    fs::write(home.join("caches/modules-2/a.bin"), vec![1u8; 512]).unwrap();
    let dirs = list_gradle_cache_dirs(&home).unwrap();
    assert_eq!(dirs.len(), 1);
    assert_eq!(dirs[0].name, "modules-2");
    assert_eq!(dirs[0].size_bytes, 512);
    assert!(clean_gradle_cache_dir(&home, "../escape").is_err());
    assert_eq!(clean_gradle_cache_dir(&home, "modules-2").unwrap(), 512);
    assert!(list_gradle_cache_dirs(&home).unwrap().is_empty());
}
