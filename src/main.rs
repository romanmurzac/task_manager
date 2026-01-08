use task_manager::TaskManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut manager = TaskManager::new();

    manager.add_task("Learn Rust");
    manager.add_task("Understand Rust enums");

    manager.save_to_file("tasks.txt").expect("Failed to save tasks");

    let loaded = TaskManager::load_from_file("tasks.txt").expect("Failed to load tasks");
    loaded.list_tasks();

    Ok(())
}