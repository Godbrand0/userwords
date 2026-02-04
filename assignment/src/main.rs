use std::io;

// Enum to store the possible power states
#[derive(Debug)]
enum PowerState {
    Off,
    Sleep,
    Reboot,
    Shutdown,
    Hibernate,
}

// Function to print out the power messages based on the power state
fn print_power_message(state: PowerState) {
    match state {
        PowerState::Off => println!("Turning off"),
        PowerState::Sleep => println!("Going to sleep"),
        PowerState::Reboot => println!("Rebooting"),
        PowerState::Shutdown => println!("Shutting down"),
        PowerState::Hibernate => println!("Hibernating"),
    }
}

// Function to convert user input string to PowerState enum
fn string_to_power_state(input: &str) -> Result<PowerState, String> {
    match input.to_lowercase().as_str() {
        "off" => Ok(PowerState::Off),
        "sleep" => Ok(PowerState::Sleep),
        "reboot" => Ok(PowerState::Reboot),
        "shutdown" => Ok(PowerState::Shutdown),
        "hibernate" => Ok(PowerState::Hibernate),
        _ => Err(format!("'{}' is not a valid power option", input)),
    }
}

fn main() {
    println!("Enter a power option (Off, Sleep, Reboot, Shutdown, Hibernate):");

    let mut input = String::new();

    // Read user input
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    // Trim whitespace from input
    let input = input.trim();

    // Convert input to PowerState and handle the result
    match string_to_power_state(input) {
        Ok(state) => print_power_message(state),
        Err(error) => println!("Error: {}", error),
    }
}
