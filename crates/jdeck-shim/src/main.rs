use jdeck_core::{selection, Error, Result};
use std::{
    env,
    process::{Command, Stdio},
};

fn run() -> Result<i32> {
    let mut arguments = env::args_os();
    let argv0 = arguments
        .next()
        .ok_or_else(|| Error::Invalid("Missing argv[0]".into()))?;
    let tool = selection::tool_from_argv0(&argv0)?;
    let executable = env::current_exe()?;
    let home = selection::config_home(&executable)?;
    let config = selection::load_config(&home)?;
    let environment = env::var_os("JDECK_JAVA_VERSION");
    let selected = selection::resolve(&config, &env::current_dir()?, environment.as_deref())?;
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

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("JDeck: {error}");
            std::process::exit(127);
        }
    }
}
