fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/icon.ico")
            .set("ProductName", "ExifRinse")
            .set("FileDescription", "ExifRinse")
            .set("LegalCopyright", "© 2026 Miguel Milán Isaac (apayuscs)")
            .set("CompanyName", "Miguel Milán Isaac (apayuscs)");
        resource.compile().expect("the icon could not be embedded");
    }
}
