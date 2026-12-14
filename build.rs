fn main() {
    println!("cargo:rerun-if-changed=mixedsounds.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winres::WindowsResource::new()
            .set_icon("mixedsounds.ico")
            .compile()
            .expect("failed to embed mixedsounds.ico into the Windows executable");
    }
}
