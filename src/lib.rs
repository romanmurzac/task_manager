mod task;

use task::Task;

pub struct TaskManager {
    tasks: Vec<Task>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new()
        }
    }

    pub fn add_task(&mut self, title: &str) {
        let task = Task::new(title);
        self.tasks.push(task);
    }

    pub fn remove_task(&mut self, index: usize) {
        if index < self.tasks.len() {
            self.tasks.remove(index);
        }
    }

    pub fn complete_task(&mut self, index: usize) {
        if let Some(task) = self.tasks.get_mut(index) {
            task.complete();
        }
    }

    pub fn list_tasks(&self) {
        for (i, task) in self.tasks.iter().enumerate() {
            println!("{}: {:#?}", i+1, task);
        }
    }
}