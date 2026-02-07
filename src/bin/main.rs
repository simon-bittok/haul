use haul::App;

fn main() {
    if let Err(e) = App::new().run() {
        eprintln!("Error: {}", e);
        return;
    }

    println!("Project created successfully");
}
