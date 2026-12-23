use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .allowlist_function("curl_.*")
        .allowlist_type("CURL.*")
        .allowlist_var("CURL.*")
        .prepend_enum_name(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    let library = pkg_config::Config::new()
        .probe("libcurl")
        .unwrap_or_else(|err| panic!("libcurl not found via pkg-config: {err}"));

    for path in library.include_paths {
        builder = builder.clang_arg(format!("-I{}", path.display()));
    }

    let bindings = builder.generate().expect("unable to generate bindings");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    bindings
        .write_to_file(out.join("bindings.rs"))
        .expect("unable to write bindings");
}
