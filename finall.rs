fn main() {
    let some_value: Option<i32> = Some(3);
    match some_value {
        Some(3) => println!("three"),
        _ => (),
    }
}