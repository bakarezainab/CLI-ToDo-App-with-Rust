use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

const TODO_FILE: &str = "todos.txt";

#[derive(Debug, Clone)]
struct Todo {
    id: usize,
    task: String,
    completed: bool,
}

impl Todo {
    fn new(id: usize, task: String) -> Self {
        Todo {
            id,
            task,
            completed: false,
        }
    }

    fn from_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() == 3 {
            let id = parts[0].parse().ok()?;
            let task = parts[1].to_string();
            let completed = parts[2] == "true";
            Some(Todo { id, task, completed })
        } else {
            None
        }
    }

    fn to_line(&self) -> String {
        format!("{}|{}|{}", self.id, self.task, self.completed)
    }
}

fn load_todos() -> io::Result<Vec<Todo>> {
    if !Path::new(TODO_FILE).exists() {
        return Ok(Vec::new());
    }

    let file = File::open(TODO_FILE)?;
    let reader = BufReader::new(file);
    let todos = reader
        .lines()
        .filter_map(|line| line.ok())
        .filter_map(|line| Todo::from_line(&line))
        .collect();

    Ok(todos)
}

fn save_todos(todos: &[Todo]) -> io::Result<()> {
    let mut file = File::create(TODO_FILE)?;
    for todo in todos {
        writeln!(file, "{}", todo.to_line())?;
    }
    Ok(())
}

fn display_todos(todos: &[Todo]) {
    if todos.is_empty() {
        println!("\nNo todos found!");
        return;
    }

    println!("\n{:<5} {:<40} {:<10}", "ID", "Task", "Status");
    println!("{}", "-".repeat(60));
    
    for todo in todos {
        let status = if todo.completed { "✓ Done" } else { "○ Pending" };
        println!("{:<5} {:<40} {:<10}", todo.id, todo.task, status);
    }
    println!();
}

fn add_todo(todos: &mut Vec<Todo>, task: String) {
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let todo = Todo::new(id, task);
    todos.push(todo);
    println!("\n✓ Todo added successfully!");
}

fn edit_todo(todos: &mut Vec<Todo>, id: usize, new_task: String) {
    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        todo.task = new_task;
        println!("\n✓ Todo updated successfully!");
    } else {
        println!("\n✗ Todo with ID {} not found!", id);
    }
}

fn complete_todo(todos: &mut Vec<Todo>, id: usize) {
    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        todo.completed = true;
        println!("\n✓ Todo marked as completed!");
    } else {
        println!("\n✗ Todo with ID {} not found!", id);
    }
}

fn delete_todo(todos: &mut Vec<Todo>, id: usize) {
    let original_len = todos.len();
    todos.retain(|t| t.id != id);
    
    if todos.len() < original_len {
        println!("\n✓ Todo deleted successfully!");
    } else {
        println!("\n✗ Todo with ID {} not found!", id);
    }
}

fn print_menu() {
    println!("\n╔════════════════════════════════════╗");
    println!("║      CLI To-Do Application         ║");
    println!("╚════════════════════════════════════╝");
    println!("1. View all todos");
    println!("2. Add a new todo");
    println!("3. Edit a todo");
    println!("4. Complete a todo");
    println!("5. Delete a todo");
    println!("6. Exit");
    print!("\nEnter your choice: ");
    io::stdout().flush().unwrap();
}

fn get_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    let mut todos = load_todos().unwrap_or_else(|_| Vec::new());

    loop {
        print_menu();
        let choice = get_input();

        match choice.as_str() {
            "1" => {
                display_todos(&todos);
            }
            "2" => {
                print!("\nEnter task description: ");
                io::stdout().flush().unwrap();
                let task = get_input();
                if !task.is_empty() {
                    add_todo(&mut todos, task);
                    save_todos(&todos).unwrap();
                } else {
                    println!("\n✗ Task cannot be empty!");
                }
            }
            "3" => {
                display_todos(&todos);
                print!("Enter todo ID to edit: ");
                io::stdout().flush().unwrap();
                if let Ok(id) = get_input().parse::<usize>() {
                    print!("Enter new task description: ");
                    io::stdout().flush().unwrap();
                    let new_task = get_input();
                    if !new_task.is_empty() {
                        edit_todo(&mut todos, id, new_task);
                        save_todos(&todos).unwrap();
                    } else {
                        println!("\n✗ Task cannot be empty!");
                    }
                } else {
                    println!("\n✗ Invalid ID!");
                }
            }
            "4" => {
                display_todos(&todos);
                print!("Enter todo ID to complete: ");
                io::stdout().flush().unwrap();
                if let Ok(id) = get_input().parse::<usize>() {
                    complete_todo(&mut todos, id);
                    save_todos(&todos).unwrap();
                } else {
                    println!("\n✗ Invalid ID!");
                }
            }
            "5" => {
                display_todos(&todos);
                print!("Enter todo ID to delete: ");
                io::stdout().flush().unwrap();
                if let Ok(id) = get_input().parse::<usize>() {
                    delete_todo(&mut todos, id);
                    save_todos(&todos).unwrap();
                } else {
                    println!("\n✗ Invalid ID!");
                }
            }
            "6" => {
                println!("\nGoodbye! 👋");
                break;
            }
            _ => {
                println!("\n✗ Invalid choice! Please try again.");
            }
        }
    }
}