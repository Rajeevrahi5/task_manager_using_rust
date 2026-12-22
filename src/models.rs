#[derive(Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    InProgress,
    Completed,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    pub status: Status,
}

impl Task {
    pub fn new(id: u64, title: String, description: Option<String>, priority: Priority) -> Self {
        Self {
            id,
            title,
            description,
            priority,
            status: Status::Pending, //This is intentional. Every newly created task should initially have a pending status.
        }
    }
}

// Implement Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_task_with_description() {
        let task = Task::new(
            1,
            String::from("Learn Rust"),
            Some(String::from("Complete the task model")),
            Priority::High,
        );

        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Learn Rust");
        assert_eq!(
            task.description,
            Some(String::from("Complete the task model"))
        );
        assert_eq!(task.priority, Priority::High);
        assert_eq!(task.status, Status::Pending);
    }

    #[test]
    fn should_create_task_without_description() {
        let task = Task::new(2, String::from("Learn Ownership"), None, Priority::Medium);

        assert_eq!(task.description, None);
    }

    #[test]
    fn should_set_pending_status_by_default() {
        let task = Task::new(3, String::from("Learn Borrowing"), None, Priority::Low);
        assert_eq!(task.status, Status::Pending);
    }

    #[test]
    fn should_support_all_priority_variants() {
        assert_ne!(Priority::Low, Priority::Medium);
        assert_ne!(Priority::Medium, Priority::High);
        assert_ne!(Priority::Low, Priority::High);
    }

    #[test]
    fn should_support_all_status_variants() {
        assert_ne!(Status::Pending, Status::InProgress);
        assert_ne!(Status::InProgress, Status::Completed);
        assert_ne!(Status::Pending, Status::Completed);
    }
}
