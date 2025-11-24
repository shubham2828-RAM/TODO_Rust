#[derive(Debug, Clone)]
pub struct Task {
    pub description: String,
    pub completed: bool,
}

pub struct TodoList {
    pub tasks: Vec<Task>,
}