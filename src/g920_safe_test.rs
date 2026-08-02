use g923_mac_ffb::ffb::ForceFeedback;
use g923_mac_ffb::hidpp::{HidppDevice, WheelModel};
use hidapi::HidApi;
use std::error::Error;
use std::thread;
use std::time::Duration;

const SAFE_MAGNITUDE: i16 = 500; // About 1.5% of the signed 16-bit range.
const PERIOD_MS: u16 = 50; // 20 Hz gentle vibration.
const TEST_DURATION_SECS: u64 = 2;

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().nth(1).as_deref() != Some("--run") {
        println!("G920 guarded low-force test");
        println!("Nothing was sent to the wheel.");
        println!("Mount the wheel securely, keep hands clear, then rerun with --run.");
        return Ok(());
    }

    println!("Starting guarded G920 low-force test...");
    let api = HidApi::new()?;
    let dev = HidppDevice::open(&api)?;
    if dev.model() != WheelModel::G920 {
        return Err("Refusing to run: detected wheel is not a G920".into());
    }

    let ffb = ForceFeedback::new(&dev)?;
    ffb.reset_all()?;

    let test_result = (|| -> Result<(), Box<dyn Error>> {
        let slot = ffb.upload_periodic_sine(SAFE_MAGNITUDE, PERIOD_MS, 0)?;
        println!("Effect started in slot {slot}; a very gentle buzz may be felt.");
        thread::sleep(Duration::from_secs(TEST_DURATION_SECS));
        ffb.stop(slot)?;
        ffb.destroy(slot)?;
        Ok(())
    })();

    // Best-effort fail-safe cleanup, including when the inner test errors.
    let _ = ffb.reset_all();
    test_result?;
    println!("Test complete; all effects reset.");
    Ok(())
}
