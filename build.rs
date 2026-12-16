fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-arg=/STACK:8388608");
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo");
        let res = format!("{out_dir}/app.res");
        let status = std::process::Command::new(rc_exe())
            .args(["/nologo", "/fo", &res, "resources/app.rc"])
            .status()
            .expect("failed to run rc.exe");
        assert!(
            status.success(),
            "rc.exe failed to compile resources/app.rc"
        );
        println!("cargo:rustc-link-arg-bins={res}");
        println!("cargo:rerun-if-changed=resources/app.rc");
        println!("cargo:rerun-if-changed=resources/icon.ico");
    }
}

#[cfg(target_os = "windows")]
fn rc_exe() -> std::path::PathBuf {
    let kits_bin = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut newest: Option<std::path::PathBuf> = None;
    if let Ok(entries) = std::fs::read_dir(kits_bin) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("x64").join("rc.exe");
            if candidate.is_file() && newest.as_ref().is_none_or(|n| candidate > *n) {
                newest = Some(candidate);
            }
        }
    }
    newest.unwrap_or_else(|| std::path::PathBuf::from("rc.exe"))
}
