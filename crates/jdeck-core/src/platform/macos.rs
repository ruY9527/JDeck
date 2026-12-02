use std::path::PathBuf;

pub fn canonical_jdk_home(home: &std::path::Path) -> std::io::Result<PathBuf> {
    // Homebrew's opt/openjdk/bin/java points into libexec/openjdk.jdk/Contents/Home.
    // Resolve the binary too, so JAVA_HOME is the actual bundle Home directory.
    let executable = home.join("bin/java").canonicalize()?;
    if let Some(actual) = executable.parent().and_then(|bin| bin.parent()) {
        if actual.join("release").is_file() && actual.join("bin/javac").is_file() {
            return actual.canonicalize();
        }
    }
    home.canonicalize()
}

pub fn scan_roots() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from("/Library/Java/JavaVirtualMachines")];
    if let Some(home) = dirs::home_dir() {
        roots.extend([
            home.join("Library/Java/JavaVirtualMachines"),
            home.join(".sdkman/candidates/java"),
            home.join(".jdks"),
        ]);
    }
    for base in ["/opt/homebrew/opt", "/usr/local/opt"] {
        if let Ok(entries) = std::fs::read_dir(base) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().starts_with("openjdk") {
                    roots.push(entry.path());
                }
            }
        }
    }
    roots
}
