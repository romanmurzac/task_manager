use std::fmt;

enum Status {
    Pending,
    Completed,
}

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

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = match self.status {
            Status::Pending => "[ ]",
            Status::Completed => "[X]",
        };

        write!(f, "{} {}", status, self.title)
    }
}