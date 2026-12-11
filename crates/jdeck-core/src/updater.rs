//! In-app update check.
//!
//! No new HTTP stack: the system `curl` transport (`transport::CurlClient`) is
//! reused, so TLS, proxy configuration and cancellation behave exactly like the
//! download catalog. `semver` is the only extra crate and is already cached.
use crate::{
    model::ProxyConfig,
    transport::{validate_https, CurlClient},
    Error, Result,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, path::Path, sync::atomic::AtomicBool};

/// Upstream repository used for release checks. `JDECK_RELEASE_REPOSITORY`
/// overrides it for forks and staged testing.
pub const DEFAULT_REPOSITORY: &str = "jdeck-app/jdeck";
const NOTES_LIMIT: usize = 400;

pub fn repository() -> String {
    std::env::var("JDECK_RELEASE_REPOSITORY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_REPOSITORY.to_string())
}

/// Validate an `owner/repo` slug and build the GitHub "latest release" URL.
pub fn latest_release_url(repository: &str) -> Result<String> {
    let mut parts = repository.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(Error::Invalid(format!(
            "GitHub repository must be owner/name, got {repository}"
        )));
    };
    let valid = |value: &str| {
        !value.is_empty()
            && value != "."
            && value != ".."
            && !value.starts_with('.')
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    if !valid(owner) || !valid(name) {
        return Err(Error::Invalid(format!(
            "GitHub repository must be owner/name, got {repository}"
        )));
    }
    let url = format!("https://api.github.com/repos/{owner}/{name}/releases/latest");
    validate_https(&url)?;
    Ok(url)
}

/// Semantic comparison that ignores build metadata, as the semver spec requires.
pub fn compare_versions(latest: &Version, current: &Version) -> Ordering {
    latest
        .major
        .cmp(&current.major)
        .then(latest.minor.cmp(&current.minor))
        .then(latest.patch.cmp(&current.patch))
        .then(latest.pre.cmp(&current.pre))
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub published_at: Option<String>,
    pub notes_summary: Option<String>,
    pub recommended_asset: Option<String>,
}

/// `v0.3.0`, `0.3.0` and `V0.3.0` are all accepted; anything else is an error.
pub fn parse_version(tag: &str) -> Result<Version> {
    let trimmed = tag.trim();
    let without_prefix = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    if without_prefix.is_empty() {
        return Err(Error::Invalid(format!("Cannot parse version tag: {tag}")));
    }
    Version::parse(without_prefix)
        .map_err(|error| Error::Invalid(format!("Cannot parse version tag {tag}: {error}")))
}

/// Load the release page URL, keeping the HTTPS-only guarantee for the UI.
fn validated_release_url(url: &str) -> Result<String> {
    validate_https(url)?;
    Ok(url.to_string())
}

fn summary(body: Option<&str>) -> Option<String> {
    let text = body?.trim();
    if text.is_empty() {
        return None;
    }
    let mut summary = text.chars().take(NOTES_LIMIT).collect::<String>();
    if text.chars().count() > NOTES_LIMIT {
        summary.push('…');
    }
    Some(summary)
}

/// Rank candidate assets for one platform, best match first.
fn asset_preferences(os: &str, arch: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let (arch, suffixes): (&[&'static str], &[&'static str]) = match (os, arch) {
        ("windows", "aarch64") => (&["arm64", "aarch64"], &[".exe", ".msi", ".zip"]),
        ("windows", _) => (&["x64", "x86_64", "amd64"], &[".exe", ".msi", ".zip"]),
        ("macos", "x86_64") => (&["x64", "x86_64", "intel", "amd64"], &[".dmg", ".tar.gz"]),
        ("macos", _) => (&["aarch64", "arm64", "universal"], &[".dmg", ".tar.gz"]),
        ("linux", "aarch64") => (&["arm64", "aarch64"], &[".appimage", ".deb", ".tar.gz"]),
        ("linux", _) => (
            &["x64", "x86_64", "amd64"],
            &[".appimage", ".deb", ".tar.gz"],
        ),
        _ => (&[], &[]),
    };
    (arch.to_vec(), suffixes.to_vec())
}

/// Pick the installer a user of this platform should download.
pub fn recommended_asset(assets: &[ReleaseAsset], os: &str, arch: &str) -> Option<String> {
    let (tokens, suffixes) = asset_preferences(os, arch);
    let named = |asset: &ReleaseAsset| asset.name.to_ascii_lowercase();
    for suffix in &suffixes {
        if let Some(asset) = assets.iter().find(|asset| {
            let name = named(asset);
            name.ends_with(suffix) && tokens.iter().any(|token| name.contains(token))
        }) {
            return Some(asset.name.clone());
        }
    }
    // Universal macOS builds carry no architecture token; accept them only when unique.
    if os != "macos" {
        return None;
    }
    for suffix in &suffixes {
        let matches = assets
            .iter()
            .filter(|asset| named(asset).ends_with(suffix))
            .collect::<Vec<_>>();
        if matches.len() == 1 {
            return Some(matches[0].name.clone());
        }
    }
    None
}

/// Pure comparison step; `current` is `CARGO_PKG_VERSION` in production.
pub fn evaluate_release(
    release: &GithubRelease,
    current: &str,
    os: &str,
    arch: &str,
) -> Result<UpdateCheckResult> {
    let current_version = parse_version(current)?;
    let latest_version = parse_version(&release.tag_name)?;
    let release_url = validated_release_url(&release.html_url)?;
    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest_version.to_string(),
        has_update: compare_versions(&latest_version, &current_version) == Ordering::Greater,
        release_url,
        published_at: release.published_at.clone(),
        notes_summary: summary(release.body.as_deref()),
        recommended_asset: recommended_asset(&release.assets, os, arch),
    })
}

pub fn evaluate_release_json(
    body: &[u8],
    current: &str,
    os: &str,
    arch: &str,
) -> Result<UpdateCheckResult> {
    let release: GithubRelease = serde_json::from_slice(body)?;
    evaluate_release(&release, current, os, arch)
}

/// Fetch `<latest release>` over HTTPS through the cached system curl and compare.
pub fn check_for_updates(
    proxy: &ProxyConfig,
    cancel: &AtomicBool,
    current: &str,
    os: &str,
    arch: &str,
) -> Result<UpdateCheckResult> {
    let url = latest_release_url(&repository())?;
    let body = CurlClient::new(proxy.clone()).get(&url, cancel)?;
    evaluate_release_json(&body, current, os, arch)
}

/// Only GitHub release pages may be opened from the app.
pub fn validate_external_url(address: &str) -> Result<()> {
    validate_https(address)?;
    let url = url::Url::parse(address).map_err(|e| Error::Invalid(e.to_string()))?;
    let host = url
        .host_str()
        .ok_or_else(|| Error::Invalid("URL must contain a host".into()))?
        .to_ascii_lowercase();
    if host == "github.com" || host.ends_with(".github.com") {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "Only https://github.com links may be opened, got {host}"
    )))
}

pub fn open_external_url(address: &str) -> Result<()> {
    validate_external_url(address)?;
    crate::desktop::open_url(Path::new(address))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, assets: &[&str]) -> GithubRelease {
        GithubRelease {
            tag_name: tag.to_string(),
            name: Some(format!("JDeck {tag}")),
            html_url: format!("https://github.com/jdeck-app/jdeck/releases/tag/{tag}"),
            published_at: Some("2026-12-10T12:00:00Z".into()),
            body: Some("M9 i18n\nM10 Gradle\nM11 packaging".into()),
            prerelease: false,
            assets: assets
                .iter()
                .map(|name| ReleaseAsset {
                    name: (*name).to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn parses_tags_with_an_optional_prefix_and_rejects_invalid_ones() {
        assert_eq!(parse_version("v0.3.0").unwrap(), Version::new(0, 3, 0));
        assert_eq!(parse_version("0.3.0").unwrap(), Version::new(0, 3, 0));
        assert_eq!(parse_version("V1.2.3").unwrap(), Version::new(1, 2, 3));
        assert_eq!(
            parse_version(" v0.3.1-rc.1 ").unwrap().to_string(),
            "0.3.1-rc.1"
        );
        for invalid in ["", "v", "release-0.3.0", "0.3", "0.3.0.1", "latest"] {
            assert!(
                parse_version(invalid).is_err(),
                "{invalid} must be rejected"
            );
        }
    }

    #[test]
    fn semver_comparison_orders_releases_correctly() {
        let current = parse_version("0.3.0").unwrap();
        assert!(parse_version("0.3.1").unwrap() > current);
        assert_eq!(parse_version("v0.3.0").unwrap(), current);
        assert!(parse_version("0.4.0").unwrap() > current);
        assert!(current > parse_version("0.2.9").unwrap());
        assert!(parse_version("0.3.0-rc.1").unwrap() < current);
        assert!(parse_version("0.3.0-rc.2").unwrap() > parse_version("0.3.0-rc.1").unwrap());
        assert!(parse_version("0.4.0-beta.1").unwrap() > current);
        assert_eq!(
            compare_versions(
                &parse_version("0.3.0+build.9").unwrap(),
                &parse_version("0.3.0").unwrap()
            ),
            Ordering::Equal
        );
        assert_eq!(
            compare_versions(
                &parse_version("0.3.1+hotfix").unwrap(),
                &parse_version("0.3.0").unwrap()
            ),
            Ordering::Greater
        );
    }

    #[test]
    fn newer_and_equal_releases_are_reported_consistently() {
        let newer = evaluate_release(
            &release("v0.3.1", &["JDeck_0.3.1_x64-setup.exe"]),
            "0.3.0",
            "windows",
            "x86_64",
        )
        .unwrap();
        assert!(newer.has_update);
        assert_eq!(newer.current_version, "0.3.0");
        assert_eq!(newer.latest_version, "0.3.1");
        assert_eq!(
            newer.release_url,
            "https://github.com/jdeck-app/jdeck/releases/tag/v0.3.1"
        );
        assert_eq!(
            newer.notes_summary.as_deref(),
            Some("M9 i18n\nM10 Gradle\nM11 packaging")
        );
        assert_eq!(
            newer.recommended_asset.as_deref(),
            Some("JDeck_0.3.1_x64-setup.exe")
        );

        let same = evaluate_release(&release("0.3.0", &[]), "v0.3.0", "windows", "x86_64").unwrap();
        assert!(!same.has_update);
        let older = evaluate_release(&release("0.2.9", &[]), "0.3.0", "windows", "x86_64").unwrap();
        assert!(!older.has_update);
    }

    #[test]
    fn asset_matching_follows_platform_and_architecture() {
        let assets = vec![
            ReleaseAsset {
                name: "JDeck_0.3.0_x64-setup.exe".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_x64_en-US.msi".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_arm64-setup.exe".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_x64_portable.zip".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_aarch64.dmg".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_x64.dmg".into(),
            },
            ReleaseAsset {
                name: "JDeck_0.3.0_amd64.AppImage".into(),
            },
        ];
        assert_eq!(
            recommended_asset(&assets, "windows", "x86_64").as_deref(),
            Some("JDeck_0.3.0_x64-setup.exe")
        );
        assert_eq!(
            recommended_asset(&assets, "windows", "aarch64").as_deref(),
            Some("JDeck_0.3.0_arm64-setup.exe")
        );
        assert_eq!(
            recommended_asset(&assets, "macos", "aarch64").as_deref(),
            Some("JDeck_0.3.0_aarch64.dmg")
        );
        assert_eq!(
            recommended_asset(&assets, "macos", "x86_64").as_deref(),
            Some("JDeck_0.3.0_x64.dmg")
        );
        assert_eq!(
            recommended_asset(&assets, "linux", "x86_64").as_deref(),
            Some("JDeck_0.3.0_amd64.AppImage")
        );
        assert_eq!(recommended_asset(&assets, "linux", "aarch64"), None);

        let portable_only = vec![ReleaseAsset {
            name: "JDeck_0.3.0_x64_portable.zip".into(),
        }];
        assert_eq!(
            recommended_asset(&portable_only, "windows", "x86_64").as_deref(),
            Some("JDeck_0.3.0_x64_portable.zip")
        );
        let universal = vec![ReleaseAsset {
            name: "JDeck_0.3.0.dmg".into(),
        }];
        assert_eq!(
            recommended_asset(&universal, "macos", "aarch64").as_deref(),
            Some("JDeck_0.3.0.dmg")
        );
        let ambiguous = vec![
            ReleaseAsset {
                name: "JDeck_0.3.0.dmg".into(),
            },
            ReleaseAsset {
                name: "JDeck_universal.dmg".into(),
            },
        ];
        assert_eq!(recommended_asset(&ambiguous, "macos", "x86_64"), None);
        assert_eq!(recommended_asset(&[], "windows", "x86_64"), None);
    }

    #[test]
    fn release_json_is_parsed_with_optional_fields_missing() {
        let body = br#"{
            "tag_name": "v0.3.0",
            "html_url": "https://github.com/jdeck-app/jdeck/releases/tag/v0.3.0",
            "assets": [{"name": "JDeck_0.3.0_x64-setup.exe"}]
        }"#;
        let result = evaluate_release_json(body, "0.2.9", "windows", "x86_64").unwrap();
        assert!(result.has_update);
        assert_eq!(result.published_at, None);
        assert_eq!(result.notes_summary, None);
        assert_eq!(
            result.recommended_asset.as_deref(),
            Some("JDeck_0.3.0_x64-setup.exe")
        );

        let broken = br#"{"tag_name": "v0.3.0"}"#;
        assert!(evaluate_release_json(broken, "0.2.9", "windows", "x86_64").is_err());
        let not_json = b"<html>rate limited</html>";
        assert!(evaluate_release_json(not_json, "0.2.9", "windows", "x86_64").is_err());
        let bad_tag = br#"{"tag_name": "nightly", "html_url": "https://github.com/x/y/releases/tag/nightly"}"#;
        assert!(evaluate_release_json(bad_tag, "0.3.0", "windows", "x86_64").is_err());
    }

    #[test]
    fn notes_are_summarised_and_bounded() {
        assert_eq!(summary(None), None);
        assert_eq!(summary(Some("   \n ")), None);
        assert_eq!(summary(Some("  short  ")), Some("short".into()));
        let long = "x".repeat(NOTES_LIMIT + 50);
        let bounded = summary(Some(&long)).unwrap();
        assert_eq!(bounded.chars().count(), NOTES_LIMIT + 1);
        assert!(bounded.ends_with('…'));
        let unicode = "汉".repeat(NOTES_LIMIT + 10);
        let bounded = summary(Some(&unicode)).unwrap();
        assert_eq!(bounded.chars().count(), NOTES_LIMIT + 1);
    }

    #[test]
    fn external_urls_must_be_https_github_links() {
        for allowed in [
            "https://github.com/jdeck-app/jdeck/releases/tag/v0.3.0",
            "https://api.github.com/repos/jdeck-app/jdeck/releases/latest",
            "https://raw.github.com/x/y",
        ] {
            assert!(validate_external_url(allowed).is_ok(), "{allowed}");
        }
        for rejected in [
            "http://github.com/jdeck-app/jdeck",
            "https://evil.example.com/github.com",
            "https://github.com.evil.example.com/",
            "https://user:secret@github.com/x/y",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "mailto:someone@example.com",
            "not-a-url",
        ] {
            assert!(validate_external_url(rejected).is_err(), "{rejected}");
        }
    }

    #[test]
    fn release_repository_slug_is_validated_before_building_a_url() {
        assert_eq!(
            latest_release_url("jdeck-app/jdeck").unwrap(),
            "https://api.github.com/repos/jdeck-app/jdeck/releases/latest"
        );
        assert_eq!(
            latest_release_url(DEFAULT_REPOSITORY).unwrap(),
            "https://api.github.com/repos/jdeck-app/jdeck/releases/latest"
        );
        for invalid in [
            "",
            "jdeck",
            "a/b/c",
            "../jdeck",
            "owner/../repo",
            "owner/na me",
        ] {
            assert!(latest_release_url(invalid).is_err(), "{invalid}");
        }
    }
}
