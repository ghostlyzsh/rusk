use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/runtime.c");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    Command::new("clang")
        .args(&["-O2", "-emit-llvm", "-c", "src/runtime.c", "-o", &format!("{}/runtime.bc", out_dir)])
        .status()
        .expect("Failed to run clang");
}