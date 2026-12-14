//! Isolation tests for the JVM radar. They only signal processes created by
//! this test binary and only write to a temporary JDECK_HOME.

#[cfg(target_os = "windows")]
use jdeck_core::platform;
use jdeck_core::{config::ConfigStore, jvm};
#[cfg(target_os = "windows")]
use std::path::Path;

#[test]
fn a_controlled_non_java_process_is_never_signalled() {
    #[cfg(target_os = "windows")]
    let mut child = {
        let mut command = platform::java_command(Path::new("cmd.exe"));
        command
            .args(["/c", "ping -n 30 127.0.0.1 >nul"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        command.spawn().unwrap()
    };
    #[cfg(not(target_os = "windows"))]
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();

    let pid = child.id();
    let outcome = jvm::terminate_jvm_process(pid, false);
    assert!(
        outcome.is_err(),
        "a non-JVM PID must be rejected before any signal is sent"
    );
    assert!(
        child.try_wait().unwrap().is_none(),
        "the controlled process must still be alive after a rejected request"
    );
    // Cleanup targets only the child this test spawned.
    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn dumps_are_written_under_an_isolated_home() {
    let temp = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(temp.path().to_path_buf());
    let path = jvm::save_thread_dump(&store, 4242, "\"main\" #31 daemon prio=5").unwrap();
    assert_eq!(path.parent().unwrap(), temp.path().join("dumps"));
    assert!(path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("threaddump-4242-"));
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "\"main\" #31 daemon prio=5"
    );
    assert!(jvm::save_thread_dump(&store, 4242, "").is_err());
    assert!(jvm::save_thread_dump(&store, 0, "nonempty").is_err());
}
