//! System curl provides native TLS without adding a second TLS runtime to the app.
use crate::{model::ProxyConfig, Error, Result};
use std::{
    fs,
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub struct CurlClient {
    proxy: ProxyConfig,
}
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
pub fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(Error::Cancelled)
    } else {
        Ok(())
    }
}
pub fn validate_https(address: &str) -> Result<()> {
    let url = url::Url::parse(address).map_err(|e| Error::Invalid(e.to_string()))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(Error::Invalid(
            "Only HTTPS download URLs without credentials are allowed".into(),
        ));
    }
    Ok(())
}
impl CurlClient {
    pub fn new(proxy: ProxyConfig) -> Self {
        Self { proxy }
    }
    fn command(&self, address: &str) -> Result<Command> {
        validate_https(address)?;
        let mut command = crate::platform::java_command(&crate::desktop::curl_executable());
        command.args([
            "-q",
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "15",
            "--proxy",
        ]);
        command.arg(if self.proxy.enabled {
            &self.proxy.url
        } else {
            ""
        });
        if self.proxy.enabled {
            command.args(["--noproxy", ""]);
        }
        command.arg(address);
        Ok(command)
    }
    pub fn get(&self, address: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
        let mut command = self.command(address)?;
        command.args(["--max-time", "60", "--max-filesize", "8388608"]);
        capture(
            &mut command,
            cancel,
            Duration::from_secs(65),
            8 * 1024 * 1024,
        )
    }
    pub fn download(
        &self,
        address: &str,
        destination: &Path,
        cancel: &AtomicBool,
        mut progress: impl FnMut(u64, Option<u64>, f64),
    ) -> Result<()> {
        check_cancel(cancel)?;
        let headers = tempfile::NamedTempFile::new()?;
        let error = tempfile::tempfile()?;
        let mut command = self.command(address)?;
        command
            .args([
                "--max-filesize",
                "8589934592",
                "--speed-limit",
                "1",
                "--speed-time",
                "60",
                "--output",
            ])
            .arg(destination)
            .arg("--dump-header")
            .arg(headers.path());
        let mut child = ChildGuard(
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(error.try_clone()?)
                .spawn()?,
        );
        let started = Instant::now();
        loop {
            check_cancel(cancel)?;
            let bytes = fs::metadata(destination).map(|m| m.len()).unwrap_or(0);
            let total = fs::read_to_string(headers.path())
                .ok()
                .and_then(|s| content_length(&s));
            progress(
                bytes,
                total,
                bytes as f64 / started.elapsed().as_secs_f64().max(0.001),
            );
            if bytes > 8 * 1024 * 1024 * 1024 {
                return Err(Error::Invalid("Download exceeds 8 GiB limit".into()));
            }
            if let Some(status) = child.0.try_wait()? {
                if !status.success() {
                    return Err(process_error(error, "HTTPS download failed"));
                }
                if total.is_some_and(|n| n != bytes) {
                    return Err(Error::Invalid(
                        "Incomplete download (Content-Length mismatch)".into(),
                    ));
                }
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
pub fn capture(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
    max_bytes: u64,
) -> Result<Vec<u8>> {
    capture_checked(command, cancel, timeout, max_bytes, || Ok(()))
}
pub(crate) fn capture_checked(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
    max_bytes: u64,
    mut check: impl FnMut() -> Result<()>,
) -> Result<Vec<u8>> {
    use std::io::{Seek, SeekFrom};
    check_cancel(cancel)?;
    let mut output = tempfile::tempfile()?;
    let error = tempfile::tempfile()?;
    let mut child = ChildGuard(
        command
            .stdin(Stdio::null())
            .stdout(output.try_clone()?)
            .stderr(error.try_clone()?)
            .spawn()?,
    );
    let start = Instant::now();
    loop {
        check_cancel(cancel)?;
        check()?;
        if start.elapsed() > timeout
            || output.metadata()?.len() > max_bytes
            || error.metadata()?.len() > max_bytes
        {
            return Err(Error::Invalid(
                "Native operation exceeded its time or output limit".into(),
            ));
        }
        if let Some(status) = child.0.try_wait()? {
            if !status.success() {
                return Err(process_error(error, "Native operation failed"));
            }
            output.seek(SeekFrom::Start(0))?;
            let mut bytes = vec![];
            output.take(max_bytes + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > max_bytes {
                return Err(Error::Invalid("Native output exceeds limit".into()));
            }
            return Ok(bytes);
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}
fn process_error(mut file: fs::File, context: &str) -> Error {
    use std::io::Seek;
    let _ = file.rewind();
    let mut bytes = vec![];
    let _ = file.take(16384).read_to_end(&mut bytes);
    Error::Invalid(format!(
        "{context}: {}",
        String::from_utf8_lossy(&bytes).trim()
    ))
}
fn content_length(headers: &str) -> Option<u64> {
    let mut length = None;
    for line in headers.lines() {
        if line.starts_with("HTTP/") {
            length = None;
        } else if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().ok();
            }
        }
    }
    length
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_capture_fixture() {
        if std::env::var_os("JDECK_CAPTURE_FIXTURE").is_some() {
            println!("A native child process is running");
            std::thread::sleep(Duration::from_secs(10));
        }
    }
    #[test]
    fn cancellation_stops_a_running_native_process() {
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let trigger = cancel.clone();
        let worker = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            trigger.store(true, Ordering::Relaxed);
        });
        let mut command = crate::platform::java_command(&std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "transport::tests::native_capture_fixture",
                "--nocapture",
            ])
            .env("JDECK_CAPTURE_FIXTURE", "1");
        let start = Instant::now();
        assert!(matches!(
            capture(&mut command, &cancel, Duration::from_secs(20), 1024 * 1024),
            Err(Error::Cancelled)
        ));
        worker.join().unwrap();
        assert!(start.elapsed() < Duration::from_secs(5));
    }
    #[test]
    fn validates_transport_and_redirect_length() {
        assert!(validate_https("https://api.foojay.io/disco/v3.0/packages").is_ok());
        for url in [
            "http://example.com",
            "file:///etc/passwd",
            "https://user:secret@example.com",
        ] {
            assert!(validate_https(url).is_err());
        }
        assert_eq!(content_length("HTTP/1.1 302 Found\r\nContent-Length: 4\r\n\r\nHTTP/2 200\r\ncontent-length: 123\r\n"), Some(123));
        assert_eq!(
            content_length("HTTP/1.1 302\nContent-Length: 4\nHTTP/2 200\n"),
            None
        );
        assert!(matches!(
            check_cancel(&AtomicBool::new(true)),
            Err(Error::Cancelled)
        ));
    }
}
