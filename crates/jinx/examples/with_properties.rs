use jinx::{Runtime, Value};

const SCRIPT: &str = r#"
    set known to answer
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");
    let library = runtime
        .library("")
        .expect("failed to get or create default library");

    library
        .register_property("answer", Value::Integer(42), false)
        .expect("failed to register property");

    let value = library
        .get_property("answer")
        .expect("failed to read property");
    println!("initial answer = {:?}", value);

    library
        .set_property("answer", Value::Integer(99))
        .expect("failed to set property");

    let mut script = runtime.execute(SCRIPT).expect("failed to compile script");

    script
        .run_to_completion()
        .expect("failed to execute script");

    println!("script saw = {:?}", script.get_variable("known").unwrap());
}
