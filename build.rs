fn main() {
    println!("cargo:rerun-if-changed=icon/pelican.ico");

    if std::env::var_os("CARGO_CFG_TARGET_OS").as_deref() == Some(std::ffi::OsStr::new("windows")) {
        let mut res = winres::WindowsResource::new();
        res.set_icon("icon/pelican.ico");
        if let Err(err) = res.compile() {
            eprintln!("cargo:warning=Failed to compile Windows icon resource: {err}");
        }
    }
}