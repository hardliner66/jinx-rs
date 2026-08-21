use jinx::{Runtime, Value};

const SCRIPT: &str = r#"
    import rust_mod
    set result to add 10 and 32
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");
    let library = runtime
        .library("rust_mod")
        .expect("failed to get or create library");

    library
        .register_function("add {} and {}", |args: &[Value]| {
            let left = match &args[0] {
                Value::Integer(v) => *v,
                _ => return Err("expected integer on the left".to_string()),
            };
            let right = match &args[1] {
                Value::Integer(v) => *v,
                _ => return Err("expected integer on the right".to_string()),
            };

            Ok(Value::Integer(left + right))
        })
        .expect("failed to register native function");

    let mut script = runtime.execute(SCRIPT).expect("failed to compile script");

    script
        .run_to_completion()
        .expect("failed to execute script");

    let result = script
        .get_variable("result")
        .expect("result variable missing");
    println!("result = {:?}", result);
}
