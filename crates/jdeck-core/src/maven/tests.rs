use super::*;
use std::sync::atomic::AtomicBool;

fn workspace(name: &str) -> (PathBuf, ConfigStore, PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "jdeck-maven-{name}-{}-{}",
        std::process::id(),
        unique_id()
    ));
    let home = root.join("jdeck-home");
    let profile = root.join("profile");
    let store = ConfigStore::new(home.clone());
    store.initialize().unwrap();
    (root, store, profile)
}

fn settings(profile: &Path) -> PathBuf {
    profile.join(".m2").join("settings.xml")
}

#[test]
fn parses_mirrors_repository_and_recognizes_presets() {
    let (root, _, profile) = workspace("inspect");
    let path = settings(&profile);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!(r#"<settings><localRepository>{}</localRepository><mirrors><mirror><id>ali</id><name>Aliyun</name><url>https://maven.aliyun.com/repository/central</url><mirrorOf>central</mirrorOf></mirror></mirrors></settings>"#, encode_xml(&root.join("repo").to_string_lossy()))).unwrap();
    let status = inspect_maven_with_path(&profile, None).unwrap();
    assert_eq!(status.preset, MirrorPreset::Aliyun);
    assert_eq!(status.local_repository, root.join("repo"));
    assert_eq!(status.mirrors[0].name.as_deref(), Some("Aliyun"));
    assert_eq!(status.local_repository_size, Some(0));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn updates_only_managed_mirror_and_local_repository() {
    let (root, store, profile) = workspace("preserve");
    let path = settings(&profile);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = r#"<?xml version="1.0"?>
<settings>
  <servers><server><id>private</id><username>user &amp; team</username></server></servers>
  <profiles><profile><id>release</id></profile></profiles>
  <proxies><proxy><id>proxy</id></proxy></proxies>
  <mirrors><mirror><id>other</id><url>https://example.invalid/other</url><mirrorOf>other</mirrorOf></mirror></mirrors>
</settings>"#;
    fs::write(&path, original).unwrap();
    let repository = root.join("repository with & symbols");
    let status = update_maven_settings(
        &store,
        &profile,
        Some(MirrorPreset::Aliyun),
        Some(repository.clone()),
    )
    .unwrap();
    let updated = fs::read_to_string(&path).unwrap();
    for preserved in [
        "<servers><server><id>private</id><username>user &amp; team</username></server></servers>",
        "<profiles><profile><id>release</id></profile></profiles>",
        "<proxies><proxy><id>proxy</id></proxy></proxies>",
        "<id>other</id>",
    ] {
        assert!(
            updated.contains(preserved),
            "missing preserved XML: {preserved}"
        );
    }
    assert!(updated.contains(MANAGED_BEGIN));
    assert!(updated.contains("repository with &amp; symbols"));
    assert_eq!(status.local_repository, repository);
    let first = list_maven_backups(&store).unwrap();
    assert_eq!(first.len(), 1);

    let status =
        update_maven_settings(&store, &profile, Some(MirrorPreset::Tencent), None).unwrap();
    assert_eq!(status.preset, MirrorPreset::Tencent);
    let switched = fs::read_to_string(&path).unwrap();
    assert_eq!(switched.matches(MANAGED_BEGIN).count(), 1);
    assert!(!switched.contains("jdeck-aliyun"));
    assert!(switched.contains("<id>other</id>"));

    let official =
        update_maven_settings(&store, &profile, Some(MirrorPreset::Official), None).unwrap();
    assert_eq!(official.preset, MirrorPreset::Official);
    let official_xml = fs::read_to_string(&path).unwrap();
    assert!(!official_xml.contains(MANAGED_BEGIN));
    assert!(official_xml.contains("<id>other</id>"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn idempotent_update_does_not_create_a_backup() {
    let (root, store, profile) = workspace("idempotent");
    update_maven_settings(
        &store,
        &profile,
        Some(MirrorPreset::Huawei),
        Some(root.join("repo")),
    )
    .unwrap();
    let before = fs::read(settings(&profile)).unwrap();
    update_maven_settings(
        &store,
        &profile,
        Some(MirrorPreset::Huawei),
        Some(root.join("repo")),
    )
    .unwrap();
    assert_eq!(fs::read(settings(&profile)).unwrap(), before);
    assert_eq!(list_maven_backups(&store).unwrap().len(), 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn restore_uses_compare_before_restore_and_supports_originally_absent_file() {
    let (root, store, profile) = workspace("restore");
    let original = "<settings><servers><server><id>keep</id></server></servers></settings>";
    fs::create_dir_all(settings(&profile).parent().unwrap()).unwrap();
    fs::write(settings(&profile), original).unwrap();
    update_maven_settings(&store, &profile, Some(MirrorPreset::Aliyun), None).unwrap();
    let backup = list_maven_backups(&store).unwrap().remove(0);
    restore_maven_backup(&store, &profile, &backup.id).unwrap();
    assert_eq!(fs::read_to_string(settings(&profile)).unwrap(), original);

    fs::write(settings(&profile), "<settings>user edit</settings>").unwrap();
    let error = restore_maven_backup(&store, &profile, &backup.id)
        .unwrap_err()
        .to_string();
    assert!(error.contains("后续编辑"));
    assert_eq!(
        fs::read_to_string(settings(&profile)).unwrap(),
        "<settings>user edit</settings>"
    );

    let (absent_root, absent_store, absent_profile) = workspace("restore-absent");
    update_maven_settings(
        &absent_store,
        &absent_profile,
        Some(MirrorPreset::Aliyun),
        None,
    )
    .unwrap();
    let absent = list_maven_backups(&absent_store).unwrap().remove(0);
    restore_maven_backup(&absent_store, &absent_profile, &absent.id).unwrap();
    assert!(!settings(&absent_profile).exists());
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(absent_root).unwrap();
}

#[test]
fn rejects_invalid_input_and_broken_managed_markers() {
    let (root, store, profile) = workspace("invalid");
    assert!(
        update_maven_settings(&store, &profile, None, Some(PathBuf::from("relative"))).is_err()
    );
    assert!(update_maven_settings(&store, &profile, Some(MirrorPreset::Custom), None).is_err());
    fs::create_dir_all(settings(&profile).parent().unwrap()).unwrap();
    fs::write(
        settings(&profile),
        format!("<settings><mirrors>{MANAGED_BEGIN}</mirrors></settings>"),
    )
    .unwrap();
    assert!(update_maven_settings(&store, &profile, Some(MirrorPreset::Aliyun), None).is_err());
    assert!(list_maven_backups(&store).unwrap().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn parser_handles_comments_cdata_and_namespace_prefixes() {
    let source = r#"<?xml version="1.0"?><s:settings xmlns:s="urn:test"><!-- <mirror> --><s:mirrors><s:mirror><s:id>x</s:id><s:url><![CDATA[https://example.invalid/?a=1&b=2]]></s:url><s:mirrorOf>central</s:mirrorOf></s:mirror></s:mirrors></s:settings>"#;
    let elements = parse_xml(source).unwrap();
    let settings = root_settings(&elements).unwrap();
    let mirrors = direct_children(&elements, settings, "mirrors");
    let mirror = direct_child(&elements, mirrors[0], "mirror").unwrap();
    let parsed = parse_mirror(source, mirror, &elements).unwrap();
    assert_eq!(parsed.id, "x");
    assert_eq!(parsed.mirror_of, "central");
    assert!(updated_namespace_preservation(source));
}

#[test]
fn aliyun_preset_uses_the_public_repository() {
    let updated = update_mirror("<settings/>", MirrorPreset::Aliyun).unwrap();
    assert!(updated.contains("https://maven.aliyun.com/repository/public"));
    assert_eq!(
        MirrorPreset::from_url("https://maven.aliyun.com/repository/public"),
        MirrorPreset::Aliyun
    );
}

#[test]
fn self_closing_mirrors_element_is_expanded_so_the_mirror_stays_inside() {
    let updated = update_mirror("<settings><mirrors/></settings>", MirrorPreset::Aliyun).unwrap();
    let elements = parse_xml(&updated).unwrap();
    let settings = root_settings(&elements).unwrap();
    let mirrors = direct_children(&elements, settings, "mirrors");
    assert_eq!(mirrors.len(), 1);
    assert!(direct_child(&elements, mirrors[0], "mirror").is_some());
    let status_mirrors: Vec<_> = elements
        .iter()
        .filter(|e| e.name == "mirror" && contained_in_settings(e, settings, &elements))
        .collect();
    assert_eq!(status_mirrors.len(), 1);
    // Switching again keeps exactly one managed block.
    let again = update_mirror(&updated, MirrorPreset::Tencent).unwrap();
    assert_eq!(again.matches(MANAGED_BEGIN).count(), 1);
    assert!(again.contains("jdeck-tencent"));
}

#[test]
fn removing_a_managed_maven_with_missing_files_still_drops_the_record() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().join("jdeck"));
    store.initialize().unwrap();
    let root = mavens_dir(&store).unwrap();
    fs::create_dir_all(&root).unwrap();
    let source = fake_maven(&root.join(".jdeck-staging"), "3.8.8");
    let install =
        commit_maven_install(&store, "3.8.8", &source, &root, &AtomicBool::new(false)).unwrap();
    fs::remove_dir_all(&install.path).unwrap();
    remove_maven(&store, &install.id).unwrap();
    assert!(store.load().unwrap().mavens.is_empty());
}

#[test]
fn expands_a_self_closing_settings_root_before_inserting() {
    let updated = update_local_repository("<settings/>", Path::new("/tmp/repository")).unwrap();
    assert!(updated.contains("<settings>"));
    assert!(updated.contains("<localRepository>/tmp/repository</localRepository>"));
    assert!(updated.contains("</settings>"));
    let updated = update_mirror("<settings />", MirrorPreset::Aliyun).unwrap();
    assert!(updated.contains(MANAGED_BEGIN));
    assert_eq!(
        parse_xml(&updated)
            .unwrap()
            .iter()
            .filter(|e| e.name == "settings")
            .count(),
        1
    );
}

fn updated_namespace_preservation(source: &str) -> bool {
    let updated = update_mirror(source, MirrorPreset::Aliyun).unwrap();
    updated.contains("<s:mirrors>") && updated.contains("xmlns:s=\"urn:test\"")
}

fn fake_maven(root: &Path, version: &str) -> PathBuf {
    let path = root.join(format!("apache-maven-{version}"));
    fs::create_dir_all(path.join("bin")).unwrap();
    fs::create_dir_all(path.join("lib")).unwrap();
    fs::write(path.join("bin").join("mvn"), "#!/bin/sh\n").unwrap();
    #[cfg(target_os = "windows")]
    fs::write(path.join("bin").join("mvn.cmd"), "@echo off\r\n").unwrap();
    fs::write(
        path.join("lib").join(format!("maven-core-{version}.jar")),
        b"jar",
    )
    .unwrap();
    path
}

#[test]
fn maven_core_version_is_parsed_from_the_exact_jar_name() {
    let temp = tempfile::tempdir().unwrap();
    let path = fake_maven(temp.path(), "3.9.9");
    assert_eq!(parse_maven_core_version(&path).unwrap(), "3.9.9");
    fs::write(path.join("lib").join("maven-core-3.8.8.jar"), b"jar").unwrap();
    assert!(parse_maven_core_version(&path).is_err());
    fs::remove_file(path.join("lib").join("maven-core-3.8.8.jar")).unwrap();
    fs::remove_file(path.join("lib").join("maven-core-3.9.9.jar")).unwrap();
    assert!(parse_maven_core_version(&path).is_err());
}

#[test]
fn importing_the_same_directory_is_idempotent() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().to_path_buf());
    store.initialize().unwrap();
    let path = fake_maven(temp.path(), "3.6.3");
    let first = import_maven(&store, &path).unwrap();
    let second = import_maven(&store, &path).unwrap();
    assert_eq!(first.id, second.id);
    assert_eq!(store.load().unwrap().mavens.len(), 1);
    assert!(activate_maven(&store, &first.id).is_ok());
    assert_eq!(active_maven(&store).unwrap().unwrap().id, first.id);
    // Activated and imported entries are protected from deletion.
    assert!(remove_maven(&store, &first.id).is_err());
}

#[test]
fn removal_protects_project_bindings_and_managed_directories() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().to_path_buf());
    store.initialize().unwrap();
    let managed = mavens_dir(&store).unwrap();
    let path = fake_maven(&managed, "3.9.8");
    let install = import_maven(&store, &path).unwrap();
    store
        .update(|config| {
            config.projects.push(crate::model::Project {
                path: temp.path().join("repo"),
                jdk_id: "unused".into(),
                maven_id: Some(install.id.clone()),
                gradle_id: None,
                tag: None,
            });
            Ok(())
        })
        .expect_err("unknown JDK binding must be rejected");
    // Bind through a valid JDK so validation accepts the Maven binding.
    store
        .update(|config| {
            config.jdks.push(crate::model::Jdk {
                id: "jdk".into(),
                name: "JDK".into(),
                version: "21".into(),
                major_version: 21,
                vendor: "test".into(),
                arch: "x86_64".into(),
                path: temp.path().join("jdk"),
                source: crate::model::JdkSource::Managed,
                size_bytes: 0,
                alias: None,
                note: None,
            });
            config.projects.push(crate::model::Project {
                path: temp.path().join("repo"),
                jdk_id: "jdk".into(),
                maven_id: Some(install.id.clone()),
                gradle_id: None,
                tag: None,
            });
            Ok(())
        })
        .unwrap();
    assert!(remove_maven(&store, &install.id).is_err());
    store
        .update(|config| {
            config.projects.clear();
            Ok(())
        })
        .unwrap();
    remove_maven(&store, &install.id).unwrap();
    assert!(path.exists(), "imported entries keep the original files");
    assert!(store.load().unwrap().mavens.is_empty());

    // A managed entry inside <JDECK_HOME>/mavens is deleted on removal.
    let managed_path = fake_maven(&managed, "3.9.9");
    store
        .update(|config| {
            config.mavens.push(MavenInstall {
                id: "maven-3.9.9".into(),
                name: "Apache Maven 3.9.9".into(),
                version: "3.9.9".into(),
                path: managed_path.clone(),
                source: MavenSource::Managed,
                size_bytes: 0,
                alias: None,
                note: None,
            });
            Ok(())
        })
        .unwrap();
    remove_maven(&store, "maven-3.9.9").unwrap();
    assert!(
        !managed_path.exists(),
        "managed files are deleted on removal"
    );
}

#[test]
fn catalog_and_checksum_sidecars_are_well_formed() {
    let catalog = maven_catalog();
    assert_eq!(catalog.len(), 4);
    for entry in catalog {
        assert!(entry.version.starts_with("3."));
        assert!(entry
            .official_url
            .starts_with("https://archive.apache.org/"));
        assert!(entry.mirror_url.starts_with("https://"));
        assert_eq!(entry.checksum_url, format!("{}.sha512", entry.official_url));
        assert_eq!(
            entry.mirror_checksum_url,
            format!("{}.sha512", entry.mirror_url)
        );
        assert!(entry.archive.contains(&entry.version));
    }
    assert_eq!(parse_checksum("abc  apache-maven-3.9.9-bin.tar.gz\n"), None);
    let digest = "a".repeat(128);
    assert_eq!(
        parse_checksum(&format!("{digest}  archive.tar.gz")),
        Some(digest)
    );
}

#[test]
fn commit_maven_install_places_managed_maven_in_root() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().join("jdeck"));
    store.initialize().unwrap();
    let root = mavens_dir(&store).unwrap();
    fs::create_dir_all(&root).unwrap();
    let staging = root.join(".jdeck-staging");
    fs::create_dir_all(&staging).unwrap();
    let source = fake_maven(&staging, "3.9.9");
    let cancel = AtomicBool::new(false);
    let install = commit_maven_install(&store, "3.9.9", &source, &root, &cancel).unwrap();
    assert_eq!(install.id, "maven-3.9.9");
    assert_eq!(install.source, MavenSource::Managed);
    assert!(install.path.is_dir());
    assert_eq!(store.load().unwrap().mavens.len(), 1);
    // Re-installing the same version is rejected cleanly.
    let dup = fake_maven(&staging, "3.9.9");
    assert!(commit_maven_install(&store, "3.9.9", &dup, &root, &cancel).is_err());
}

#[test]
fn stale_maven_cache_cleanup_removes_only_metadata_and_keeps_artifacts() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join(".m2/repository/org/example/lib/1.0");
    fs::create_dir_all(&repo).unwrap();
    let jar = repo.join("lib-1.0.jar");
    let pom = repo.join("lib-1.0.pom");
    let stale1 = repo.join("lib-1.0.jar.lastUpdated");
    let stale2 = repo.join("_remote.repositories");
    fs::write(&jar, b"jar-bytes").unwrap();
    fs::write(&pom, b"pom-bytes").unwrap();
    fs::write(&stale1, b"stale").unwrap();
    fs::write(&stale2, b"remote").unwrap();

    let report = scan_maven_stale_files(temp.path()).unwrap();
    assert_eq!(report.file_count, 2);
    assert_eq!(report.total_bytes, 11);
    let cleaned = clean_maven_stale_files(temp.path()).unwrap();
    assert_eq!(cleaned.file_count, 2);
    assert!(jar.is_file());
    assert!(pom.is_file());
    assert!(!stale1.exists());
    assert!(!stale2.exists());
}
