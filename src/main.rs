use colored::Colorize;
use std::io;
#[derive(Debug)]
struct Tasks {
    description: String,
    completed: bool,
}

impl Tasks {
    fn completed(&mut self) {
        self.completed = true;
    }
}

fn main() {
    println!("  ");
    println!("{}", "Enter the number of tasks:".blue().bold());
    let mut number_of_tasks = String::new();
    let mut tasks: Vec<Tasks> = Vec::new();

    read_user_input(&mut number_of_tasks);

    let number_of_tasks: i32 = match number_of_tasks.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!(
                "{}",
                "The input must be a number, try again! exiting..."
                    .red()
                    .bold()
            );
            return;
        }
    };

    user_input_tasks(number_of_tasks, &mut tasks);

    display_tasks(&mut tasks);
    loop {
        let choice = the_choice_after();
        if choice == 6 {
            println!("{}", "Goodbye!".green().bold());
            break;
        }
        handle_choices(choice, &mut tasks);
    }
}

fn handle_choices(choice: u32, tasks: &mut Vec<Tasks>) {
    match choice {
        1 => loop {
            let mut number_of_tasks = String::new();
            println!("\n{}", "============================".green().bold());
            println!("\n{}", "How many tasks do you want to add? ".blue().bold());
            read_user_input(&mut number_of_tasks);

            let number_of_tasks: i32 = match number_of_tasks.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("{}", "Enter number only".red().bold());
                    continue;
                }
            };
            user_input_tasks(number_of_tasks, tasks);
            break;
        },
        2 => loop {
            let mut task_index = String::new();
            println!("\n{}", "============================".green().bold());
            println!("\n{}", "Which task do you want to delete?".blue().bold());
            read_user_input(&mut task_index);

            let task_index: usize = match task_index.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("{}", "Enter number only".red().bold());
                    continue;
                }
            };
            tasks.remove(task_index - 1);
            break;
        },
        3 => loop {
            let mut task_index = String::new();
            println!("\n{}", "============================".green().bold());
            println!("\n{}", "Which task do you want to update?".blue().bold());
            read_user_input(&mut task_index);
            let task_index: usize = match task_index.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("{}", "Enter number only".red().bold());
                    continue;
                }
            };
            let selected_task = tasks.get_mut(task_index - 1);
            match selected_task {
                Some(task) => {
                    let mut description = String::new();
                    println!("{}", "Enter the new task desciption".blue().bold());
                    read_user_input(&mut description);
                    task.description = description;
                }
                None => {
                    println!("{}", "There is no task with that index".red().bold())
                }
            }
            break;
        },
        4 => loop {
            let mut task_index = String::new();
            println!("\n{}", "============================".green().bold());
            println!("\n{}", "Which task did you complete?".blue().bold());
            read_user_input(&mut task_index);

            let task_index: usize = match task_index.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("{}", "Enter number only".red().bold());
                    continue;
                }
            };

            let selected_task: Option<&mut Tasks> = tasks.get_mut(task_index - 1);

            match selected_task {
                Some(task) => task.completed(),
                None => {
                    println!("{}", "There is no task with that index".red().bold())
                }
            }
            break;
        },
        5 => {
            if tasks.len() > 0 {
                display_tasks(tasks);
            } else {
                println!("\n{}", "You have no tasks, add some!".red().bold());
            }
        }
        _ => println!("\n{}", "Invalid choice.".red().bold()),
    }
}

fn the_choice_after() -> u32 {
    println!("\n{}", "============================".green().bold());
    println!("\n{}", "What would you like to do?".bold().underline());
    let choices = vec![
        "Add a task",
        "Delete a task",
        "Update a task",
        "Mark a task as complete",
        "View tasks",
        "Exit",
    ];

    for (i, choice) in choices.iter().enumerate() {
        println!(
            "{}. {}",
            (i + 1).to_string().magenta().bold(),
            choice.blue()
        );
    }

    loop {
        let mut user_choice = String::new();

        println!("\n{}", "Enter your choice:".bright_blue().bold());

        read_user_input(&mut user_choice);

        let user_choice: u32 = match user_choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Enter only numbers");
                continue;
            }
        };
        return user_choice;
    }
}

fn read_user_input(input: &mut String) {
    io::stdin().read_line(input).expect("Failed to read line");
}

fn user_input_tasks(num: i32, tasks: &mut Vec<Tasks>) {
    for i in 1..=num {
        let task_number = format!("{i}").yellow().bold();
        let message = "Enter the task No".blue().bold();
        println!("\n{}", "============================".green().bold());
        println!("\n{} {}", message, task_number);
        let mut user_input = String::new();
        read_user_input(&mut user_input);

        let task = Tasks {
            description: user_input.trim().to_string(),
            completed: false,
        };
        tasks.push(task);
    }
}

fn display_tasks(tasks: &mut Vec<Tasks>) {
    println!("\n{}", "============================".green().bold());
    println!("\n{}", "Below are your tasks⬇️".bold().underline());
    for (i, task) in tasks.iter().enumerate() {
        let status_icon = if task.completed {
            "[✅]".green().bold()
        } else {
            "[]".red().bold()
        };
        let task_number = format!("Task {}:", i + 1).yellow().bold();
        let task_description = task.description.cyan().italic();
        println!("{} {} {}", task_number, status_icon, task_description);
    }
}
