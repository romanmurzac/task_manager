#[derive(Debug)]
enum Status {
    Pending,
    Completed,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Task {
    title: String,
    status: Status,
}

impl Task {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            status: Status::Pending,
        }
    }

    pub fn complete(&mut self) {
        self.status = Status::Completed;
    }
}