mod atk;

use hidapi::{HidApi, HidResult};

fn main() -> HidResult<()> {
    let api = HidApi::new()?;

    match atk::open_receiver(&api)? {
        Some(_receiver) => println!("ATK wireless receiver connected."),
        None => println!("ATK wireless receiver not found."),
    }

    Ok(())
}
