
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::Result;

mod keyboard;
mod input;
mod output;
use input::*;
use output::*;

fn main() -> Result<()> {    
    enable_raw_mode()?;
    loop {
        if editor_refresh_screen().is_err() {
            die("unable to refesh the screen: {}")
        }
        if editor_process_keypress() {
            break;
        }
    }
    disable_raw_mode()?;
    Ok(())
}
