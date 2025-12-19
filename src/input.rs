use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::keyboard::*;

pub fn editor_process_keypress() -> bool {
    let c = editor_read_key();
    match c {
        Ok(KeyEvent {
            code: KeyCode::Char('q'),
            modifiers: KeyModifiers::CONTROL,
            kind: KeyEventKind::Press,
            state: _,
        }) => true,
        _ => false,
    }
}
