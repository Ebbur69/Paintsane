//! Windows: таблица экспорта программы. Драйверы NVIDIA (Optimus) и AMD (PowerXpress) ищут в ней
//! `NvOptimusEnablement` и `AmdPowerXpressRequestHighPerformance` и тогда запускают программу
//! на дискретной видеокарте (на ноутбуках с двумя картами иначе выбирается встроенная).
//! Rust сам из исполняемого файла ничего не экспортирует — нужен `.def`-файл для компоновщика.
//!
//! Linux и FreeBSD: признак `xdg` — рабочий стол X11 / Wayland с правилами freedesktop (перо
//! XInput 2, корзина, системные окна выбора файла).

/// Each `lang/<code>.txt` packed with deflate into OUT_DIR: the program carries about a quarter
/// of the text and unpacks only the language in use.
fn pack_languages() {
    println!("cargo:rerun-if-changed=lang");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    for e in std::fs::read_dir("lang").unwrap().flatten() {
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
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // the Paintsane icon on the .exe (Explorer, taskbar, desktop shortcut)
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rerun-if-changed=../../assets/paintsane.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/paintsane.ico");
        res.set("ProductName", "Paintsane");
        res.set("FileDescription", "Paintsane — a modified GrazySAI");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded: {e}");
        }
    }
    let def = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("exports.def");
    std::fs::write(&def, "EXPORTS\n    NvOptimusEnablement DATA\n    AmdPowerXpressRequestHighPerformance DATA\n").unwrap();
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEF:{}", def.display());
    } else {
        // MinGW (ld и lld) принимают .def как обычный входной файл
        println!("cargo:rustc-link-arg-bins={}", def.display());
    }
}
