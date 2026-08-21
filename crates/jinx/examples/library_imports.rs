use jinx::{Runtime, Value};

const IMPORT_SCRIPT: &str = r#"
    import rust_mod
    set total to add 10 and 32
"#;

const BYTECODE_SCRIPT: &str = r#"
    set answer to 99
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");
    let library = runtime
        .library("rust_mod")
        .expect("failed to create rust_mod library");

    library
        .register_function("add {} and {}", |args: &[Value]| {
            let left = match &args[0] {
                Value::Integer(value) => *value,
                _ => return Err("expected integer on the left".to_string()),
            };
            let right = match &args[1] {
                Value::Integer(value) => *value,
                _ => return Err("expected integer on the right".to_string()),
            };

            Ok(Value::Integer(left + right))
        })
        .expect("failed to register add function");

    let mut imported = runtime
        .execute_with_name_and_libraries(IMPORT_SCRIPT, "with-imports", &["rust_mod".to_string()])
        .expect("failed to execute script with imported library");
    imported
        .run_to_completion()
        .expect("failed to run imported script");
    println!(
        "imported total = {:?}",
        imported.get_variable("total").unwrap()
    );

    let bytecode = runtime
        .compile_with_libraries(BYTECODE_SCRIPT, "bytecode-demo", &["rust_mod".to_string()])
        .expect("failed to compile bytecode with libraries");
    let mut from_bytecode = runtime
        .execute(bytecode)
        .expect("failed to execute compiled bytecode");
    from_bytecode
        .run_to_completion()
        .expect("failed to finish bytecode script");
    println!(
        "bytecode answer = {:?}",
        from_bytecode.get_variable("answer").unwrap()
    );
}
