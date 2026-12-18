mod atk;

use hidapi::{HidApi, HidResult};

fn main() -> HidResult<()> {
    let api = HidApi::new()?;

    match atk::open_receiver(&api)? {
        Some(receiver) => match atk::read_battery_level(&receiver)? {
            Some(percentage) => println!("Battery: {percentage}%"),
            None => println!("Battery level unavailable."),
        },
        None => println!("ATK wireless receiver not found."),
    }

    Ok(())
}
