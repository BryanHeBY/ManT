//! Target-specific linker configuration for the `mant` binary.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("wasi") {
        // Reserve an 8 MiB shadow stack for standalone `mant.wasm` binaries
        // regardless of caller `.cargo/config.toml` or `RUSTFLAGS` (`wasm-ld`
        // defaults to 1 MiB, which is too small for deeply nested manuals).
        println!("cargo::rustc-link-arg-bins=-z");
        println!("cargo::rustc-link-arg-bins=stack-size=8388608");
    }
}
