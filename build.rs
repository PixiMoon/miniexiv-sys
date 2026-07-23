use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    if std::env::var("DOCS_RS").is_ok() {
        
        return;
    }
    let lib = pkg_config::Config::new()
        .probe("miniexiv")
        .expect("miniexiv not found via pkg-config");


    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .generate_comments(true)
        .clang_arg("-fretain-comments-from-system-headers");


    for include_path in &lib.include_paths {
        builder = builder.clang_arg(
            format!("-I{}", include_path.display())
        );
    }


    let bindings = builder
        .generate()
        .expect("Unable to generate bindings");


    let out_path = PathBuf::from(
        env::var("OUT_DIR").unwrap()
    );


    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings");
}