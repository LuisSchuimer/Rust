use std::io;

fn main() {
    let mut todos:Vec<String> = Vec::new();
    let mut running: bool = true;

    while running {
        let mut input = String::new();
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
                add_todo(&mut todos, input);
            }
        }

        let mut count: i8 = 1;
        println!("Current To-Dos:");
        for i in &todos {
            println!("{count}. {i}");
            count+=1;
        }
    }
}

fn add_todo(todos: &mut Vec<String>, input: &str) {
    todos.push(input.to_string());
}

fn delete_todo(todos: &mut Vec<String>, index: usize) {
    if todos.len() < index {
        println!("Invalid index for deleting");
        return;
    }
    todos.remove(index);
}
