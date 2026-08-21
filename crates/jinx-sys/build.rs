use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../extern/Jinx/Source");
    println!("cargo:rerun-if-changed=wrapper/jinx_ffi.h");
    println!("cargo:rerun-if-changed=wrapper/jinx_ffi.cpp");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();
    let jinx_dir = workspace_root.join("extern").join("Jinx").join("Source");
    let ffi_source = manifest_dir.join("wrapper").join("jinx_ffi.cpp");

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .flag_if_supported("-std=c++17")
        .warnings(false)
        .include(&jinx_dir)
        .file(&ffi_source)
        .file(jinx_dir.join("JxBuffer.cpp"))
        .file(jinx_dir.join("JxCollection.cpp"))
        .file(jinx_dir.join("JxCommon.cpp"))
        .file(jinx_dir.join("JxConversion.cpp"))
        .file(jinx_dir.join("JxCoroutine.cpp"))
        .file(jinx_dir.join("JxFunctionSignature.cpp"))
        .file(jinx_dir.join("JxHash.cpp"))
        .file(jinx_dir.join("JxLexer.cpp"))
        .file(jinx_dir.join("JxLibCore.cpp"))
        .file(jinx_dir.join("JxLibrary.cpp"))
        .file(jinx_dir.join("JxLogging.cpp"))
        .file(jinx_dir.join("JxMemory.cpp"))
        .file(jinx_dir.join("JxParser.cpp"))
        .file(jinx_dir.join("JxPropertyName.cpp"))
        .file(jinx_dir.join("JxRuntime.cpp"))
        .file(jinx_dir.join("JxScript.cpp"))
        .file(jinx_dir.join("JxSerialize.cpp"))
        .file(jinx_dir.join("JxUnicode.cpp"))
        .file(jinx_dir.join("JxUnicodeCaseFolding.cpp"))
        .file(jinx_dir.join("JxVariableStackFrame.cpp"))
        .file(jinx_dir.join("JxVariant.cpp"));

    build.compile("jinx_ffi");
}
