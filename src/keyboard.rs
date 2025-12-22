use crossterm::event::KeyEvent;
use crossterm::event::{Event::Key, read};

use crate::output::die;

pub fn editor_read_key() -> Result<KeyEvent, ()> {
    loop {
        if let Ok(event) = read() {
            if let Key(key_event) = event {
                return Ok(key_event);
            } else {
                return Err(());
            }
        } else {
            die("read fail");
            return Err(());
        }
    }
}
