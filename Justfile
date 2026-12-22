
run:
    clear
    cargo run -- --iwad doom-wad-shareware-1.9.fixed/doom1.wad

rerun:
    clear
    cargo clean
    just run

build:
    clear
    cargo build

rebuild:
    clear
    cargo clean
    just build
