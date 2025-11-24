pub(crate) use crate::all_struct::Task;

impl Task {
    pub fn new(description: String) -> Self {
        Task {
            description,
            completed: false,
        }
    }

    pub fn complete(&mut self) {
        self.completed = true;
    }

    pub fn display(&self, index: usize) {
        let status = if self.completed { "✅" } else { "⏳" };
        println!("{}. {} {}", index, status, self.description);
    }
}