pub fn dispatch_event<T>(
    event: &mut T,
    menu: impl FnOnce(&mut T) -> bool,
    game: impl FnOnce(&mut T),
) {
    if !menu(event) {
        game(event);
    }
}
