use g923_mac_ffb::ffb::ForceFeedback;
use g923_mac_ffb::hidpp::{HidppDevice, WheelModel};
use hidapi::HidApi;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("G920 read-only HID++ diagnostic");
    println!("No force effects or motor commands will be sent.\n");

    let api = HidApi::new()?;
    let dev = HidppDevice::open(&api)?;
    println!("Detected: {}", dev.model_name());

    if dev.model() != WheelModel::G920 {
        return Err("This diagnostic is intended for the Logitech G920".into());
    }

    let (major, minor, echo) = dev.get_protocol_version()?;
    println!("HID++ protocol: {major}.{minor} (ping echo 0x{echo:02x})");

    let ffb = ForceFeedback::new(&dev)?;
    println!("ForceFeedback feature index: 0x{:02x}", ffb.feature_index());

    let info = ffb.get_info()?;
    println!("Raw effect-slot count: {}", info.raw_slot_count);

    let (gain, boost) = ffb.get_global_gains()?;
    println!("Global gain: 0x{gain:04x}; boost: 0x{boost:04x}");

    let aperture = ffb.get_aperture()?;
    println!("Rotation aperture reported by wheel: {aperture} degrees");

    println!("\nPASS: the Mac can exchange HID++ 0x8123 messages with the G920.");
    Ok(())
}
