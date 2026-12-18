use hidapi::{HidApi, HidDevice, HidResult};

const VENDOR_ID: u16 = 0x373B;
const PRODUCT_ID: u16 = 0x1216;
const USAGE_PAGE: u16 = 0xFF05;
const USAGE: u16 = 0x0001;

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
