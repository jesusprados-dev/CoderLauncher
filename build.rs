//! Mete el icono y los datos de versión dentro del `.exe`.

fn main() {
    println!("cargo:rerun-if-changed=recursos/icono.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("recursos/icono.ico")
            .set("ProductName", "CoderLauncher")
            .set("FileDescription", "CoderLauncher")
            .compile()
            .expect("no se ha podido incrustar el icono");
    }
}
