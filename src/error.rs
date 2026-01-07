#[derive(Debug)]
pub enum TaskError {
    TaskNotFound,
    AlreadyCompleted,
}