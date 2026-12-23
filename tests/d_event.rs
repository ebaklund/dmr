use dmr::game::d_event::{CEvent, D_PopEvent, EventType};
use dmr::game::event::Event;
use std::ffi::c_int;
use std::mem::MaybeUninit;

extern "C" {
    #[link_name = "D_PostKeyDownEvent"]
    fn post_key_down_event(key: c_int, localized_key: c_int, typed_char: c_int);

    #[link_name = "D_InitQuitEvent"]
    fn init_quit_event(event: *mut CEvent);
}

#[test]
fn key_presses_are_delivered_with_key_and_characters() {
    let key = i32::from(b'y');
    let localized_key = i32::from(b'z');
    let typed_char = i32::from(b'Z');
    let mut output = MaybeUninit::<CEvent>::uninit();

    unsafe {
        post_key_down_event(key, localized_key, typed_char);

        let event = D_PopEvent(output.as_mut_ptr());
        assert_eq!(event, output.as_mut_ptr());

        let event = output.assume_init();
        assert_eq!(event.event_type(), Ok(EventType::KeyDown));

        assert_eq!(
            event.try_to_rust(),
            Ok(Event::KeyDown {
                key,
                localized_key,
                typed_char,
            })
        );
        assert!(D_PopEvent(output.as_mut_ptr()).is_null());
    }
}

#[test]
fn quit_events_have_the_quit_type() {
    let mut event = CEvent::from(Event::KeyUp {
        key: i32::from(b'a'),
    });

    unsafe { init_quit_event(&mut event) };

    assert_eq!(event.event_type(), Ok(EventType::Quit));
}
