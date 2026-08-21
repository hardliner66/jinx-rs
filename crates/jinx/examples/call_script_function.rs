use jinx::{Runtime, Value};

const SCRIPT: &str = r#"
    set total to add 7 and 5
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");

    let library = runtime
        .library("")
        .expect("failed to get or create default library");

    library
        .register_function("add {} and {}", |args: &[Value]| {
            let left = match &args[0] {
                Value::Integer(v) => *v,
                _ => return Err("expected integer".to_string()),
            };
            let right = match &args[1] {
                Value::Integer(v) => *v,
                _ => return Err("expected integer".to_string()),
            };
            Ok(Value::Integer(left + right))
        })
        .expect("failed to register function");

    let mut script = runtime.execute(SCRIPT).expect("failed to compile script");

    script.run_to_completion().expect("failed to run script");
    let result = script.get_variable("total").expect("missing total");
    println!("script value = {:?}", result);

    let called = script
        .call_function("add {} and {}", &[Value::Integer(3), Value::Integer(4)])
        .expect("failed to call function via rust");
    println!("rust called result = {:?}", called);
}
