// Icon, manifest and version info for every exe. The version comes from Cargo.toml.
fn main() {
    println!("cargo:rerun-if-changed=assets/logo/logo.ico");
    println!("cargo:rerun-if-changed=petualangan-si-jenius.manifest");
    winresource::WindowsResource::new()
        .set_icon("assets/logo/logo.ico")
        .set_manifest_file("petualangan-si-jenius.manifest")
        .set("FileDescription", "Petualangan Si Jenius")
        .set("ProductName", "Petualangan Si Jenius")
        .compile()
        .expect("rc.exe");
}
