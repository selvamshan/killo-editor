
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::Result;


mod error;
mod input;
mod keyboard;

use input::*;

fn main() -> Result<()> {    
    enable_raw_mode()?;
    loop {
        if editor_process_keypress() {
            break;
        }
    }
    disable_raw_mode()?;
    Ok(())
}
