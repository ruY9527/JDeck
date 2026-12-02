use std::{env, ffi::OsStr, io::{self, Read, Write}};

fn bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(target_os = "windows")]
    { use std::os::windows::ffi::OsStrExt; value.encode_wide().flat_map(u16::to_le_bytes).collect() }
    #[cfg(unix)]
    { use std::os::unix::ffi::OsStrExt; value.as_bytes().to_vec() }
}
fn field(output: &mut impl Write, value: &[u8]) {
    output.write_all(&(value.len() as u32).to_le_bytes()).unwrap();
    output.write_all(value).unwrap();
}
fn main() {
    let mut stdin = Vec::new();
    io::stdin().read_to_end(&mut stdin).unwrap();
    let mut stdout = io::stdout().lock();
    field(&mut stdout, &bytes(&env::var_os("JAVA_HOME").unwrap()));
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    stdout.write_all(&(arguments.len() as u32).to_le_bytes()).unwrap();
    for argument in arguments { field(&mut stdout, &bytes(&argument)); }
    field(&mut stdout, &stdin);
    stdout.flush().unwrap();
    eprintln!("fixture-stderr");
    std::process::exit(env::var("JDECK_TEST_EXIT").unwrap_or_else(|_| "0".into()).parse().unwrap());
}
