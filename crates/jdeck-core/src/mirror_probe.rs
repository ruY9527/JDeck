//! User-triggered, read-only mirror latency probe.
//!
//! Uses the system `curl` executable with strict HTTPS and short timeouts.
//! Never runs on a background timer and never modifies user mirror settings.

use crate::desktop::curl_executable;
use crate::maven::MirrorPreset;
use crate::model::ProxyConfig;
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MirrorProbeResult {
    pub preset: MirrorPreset,
    pub url: String,
    pub reachable: bool,
    pub latency_ms: Option<u64>,
    pub status_code: Option<u16>,
    pub error: Option<String>,
}

const PROBE_TARGETS: [(MirrorPreset, &str); 4] = [
    (
        MirrorPreset::Aliyun,
        "https://maven.aliyun.com/repository/public/",
    ),
    (
        MirrorPreset::Tencent,
        "https://mirrors.cloud.tencent.com/nexus/repository/maven-public/",
    ),
    (
        MirrorPreset::Huawei,
        "https://repo.huaweicloud.com/repository/maven/",
    ),
    (
        MirrorPreset::Official,
        "https://repo.maven.apache.org/maven2/",
    ),
];

pub fn probe_preset(preset: MirrorPreset, url: &str, proxy: &ProxyConfig) -> MirrorProbeResult {
    let curl = curl_executable();
    let started = Instant::now();
    let mut cmd = Command::new(curl);
    cmd.args([
        "--silent",
        "--show-error",
        "--head",
        "--location",
        "--proto",
        "=https",
        "--max-time",
        "4",
        "--output",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "--write-out",
        "%{http_code}",
        url,
    ])
    .stdin(Stdio::null())
    .stderr(Stdio::piped())
    .stdout(Stdio::piped());
    if proxy.enabled && !proxy.url.trim().is_empty() {
        cmd.args(["--proxy", proxy.url.trim()]);
    }
    match cmd.output() {
        Ok(output) => {
            let elapsed = started.elapsed().as_millis() as u64;
            let code_text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let status_code = code_text.parse::<u16>().ok().filter(|c| *c > 0);
            let reachable = output.status.success()
                && status_code.is_some_and(|code| (200..500).contains(&code));
            let error = if reachable {
                None
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                Some(if stderr.is_empty() {
                    format!("HTTP {}", code_text)
                } else {
                    stderr
                })
            };
            MirrorProbeResult {
                preset,
                url: url.into(),
                reachable,
                latency_ms: if reachable { Some(elapsed) } else { None },
                status_code,
                error,
            }
        }
        Err(error) => MirrorProbeResult {
            preset,
            url: url.into(),
            reachable: false,
            latency_ms: None,
            status_code: None,
            error: Some(error.to_string()),
        },
    }
}

/// Probe all curated mirror presets sequentially and sort reachable ones fastest-first.
pub fn bench_mirrors(proxy: &ProxyConfig) -> Vec<MirrorProbeResult> {
    let mut results: Vec<MirrorProbeResult> = PROBE_TARGETS
        .iter()
        .map(|(preset, url)| probe_preset(*preset, url, proxy))
        .collect();
    results.sort_by_key(|item| (!item.reachable, item.latency_ms.unwrap_or(u64::MAX)));
    results
}

/// Probe HTTPS connectivity through the configured proxy (or directly if disabled).
pub fn test_proxy(proxy: &ProxyConfig) -> MirrorProbeResult {
    probe_preset(
        MirrorPreset::Official,
        "https://repo.maven.apache.org/maven2/",
        proxy,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_targets_are_https_only() {
        for (_preset, url) in PROBE_TARGETS {
            assert!(url.starts_with("https://"), "non-HTTPS target: {url}");
        }
        assert_eq!(PROBE_TARGETS.len(), 4);
    }
}
