use task_manager::TaskManager;

fn main() {
    let mut manager = TaskManager::new();

    manager.add_task("Learn Rust struct");
    manager.add_task("Understand Rust enums");

    manager.list_tasks();

    if let Err(e) = manager.complete_task(0) {
        println!("Error: {:?}", e);
    }

    print!("\n");

    manager.list_tasks();

    print!("\n");

    if let Err(e) = manager.complete_task(0) {
        println!("Error: {:?}", e);
    }

    print!("\n");

    if let Err(e) = manager.complete_task(2) {
        println!("Error: {:?}", e);
    }

    print!("\n");

    manager.list_tasks();

    manager.remove_task(1);

    print!("\n");

    manager.list_tasks();
}