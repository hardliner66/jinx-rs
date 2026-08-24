use jinx::Runtime;
use jinx_modules::fs as jinx_fs;

const SCRIPT: &str = r#"
    import fs
    set file_handle to open file "/tmp/jinx-rs-fs-demo.txt"
    write "hello from jinx" to file file_handle
    set file_contents to read file file_handle
    close file file_handle
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");
    jinx_fs::add_library(&runtime).expect("failed to add fs library");

    let mut script = runtime
        .execute(SCRIPT)
        .expect("failed to execute fs script");
    script
        .run_to_completion()
        .expect("failed to finish fs script");

    let contents = script
        .get_variable("file_contents")
        .expect("missing file contents");
    println!("file contents = {:?}", contents);

    let path = std::path::Path::new("/tmp/jinx-rs-fs-demo.txt");
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
}
