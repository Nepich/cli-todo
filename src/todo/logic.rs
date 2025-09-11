use std::fs;
use std::io::{BufRead, BufReader, Error, ErrorKind, Write, stdin};

use crate::todo::structs::{self, Todo};

fn open_file(file_path: &str) -> fs::File {
    fs::File::open(file_path).unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            fs::File::create(file_path).unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    })
}

pub fn read_todos(file_path: &str) -> Result<(), Error> {
    let file = open_file(file_path);
    let reader = BufReader::new(file);
    for (idx, line) in reader.lines().enumerate() {
        if let Ok(line) = line {
            let todo: Todo = serde_json::from_str(&line)?;
            println!("Индекс: {}\n{todo}\n", idx+1);
        } else {
            println!("No todos");
        }
    }
    Ok(())
}

pub fn append_to_file(file_path: &str, todo: &structs::Todo) -> Result<(), Error> {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file_path)?;
    writeln!(file, "{}", serde_json::to_string(todo).unwrap())?;
    Ok(())
}

pub fn read_todo_from_stdin() -> Result<String, Error> {
    loop {
        let mut buf = String::new();
        stdin().read_line(&mut buf).expect("Somethink wrong");
        let parsed = buf
            .trim()
            .parse::<String>()
            .expect("Cant parse message to string");
        if !parsed.is_empty() {
            return Ok(parsed);
        } else {
            println!("Right down somethink")
        }
    }
}
