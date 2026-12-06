// Always suppress the Windows console window for the desktop binary (unit tests run via lib.rs).
#![windows_subsystem = "windows"]

fn main() {
    fetcher_lib::run()
}
