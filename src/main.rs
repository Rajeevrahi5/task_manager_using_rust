mod models;
use models::{Priority, Task};

fn main() {
    let task = Task::new(
        1,
        String::from("Learn Rust!"),
        Some(String::from("Implement a CLI Task manager!")),
        Priority::High,
    );
    // Access each element form Task - struct
    println!("{:#?}", task);
    // Access one element form Task - struct
    println!("{}", task.title);
}
