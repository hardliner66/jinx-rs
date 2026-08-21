use std::path::{Path, PathBuf};
use std::{fs, process};

use clap::{Parser, Subcommand};
use jinx::Runtime;
use jinx_modules::fs as jinx_fs;

#[derive(Parser)]
#[command(name = "jinx-cli")]
#[command(about = "Run or compile Jinx scripts")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run(RunArgs),
    Compile(CompileArgs),
}

#[derive(clap::Args)]
struct RunArgs {
    path: PathBuf,
}

#[derive(clap::Args)]
struct CompileArgs {
    input: PathBuf,
    output: PathBuf,
}

fn is_bytecode_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };

    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jbc" | "bytecode" | "jinxbc" | "bin"
    )
}

fn compile_file(input: &Path, output: &Path) -> Result<(), String> {
    let source = fs::read_to_string(input)
        .map_err(|err| format!("failed to read '{}': {}", input.display(), err))?;

    let runtime = Runtime::new().map_err(|err| format!("failed to initialize runtime: {}", err))?;
    jinx_fs::add_library(&runtime).map_err(|err| format!("failed to add fs library: {}", err))?;

    let name = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("script");
    let bytecode = runtime
        .compile(&source, name)
        .map_err(|err| format!("failed to compile script: {}", err))?;

    let bytes = bytecode
        .to_bytes()
        .map_err(|err| format!("failed to serialize bytecode: {}", err))?;
    fs::write(output, bytes)
        .map_err(|err| format!("failed to write '{}': {}", output.display(), err))?;

    Ok(())
}

fn run_file(input: &Path) -> Result<(), String> {
    let bytes =
        fs::read(input).map_err(|err| format!("failed to read '{}': {}", input.display(), err))?;

    let runtime = Runtime::new().map_err(|err| format!("failed to initialize runtime: {}", err))?;
    jinx_fs::add_library(&runtime).map_err(|err| format!("failed to add fs library: {}", err))?;

    let name = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("script");

    let mut script = if is_bytecode_path(input) {
        let raw = unsafe { jinx_sys::jinx_buffer_from_bytes(bytes.as_ptr(), bytes.len()) };
        let compiled = unsafe { jinx::CompiledScript::from_raw(raw) };
        runtime
            .execute_with_name(compiled, name)
            .map_err(|err| format!("failed to create script from bytecode: {}", err))?
    } else {
        let source = String::from_utf8(bytes)
            .map_err(|err| format!("failed to decode '{}': {}", input.display(), err))?;
        runtime
            .execute_with_name(source, name)
            .map_err(|err| format!("failed to execute script: {}", err))?
    };

    script
        .run_to_completion()
        .map_err(|err| format!("script execution failed: {}", err))?;

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Run(args) => run_file(&args.path),
        Commands::Compile(args) => compile_file(&args.input, &args.output),
    };

    if let Err(err) = result {
        eprintln!("{}", err);
        process::exit(1);
    }
}
