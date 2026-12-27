use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::{fs, println, writeln};

struct Todo {
    task: String,
    mins_required: usize
}

fn main() {
    const TODO_FILE: &str = "todos.txt";
    let mut todos:Vec<Todo> = Vec::new();

    match load_todos(&mut todos, TODO_FILE) {
        Ok(_) => println!("Loaded todos from file"),
        Err(_) => todos = Vec::new()
    }

    let mut running: bool = true;

    while running {
        let mut count: u8 = 1;
        let mut total_mins_required: usize = 0;
        let mut max_min_time: (usize, usize) = (usize::MIN, usize::MAX);

        for i in &todos {
            if i.mins_required < max_min_time.1 {
                max_min_time.1 = i.mins_required;
            } else if  i.mins_required > max_min_time.0 {
                max_min_time.0 = i.mins_required;
            }
        }

        println!("-------");
        println!("Current To-Dos:");
        for i in &todos {
            let formatted_time = time_formatter(i.mins_required);
            print!("{count}. {} ({:.1} {})", i.task, formatted_time.0, formatted_time.1);
            match i.mins_required {
                x if x == max_min_time.0 => println!(" <- Longest"),
                x if x == max_min_time.1 => println!(" <- Shortest"),
                _ => println!()
            };

            count+=1;
            total_mins_required+=i.mins_required;
        }
        let formatted_time = time_formatter(total_mins_required);
        println!("Total time required: {:.1} {}", formatted_time.0, formatted_time.1);
        println!("-------");

        match save_todos(&todos, TODO_FILE) {
            Ok(_) => println!("Saved todos to file"),
            Err(_) => println!("Error while saving todos")
        }

        let mut input = String::new();
        println!("-------");
        println!("What do you need to do?: ");
        io::stdin()
            .read_line(&mut input) 
            .expect("err");
        let input = input.trim();

        if input.eq("exit") {
            running = false;
            continue;
        }
        
        match input.trim().parse::<usize>() {
            Ok(index) => {
                delete_todo(&mut todos, index - 1);
            },
            Err(_) => {
                let mut mins_required: String = String::new();
                println!("How much time does '{input}' consume (in min)?: ");
                io::stdin()
                    .read_line(&mut mins_required)
                    .expect("err");
                let mins_required: usize = mins_required.trim().parse().unwrap_or(0);
                add_todo(&mut todos, input, mins_required);
            }
        }

    }
}

fn time_formatter(to_convert: usize) -> (f32, String) {
    let mut converted: (f32, String) = (to_convert as f32, "min/s".to_string());
    if to_convert >= 60 { // Convert to hours
        converted = (converted.0 / 60.0, "hour/s".to_string());
    } 
    if converted.0 >= 24.0 { // Convert from hours to days
        converted = (converted.0 / 24.0, "day/s".to_string());
    }
    return converted;
}

fn add_todo(todos: &mut Vec<Todo>, input: &str, time_required: usize) {
    todos.push(Todo { task: input.to_string(), mins_required: time_required });
}


fn delete_todo(todos: &mut Vec<Todo>, index: usize) {
    if todos.len() <= index {
        println!("Invalid index for deleting");
        return;
    }
    todos.remove(index);
}   

fn load_todos(todos: &mut Vec<Todo>, path: &str) -> io::Result<()>{
    let contents = fs::read_to_string(path)?;
    for todo in contents.lines() {
        let attributes: Vec<&str> = todo.split(";").collect();
        todos.push(
            Todo { 
                task: attributes[0].to_string(), 
                mins_required: attributes[1].parse().unwrap_or(0) 
            }
        );
    }

    Ok(())
}

fn save_todos(todos: &Vec<Todo>, path: &str) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);

    for todo in todos {
        writeln!(writer, "{};{}", todo.task, todo.mins_required)?;
    }

    Ok(())
}
