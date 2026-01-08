use std::fmt;
use crate::error::TaskError;

pub enum Status {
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

    pub fn complete(&mut self) -> Result<(), TaskError> {
        match self.status {
            Status::Pending => {
                self.status = Status::Completed;
                Ok(())
            }
            Status::Completed => Err(TaskError::AlreadyCompleted),
        }
    }
}

impl Task {
    pub fn to_line(&self) -> String {
        format!("{}|{}", self.status.as_str(), self.title)
    }

    pub fn from_line(line: &str) -> Option<Self> {
        let mut parts = line.splitn(2, '|');
        let status = Status::from_str(parts.next()?)?;
        let title = parts.next()?.to_string();

        Some(Self { title, status })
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

impl Status {
    fn as_str(&self) -> &'static str {
        match self {
            Status::Pending => "Pending",
            Self::Completed => "Completed",
        }
    }

    fn from_str(s: &str) -> Option<Self> {
        match s {
            "Pending" => Some(Self::Pending),
            "Completed" => Some(Self::Completed),
            _ => None,
        }
    }
}