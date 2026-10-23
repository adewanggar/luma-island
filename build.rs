fn main() {
    println!("cargo:rerun-if-changed=assets/luma.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/luma.ico")
            .set("ProductName", "Luma")
            .set("FileDescription", "Luma — native desktop companion")
            .set("CompanyName", "Luma Desktop")
            .set("OriginalFilename", "Luma.exe")
            .compile()
            .expect("compile Luma icon and version resources");
    }
}
