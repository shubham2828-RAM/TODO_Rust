use std::io::{self, Write};

pub fn show_menu() {
    println!("\n===== 🚀 RUST TODO APP =====");
    println!("1. 📝 Add New Task");
    println!("2. 📋 List All Tasks");
    println!("3. ✅ Complete Task");
    println!("4. 🗑️ Delete Task");
    println!("5. 💾 Save Tasks");
    println!("6. 📂 Load Tasks");
    println!("7. ❌ Exit");
    println!("=============================");
    print!("Please choose an option (1-7): ");
    io::stdout().flush().unwrap();
}

pub fn get_user_input(prompt: &str) -> String {
    if !prompt.is_empty() {
        print!("{}", prompt);
        io::stdout().flush().unwrap();
    }

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

pub fn wait_for_enter() {
    println!("\nPress Enter to continue...");
    let _ = get_user_input("");
}