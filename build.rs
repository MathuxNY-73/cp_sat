fn main() {
    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=src/cp-sat-wrapper.h");
    println!("cargo:rerun-if-changed=src/cp-sat-wrapper.cc");
    println!("cargo:rerun-if-changed=src/cp_model.proto");
    println!("cargo:rerun-if-changed=src/sat_parameters.proto");
    println!("cargo:rerun-if-env-changed=ORTOOLS_PREFIX");
    println!("cargo:rerun-if-env-changed=PROTOC");

    prost_build::compile_protos(
        &["src/cp_model.proto", "src/sat_parameters.proto"],
        &["src/"],
    )
    .unwrap();

    if std::env::var("DOCS_RS").is_err() {
        let ortools_prefix = std::env::var("ORTOOLS_PREFIX")
            .ok()
            .unwrap_or_else(|| "/Users/antoinepouillaude/Downloads/or-tools-9.11".into());
        cxx_build::bridge("src/ffi.rs")
            .cpp(true)
            .std("c++20")
            .file("src/cp-sat-wrapper.cc")
            .include(format!("{ortools_prefix}/include"))
            .compile("cp_sat_wrapper");

        println!("cargo:rustc-link-lib=static=protobuf");
        println!("cargo:rustc-link-lib=dylib=ortools");
        println!("cargo:rustc-link-search=native={ortools_prefix}/lib");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{ortools_prefix}/lib");
    }
}
