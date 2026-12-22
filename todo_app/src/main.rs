use std::{io, println};

struct Todo {
    task: String,
    mins_required: u8
}

fn main() {
    let mut todos:Vec<Todo> = Vec::new();
    let mut running: bool = true;

    while running {
        let mut input = String::new();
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
                let mins_required: u8 = mins_required.trim().parse().unwrap_or(0);
                add_todo(&mut todos, input, mins_required);
            }
        }

        let mut count: u8 = 1;
        println!("-------");
        println!("Current To-Dos:");
        for i in &todos {
            println!("{count}. {} ({} mins)", i.task, i.mins_required);
            count+=1;
        }
        println!("-------");
    }
}

fn add_todo(todos: &mut Vec<Todo>, input: &str, time_required: u8) {
    todos.push(Todo { task: input.to_string(), mins_required: time_required });
}

fn delete_todo(todos: &mut Vec<Todo>, index: usize) {
    if todos.len() <= index {
        println!("Invalid index for deleting");
        return;
    }
    todos.remove(index);
}   
