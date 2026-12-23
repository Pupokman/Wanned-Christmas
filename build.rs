fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/star.ico");
    let out = std::env::var("OUT_DIR").unwrap();
    let ok = if std::env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu" {
        std::process::Command::new("x86_64-w64-mingw32-windres")
            .args([
                "--preprocessor=x86_64-w64-mingw32-gcc",
                "--preprocessor-arg=-E",
                "--preprocessor-arg=-xc",
                "--preprocessor-arg=-DRC_INVOKED",
                "app.rc",
                "-O",
                "coff",
                "-o",
                &format!("{out}/art.o"),
            ])
            .status()
            .map(|v| v.success())
            .unwrap_or(false)
    } else {
        std::process::Command::new("rc.exe")
            .args(["/nologo", &format!("/fo{out}/art.res"), "app.rc"])
            .status()
            .map(|v| v.success())
            .unwrap_or(false)
    };
    if ok {
        println!(
            "cargo:rustc-link-arg={out}/art.{}",
            if std::env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu" {
                "o"
            } else {
                "res"
            }
        );
    } else {
        println!("cargo:warning=Resource compiler unavailable, using fallback icon");
    }
}
