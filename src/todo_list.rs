use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
pub(crate) use crate::all_struct::TodoList;
use crate::task::Task;



impl TodoList {
    pub fn new() -> Self {
        TodoList { tasks: Vec::new() }
    }

    pub fn add_task(&mut self, description: String) {
        let task = Task::new(description);
        self.tasks.push(task);
        println!("✅ Task added successfully!");
    }

    pub fn list_tasks(&self) {
        if self.tasks.is_empty() {
            println!("📝 Your todo list is empty!");
            return;
        }

        println!("\n📋 YOUR TODO LIST:");
        println!("{}", "=".repeat(40));

        for (index, task) in self.tasks.iter().enumerate() {
            task.display(index + 1);
        }
        println!("{}", "=".repeat(40));
    }

    pub fn complete_task(&mut self, task_number: usize) -> Result<(), String> {
        if task_number == 0 || task_number > self.tasks.len() {
            return Err("❌ Invalid task number!".to_string());
        }

        self.tasks[task_number - 1].complete();
        println!("🎉 Task {} marked as completed!", task_number);
        Ok(())
    }

    pub fn delete_task(&mut self, task_number: usize) -> Result<(), String> {
        if task_number == 0 || task_number > self.tasks.len() {
            return Err("❌ Invalid task number!".to_string());
        }

        let removed_task = self.tasks.remove(task_number - 1);
        println!("🗑️ Deleted task: '{}'", removed_task.description);
        Ok(())
    }

    pub fn save_to_file(&self) -> io::Result<()> {
        let mut file = File::create("tasks.txt")?;

        for task in &self.tasks {
            let status = if task.completed { "1" } else { "0" };
            writeln!(file, "{}|{}", status, task.description)?;
        }

        println!("💾 Tasks saved to 'tasks.txt'");
        Ok(())
    }

    pub fn load_from_file(&mut self) -> io::Result<()> {
        if !Path::new("tasks.txt").exists() {
            println!("📁 No saved tasks found. Starting fresh!");
            return Ok(());
        }

        let file = File::open("tasks.txt")?;
        let reader = BufReader::new(file);

        self.tasks.clear();

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split('|').collect();

            if parts.len() == 2 {
                let completed = parts[0] == "1";
                let description = parts[1].to_string();

                let mut task = Task::new(description);
                if completed {
                    task.complete();
                }

                self.tasks.push(task);
            }
        }

        println!("📂 Tasks loaded from 'tasks.txt'");
        Ok(())
    }
}