use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=icon.ico");
    println!("cargo::rerun-if-changed=icon.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();
    let (mut compiler, resource) = if target.ends_with("-msvc") {
        let file = out.join("icon.res");
        let mut rc = find_msvc_tools::find(&target, "rc.exe").unwrap_or_else(|| Command::new("rc.exe"));
        rc.args(["/nologo", "/fo"]).arg(&file).arg("icon.rc");
        (rc, file)
    } else {
        // MinGW links a COFF object, including when packaging from Linux.
        let file = out.join("icon.o");
        let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
        let mut rc = Command::new(if cfg!(windows) {
            "windres".into()
        } else {
            format!("{arch}-w64-mingw32-windres")
        });
        rc.args(["-O", "coff", "icon.rc"]).arg(&file);
        (rc, file)
    };
    let result = compiler.status();
    assert!(
        result.is_ok_and(|status| status.success()),
        "cannot compile icon.rc with {compiler:?}. Check icon.ico and install the Windows SDK or MinGW for {target}"
    );
    println!("cargo::rustc-link-arg-bin=telescope_app={}", resource.display());
}
