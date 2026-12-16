use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=rustify.ico");
    println!("cargo:rerun-if-changed=rustify.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = out.join(if msvc { "icon.res" } else { "icon.o" });
    let status = if msvc {
        let mut rc = Command::new("rc.exe");
        rc.arg("/nologo")
            .arg("/fo")
            .arg(&resource)
            .arg("rustify.rc")
            .status()
            .or_else(|_| {
                Command::new("llvm-rc.exe")
                    .arg("/fo")
                    .arg(&resource)
                    .arg("rustify.rc")
                    .status()
            })
    } else {
        Command::new(env::var_os("WINDRES").unwrap_or_else(|| "windres".into()))
            .args(["-J", "rc", "-O", "coff", "-i", "rustify.rc", "-o"])
            .arg(&resource)
            .status()
    };
    assert!(status
        .expect("Install Windows SDK rc.exe or LLVM/MinGW resource tools")
        .success());
    println!("cargo:rustc-link-arg-bin=rustify={}", resource.display());
}
