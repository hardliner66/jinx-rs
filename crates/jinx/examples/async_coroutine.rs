use jinx::{Runtime, Value};

const SCRIPT: &str = r#"
    import core

    private function async add {x} and {y}
        return x + y
    end
"#;

fn main() {
    let runtime = Runtime::new().expect("failed to create runtime");
    let mut script = runtime
        .execute(SCRIPT)
        .expect("failed to create async function script");
    script
        .run_to_completion()
        .expect("failed to finish script definition");

    let coroutine = script
        .call_async_function(
            "async add {} and {}",
            &[Value::Integer(7), Value::Integer(5)],
        )
        .expect("failed to call async function");

    while !coroutine.is_finished() {
        script.execute().expect("failed to advance coroutine");
    }

    println!("coroutine result = {:?}", coroutine.return_value().unwrap());
}
