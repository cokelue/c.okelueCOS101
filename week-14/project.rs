use std::io;

fn main() {

    let mut role = String::new();

    println!("Enter role:");
    io::stdin()
        .read_line(&mut role)
        .expect("Failed to read input");

    match role.trim().to_lowercase().as_str() {

        "administrator" => {
            println!("Access Granted");
            println!("Database: globacom_dbase");
            println!("Tables:");
            println!("project");
            println!("staff");
            println!("customer");
            println!("dataplan");
        }

        "project manager" => {
            println!("Project Table");
        }

        "employee" => {
            println!("Staff Table");
        }

        "customer" => {
            println!("Customer Table");
        }

        "vendor" => {
            println!("Dataplan Table");
        }

        _ => {
            println!("Access Denied");
        }
    }
}