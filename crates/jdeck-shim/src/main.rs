use jdeck_core::{model::Config, selection, Error, Result};
use std::{
    env,
    ffi::OsString,
    process::{Command, Stdio},
};

fn run_java(tool: &str, arguments: impl Iterator<Item = OsString>, config: &Config) -> Result<i32> {
    let selected = selection::resolve(
        config,
        &env::current_dir()?,
        env::var_os("JDECK_JAVA_VERSION").as_deref(),
    )?;
    let target = selected
        .jdk
        .path
        .join("bin")
        .join(format!("{tool}{}", env::consts::EXE_SUFFIX));
    if !target.is_file() {
        return Err(Error::Invalid(format!(
            "JDK '{}' does not provide {tool}: {}",
            selected.jdk.id,
            target.display()
        )));
    }
    let executable = env::current_exe()?;
    if selection::same_executable(&target, &executable)? {
        return Err(Error::Invalid(
            "Refusing to recursively invoke the shim as its own JDK".into(),
        ));
    }
    let mut command = Command::new(&target);
    command
        .args(arguments)
        .env("JAVA_HOME", &selected.jdk.path)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    finish(command)
}

/// Resolve Maven with `JDECK_MAVEN_VERSION` > project binding > active Maven,
/// inject `M2_HOME`/`MAVEN_HOME` plus the resolved `JAVA_HOME`, and forward
/// arguments, standard streams and exit code unchanged.
fn run_maven(arguments: impl Iterator<Item = OsString>, config: &Config) -> Result<i32> {
    let cwd = env::current_dir()?;
    let maven =
        selection::resolve_maven(config, &cwd, env::var_os("JDECK_MAVEN_VERSION").as_deref())?;
    let java = selection::resolve(config, &cwd, env::var_os("JDECK_JAVA_VERSION").as_deref())?;
    let home = &maven.path;
    #[cfg(target_os = "windows")]
    let script = home.join("bin").join("mvn.cmd");
    #[cfg(not(target_os = "windows"))]
    let script = home.join("bin").join("mvn");
    if !script.is_file() {
        return Err(Error::Invalid(format!(
            "Maven '{}' does not provide a launcher: {}",
            maven.id,
            script.display()
        )));
    }
    // On Windows the standard library recognises `.cmd` targets and applies
    // cmd.exe-safe escaping itself. Wrapping the script in an explicit
    // `cmd.exe /C` would bypass that escaping, so `&`, `|` or `^` inside a
    // Maven argument (e.g. `-Dq=a&b`) would be executed as shell syntax.
    let mut command = Command::new(&script);
    command
        .args(arguments)
        .env("M2_HOME", home)
        .env("MAVEN_HOME", home)
        .env("JAVA_HOME", &java.jdk.path)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    finish(command)
}

/// Resolve Gradle with `JDECK_GRADLE_VERSION` > project binding > active Gradle,
/// inject `GRADLE_HOME` plus the resolved `JAVA_HOME`, and forward arguments,
/// standard streams and exit code unchanged.
fn run_gradle(arguments: impl Iterator<Item = OsString>, config: &Config) -> Result<i32> {
    let cwd = env::current_dir()?;
    let gradle =
        selection::resolve_gradle(config, &cwd, env::var_os("JDECK_GRADLE_VERSION").as_deref())?;
    let java = selection::resolve(config, &cwd, env::var_os("JDECK_JAVA_VERSION").as_deref())?;
    let home = &gradle.path;
    #[cfg(target_os = "windows")]
    let script = home.join("bin").join("gradle.bat");
    #[cfg(not(target_os = "windows"))]
    let script = home.join("bin").join("gradle");
    if !script.is_file() {
        return Err(Error::Invalid(format!(
            "Gradle '{}' does not provide a launcher: {}",
            gradle.id,
            script.display()
        )));
    }
    let mut command = Command::new(&script);
    command
        .args(arguments)
        .env("GRADLE_HOME", home)
        .env("JAVA_HOME", &java.jdk.path)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    finish(command)
}

fn finish(mut command: Command) -> Result<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec().into())
    }
    #[cfg(not(unix))]
    {
        Ok(command.status()?.code().unwrap_or(1))
    }
}

fn run() -> Result<i32> {
    let mut arguments = env::args_os();
    let argv0 = arguments
        .next()
        .ok_or_else(|| Error::Invalid("Missing argv[0]".into()))?;
    let tool = selection::tool_from_argv0(&argv0)?;
    let executable = env::current_exe()?;
    let home = selection::config_home(&executable)?;
    let config = selection::load_config(&home)?;
    if tool == "mvn" {
        run_maven(arguments, &config)
    } else if tool == "gradle" {
        run_gradle(arguments, &config)
    } else {
        run_java(tool, arguments, &config)
    }
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("JDeck: {error}");
            std::process::exit(127);
        }
    }
}
