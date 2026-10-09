use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to look for shared libraries in the specified directory
    //println!("cargo:rustc-link-search=/path/to/lib");

    // Tell cargo to tell rustc to link the system bzip2
    // shared library.
    //println!("cargo:rustc-link-lib=bz2");

    // Tell cargo to invalidate the built crate whenever the wrapper changes
    println!("cargo:rerun-if-changed=c_include/torcs/tgf.h");

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.

    #[cfg(not(feature = "speeddreams"))]
    {
        let torcs_bindings = bindgen::Builder::default()
            // The input header we would like to generate
            // bindings for.
            .clang_arg("-x")
            .clang_arg("c++")
            //.clang_arg("--language=c++")
            .clang_arg("-Ic_include/torcs")
            //.clang_arg("-I/usr/include/c++/16/cstring")
        //    .clang_arg("-std=c17");
        //
        ;
        let torcs_bindings = torcs_bindings
            .header("c_include/torcs/robot.h")
            .header("c_include/torcs/raceman.h")
            .header("c_include/torcs/tgf.h")
            .header("c_include/torcs/car.h")
            //.blocklist_file(".*/c_include/torcs/car.h")
            //.allowlist_file(".*/c_include/torcs/robot.h")
            //.allowlist_file(".*/c_include/torcs/raceman.h")
            //.allowlist_file(".*/c_include/torcs/tgf.h");
            ;
        let torcs_bindings = torcs_bindings
            .opaque_type("std::*")
            // Tell cargo to invalidate the built crate whenever any of the
            // included header files changed.
            .parse_callbacks(Box::new(bindgen::CargoCallbacks))
            // Finish the builder and generate the bindings.
            .generate()
            // Unwrap the Result and panic on failure.
            .expect("Unable to generate bindings");

        // Write the bindings to the $OUT_DIR/bindings.rs file.
        let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
        torcs_bindings
            .write_to_file(out_path.join("ffi_torcs.rs"))
            .expect("Couldn't write bindings!");
    }

    #[cfg(feature = "speeddreams")]
    {
        let sd_bindings = bindgen::Builder::default()
            // The input header we would like to generate
            // bindings for.
            //.clang_args(llvm_clang_args)
            .clang_arg("-x")
            .clang_arg("c++")
            .clang_arg("-Ic_include/speeddreams")
            .clang_arg("-Ic_include/speeddreams/tmath")
            .clang_arg("-stdlib=libc++")
            //.clang_arg("-I/usr/include")
            //.clang_arg("-I/usr/lib/clang/15.0.5/include")
            .clang_arg("-DTGF_API=")
            .clang_arg("-DTRACE_LEVEL=0")
            .header("c_include/speeddreams/modinfo.h")
            .header("c_include/speeddreams/robot.h")
            .allowlist_file("c_include/speeddreams/modinfo.h")
            .allowlist_file("c_include/speeddreams/robot.h")
            .allowlist_file("c_include/speeddreams/tgf.h")
            //.allowlist_file("c_include/speeddreams/modinfo.h")
            //.allowlist_file("c_include/speeddreams/robot.h")
            .opaque_type("std::.*")
            // Tell cargo to invalidate the built crate whenever any of the
            // included header files changed.
            .parse_callbacks(Box::new(bindgen::CargoCallbacks))
            // Finish the builder and generate the bindings.
            .generate()
            // Unwrap the Result and panic on failure.
            .expect("Unable to generate bindings");

        // Write the bindings to the $OUT_DIR/bindings.rs file.
        let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
        sd_bindings
            .write_to_file(out_path.join("ffi_speeddreams.rs"))
            .expect("Couldn't write bindings!");
    }
}
