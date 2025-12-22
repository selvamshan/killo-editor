use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::Result;

mod editor;
//mod input;
//mod keyboard;
//mod output;

//use input::*;
//use output::*;
use editor::*;

fn main() -> Result<()> {
    enable_raw_mode()?;
    let editor = Editor::new()?;
    loop {
        if editor.editor_refresh_screen().is_err() {
            editor.die("unable to refesh the screen: {}")
        }
        if editor.editor_process_keypress() {
            break;
        }
    }
    disable_raw_mode()?;
    Ok(())
}
