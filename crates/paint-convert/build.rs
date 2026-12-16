//! Languages packed from `paint-app/lang` (as in the painting program), the `xdg` flag for
//! Linux and FreeBSD (files shared with `paint-app/src`), and the Paintsane icon on Windows.

fn pack_languages() {
    println!("cargo:rerun-if-changed=../paint-app/lang");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    for e in std::fs::read_dir("../paint-app/lang").unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "txt") {
            let code = p.file_stem().unwrap().to_string_lossy().to_string();
            let data = std::fs::read(&p).unwrap();
            std::fs::write(out.join(format!("lang_{code}.z")), miniz_oxide::deflate::compress_to_vec(&data, 10)).unwrap();
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(xdg)");
    pack_languages();
    if matches!(std::env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("linux" | "freebsd")) {
        println!("cargo:rustc-cfg=xdg");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rerun-if-changed=../../assets/paintsane.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/paintsane.ico");
        res.set("ProductName", "Paintsane Convert");
        res.set("FileDescription", "Paintsane Convert — batch converter (modified GrazySAI-Convert)");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded: {e}");
        }
    }
}
