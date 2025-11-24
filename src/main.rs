// Declare modules
pub mod task;
mod todo_list;
mod utils;
pub mod all_struct;

// Import what we need
use todo_list::TodoList;
use utils::{show_menu, get_user_input, wait_for_enter};

fn main() {
    println!("🎉 Welcome to Rust Todo App!");

    let mut todo_list = TodoList::new();

    // Try to load existing tasks
    let _ = todo_list.load_from_file();

    loop {
        show_menu();

        let choice = get_user_input("");

        match choice.as_str() {
            "1" => {
                let description = get_user_input("Enter task description: ");
                if !description.is_empty() {
                    todo_list.add_task(description);
                } else {
                    println!("❌ Task description cannot be empty!");
                }
            }
            "2" => {
                todo_list.list_tasks();
            }
            "3" => {
                todo_list.list_tasks();
                if !todo_list.tasks.is_empty() {
                    let input = get_user_input("Enter task number to mark as completed: ");
                    match input.parse::<usize>() {
                        Ok(num) => {
                            if let Err(e) = todo_list.complete_task(num) {
                                println!("{}", e);
                            }
                        }
                        Err(_) => println!("❌ Please enter a valid number!"),
                    }
                }
            }
            "4" => {
                todo_list.list_tasks();
                if !todo_list.tasks.is_empty() {
                    let input = get_user_input("Enter task number to delete: ");
                    match input.parse::<usize>() {
                        Ok(num) => {
                            if let Err(e) = todo_list.delete_task(num) {
                                println!("{}", e);
                            }
                        }
                        Err(_) => println!("❌ Please enter a valid number!"),
                    }
                }
            }
            "5" => {
                if let Err(e) = todo_list.save_to_file() {
                    println!("❌ Error saving tasks: {}", e);
                }
            }
            "6" => {
                if let Err(e) = todo_list.load_from_file() {
                    println!("❌ Error loading tasks: {}", e);
                }
            }
            "7" => {
                println!("👋 Goodbye! Thanks for using Rust Todo App!");
                let _ = todo_list.save_to_file();
                break;
            }
            _ => {
                println!("❌ Invalid option! Please choose between 1-7.");
            }
        }

        wait_for_enter();
    }
}