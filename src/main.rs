mod todo;

use std::io;

use crate::todo::structs::Todo;

const FILE_PATH: &str = "todos.ndjson";

fn main() {
    loop {
        let mut buf = String::new();
        println!("Choise what to do:\n1) Show todos\n2) Add todo\n3) Exit");
        io::stdin().read_line(&mut buf).expect("Troubles eith io");
        if let Ok(s) = buf.trim().parse::<u8>() {
            match s {
                1 => todo::logic::read_todos(FILE_PATH).expect("Somethink wrong with file"),
                2 => {
                    println!("Fill in the task description");
                    if let Ok(content) = todo::logic::read_todo_from_stdin() {
                        let todo: Todo = Todo::new(&content);
                        todo::logic::append_to_file(FILE_PATH, &todo).unwrap()
                    };
                }
                3 => break,
                _ => {
                    println!("Unknown choise")
                }
            }
        }
    }
}
