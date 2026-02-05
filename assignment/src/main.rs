use std::io;
#[derive(Debug)]
enum PowerState {
    Off,
    Sleep,
    Reboot,
    Shutdown,
    Hibernate,
}


fn print_power_message(state: PowerState) {
    match state {
        PowerState::Off => println!("Turning off"),
        PowerState::Sleep => println!("Going to sleep"),
        PowerState::Reboot => println!("Rebooting"),
        PowerState::Shutdown => println!("Shutting down"),
        PowerState::Hibernate => println!("Hibernating"),
    }
}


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

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input = input.trim();

    match string_to_power_state(input) {
        Ok(state) => print_power_message(state),
        Err(error) => println!("Error: {}", error),
    }
}
