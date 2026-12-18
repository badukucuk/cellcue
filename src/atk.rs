use hidapi::{HidApi, HidDevice, HidResult};

const VENDOR_ID: u16 = 0x373B;
const PRODUCT_ID: u16 = 0x1216;
const USAGE_PAGE: u16 = 0xFF05;
const USAGE: u16 = 0x0001;
const REPORT_SIZE: usize = 64;
const REPORT_ID: u8 = 0x08;
const COMMAND_MARKER: u8 = 0x72;
const BATTERY_COMMAND: u8 = 0x07;
const READ_TIMEOUT_MS: i32 = 1000;

pub fn open_receiver(api: &HidApi) -> HidResult<Option<HidDevice>> {
    let device = api.device_list().find(|device| {
        device.vendor_id() == VENDOR_ID
            && device.product_id() == PRODUCT_ID
            && device.usage_page() == USAGE_PAGE
            && device.usage() == USAGE
    });

    match device {
        Some(info) => Ok(Some(info.open_device(api)?)),
        None => Ok(None),
    }
}

pub fn read_battery_level(device: &HidDevice) -> HidResult<Option<u8>> {
    let mut request = [0u8; REPORT_SIZE];

    request[0] = REPORT_ID;
    request[2..8].copy_from_slice(&[COMMAND_MARKER, 0x02, 0x00, 0x01, BATTERY_COMMAND, 0x01]);

    request[1] = request[2..].iter().copied().fold(0u8, u8::wrapping_add);

    device.send_output_report(&request)?;

    let mut response = [0u8; REPORT_SIZE];
    let bytes_read = device.read_timeout(&mut response, READ_TIMEOUT_MS)?;

    Ok(parse_battery_reply(&response[..bytes_read]))
}

fn parse_battery_reply(response: &[u8]) -> Option<u8> {
    if response.len() < 8
        || response[0] != REPORT_ID
        || response[1] != COMMAND_MARKER
        || response[2] == 0xFF
        || response[5] != BATTERY_COMMAND
        || response[6] != 1
    {
        return None;
    }

    let percentage = response[7];

    if percentage <= 100 {
        Some(percentage)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::parse_battery_reply;

    #[test]
    fn parses_valid_battery_levels() {
        let mut response = [0x08, 0x72, 0x00, 0x05, 0x00, 0x07, 0x01, 0x12];

        assert_eq!(parse_battery_reply(&response), Some(18));

        response[7] = 100;

        assert_eq!(parse_battery_reply(&response), Some(100));
    }

    #[test]
    fn rejects_truncated_report() {
        let response = [0x08, 0x72, 0x00, 0x05];

        assert_eq!(parse_battery_reply(&response), None);
    }

    #[test]
    fn rejects_invalid_report_headers() {
        let valid_response = [0x08, 0x72, 0x00, 0x05, 0x00, 0x07, 0x01, 0x12];

        for (index, invalid_value) in [(0, 0x09), (1, 0x00), (2, 0xFF), (5, 0x0F), (6, 0x00)] {
            let mut response = valid_response;
            response[index] = invalid_value;

            assert_eq!(parse_battery_reply(&response), None);
        }
    }

    #[test]
    fn rejects_out_of_range_battery_level() {
        let response = [0x08, 0x72, 0x00, 0x05, 0x00, 0x07, 0x01, 101];

        assert_eq!(parse_battery_reply(&response), None);
    }
}
