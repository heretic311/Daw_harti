use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let task = env::args().nth(1).unwrap_or_else(|| "help".to_string());
    match task.as_str() {
        "build-ffi" => match build_ffi() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("xtask error: {err}");
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("Usage: cargo run -p xtask -- build-ffi");
            ExitCode::SUCCESS
        }
    }
}

fn build_ffi() -> Result<(), String> {
    let status = Command::new("cargo")
        .args(["build", "--release", "-p", "daw-ffi"])
        .status()
        .map_err(|e| format!("failed to run cargo: {e}"))?;
    if !status.success() {
        return Err("cargo build -p daw-ffi failed".to_string());
    }

    let lib_name = if cfg!(target_os = "windows") {
        "daw_ffi.dll"
    } else if cfg!(target_os = "macos") {
        "libdaw_ffi.dylib"
    } else {
        "libdaw_ffi.so"
    };

    let src = PathBuf::from("target").join("release").join(lib_name);
    let dst_dir = Path::new("ui-avalonia").join("libs");
    fs::create_dir_all(&dst_dir).map_err(|e| format!("mkdir failed: {e}"))?;
    let dst = dst_dir.join(lib_name);
    fs::copy(&src, &dst).map_err(|e| format!("copy {:?} -> {:?} failed: {e}", src, dst))?;
    println!("Copied {:?} -> {:?}", src, dst);
    Ok(())
}
