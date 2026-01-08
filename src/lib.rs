mod task;
mod error;

use task::Task;
use error::TaskError;

use std::fs::{File, read_to_string};
use std::io::Write;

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

    pub fn complete_task(&mut self, index: usize) -> Result<(), TaskError> {
        let task = self.tasks.get_mut(index).ok_or(TaskError::TaskNotFound)?;
        task.complete()?;
        Ok(())
    }

    pub fn list_tasks(&self) {
        for (i, task) in self.tasks.iter().enumerate() {
            println!("{}: {}", i+1, task);
        }
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), TaskError> {
        let mut file = File::create(path).map_err(|_| TaskError::IoError)?;

        for task in &self.tasks {
            writeln!(file, "{}", task.to_line()).map_err(|_| TaskError::IoError)?;
        }

        Ok(())
    }

    pub fn load_from_file(path: &str) -> Result<Self, TaskError> {
        let content = read_to_string(path).map_err(|_| TaskError::IoError)?;

        let mut tasks = Vec::new();

        for line in content.lines() {
            let task = Task::from_line(line).ok_or(TaskError::InvalidFileFormat)?;
            tasks.push(task);
        }

        Ok(Self { tasks })
    }
}