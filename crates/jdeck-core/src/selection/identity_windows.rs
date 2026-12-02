//! Minimal kernel32 binding avoids bringing the manager's Windows crates into the shim.
use std::{ffi::c_void, fs::File, io, os::windows::io::AsRawHandle, path::Path};

#[repr(C)]
#[derive(Default)]
struct FileInformation {
    attributes: u32,
    creation_time: [u32; 2],
    access_time: [u32; 2],
    write_time: [u32; 2],
    volume_serial: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetFileInformationByHandle(handle: *mut c_void, information: *mut FileInformation) -> i32;
}

fn identity(path: &Path) -> io::Result<(u32, u32, u32)> {
    let file = File::open(path)?;
    let mut information = FileInformation::default();
    // Matches BY_HANDLE_FILE_INFORMATION (52 bytes), with a valid owned File handle.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut information) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((
        information.volume_serial,
        information.index_high,
        information.index_low,
    ))
}

pub fn same_file(a: &Path, b: &Path) -> io::Result<bool> {
    Ok(identity(a)? == identity(b)?)
}
