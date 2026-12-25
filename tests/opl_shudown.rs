use dmr::platform::sound::opl_queue::{OPL_Queue_Create, OPL_Queue_Destroy};
use std::ffi::{c_char, c_int, c_uint, CStr};
use std::process::Command;

const CHILD_PROCESS: &str = "DMR_OPL_SHUTDOWN_CHILD";
const CHILD_COMPLETED: &str = "DMR_OPL_SHUTDOWN_COMPLETED";

enum AudioDriver {
    Dummy,
}

impl AudioDriver {
    fn name(self) -> &'static str {
        match self {
            AudioDriver::Dummy => "dummy",
        }
    }
}

extern "C" {
    #[link_name = "OPL_SDL_Init"]
    fn init_opl(port: c_uint) -> c_int;

    #[link_name = "OPL_SDL_Shutdown"]
    fn shutdown_opl();

    #[link_name = "SDL_GetCurrentAudioDriver"]
    fn current_audio_driver() -> *const c_char;

    static mut opl_io_port: c_int;
}

#[test]
fn new_queue_can_be_destroyed() {
    let queue = OPL_Queue_Create();

    assert!(!queue.is_null());
    OPL_Queue_Destroy(queue);
}

#[test]
fn opl_owned_audio_shuts_down_without_invalid_free() {
    let audio_driver_setting = CStr::from_bytes_with_nul(sdl2_sys::SDL_HINT_AUDIODRIVER)
        .unwrap()
        .to_str()
        .unwrap();

    if std::env::var_os(CHILD_PROCESS).is_none() {
        let output = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("opl_owned_audio_shuts_down_without_invalid_free")
            .arg("--nocapture")
            .env(CHILD_PROCESS, "yes")
            .env(audio_driver_setting, AudioDriver::Dummy.name())
            .output()
            .expect("failed to start OPL shutdown test process");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "OPL shutdown test process failed:\n{stdout}\n{stderr}"
        );
        assert!(stdout.contains(CHILD_COMPLETED));
        return;
    }

    let selected_driver = std::env::var(audio_driver_setting).unwrap();
    assert_eq!(selected_driver, AudioDriver::Dummy.name());

    let driver_before = unsafe { current_audio_driver() };
    assert!(driver_before.is_null());

    let initialized = unsafe {
        let port = opl_io_port as c_uint;
        init_opl(port)
    };
    assert_ne!(initialized, c_int::from(false));

    let driver = unsafe { current_audio_driver() };
    assert!(!driver.is_null());
    let driver = unsafe { CStr::from_ptr(driver) };
    assert_eq!(driver.to_bytes(), AudioDriver::Dummy.name().as_bytes());

    let driver_after = unsafe {
        shutdown_opl();
        current_audio_driver()
    };
    assert!(driver_after.is_null());

    println!("{CHILD_COMPLETED}");
}
