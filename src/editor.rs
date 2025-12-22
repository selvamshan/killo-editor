use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::event::{Event::Key, read};
use crossterm::{
    QueueableCommand,
    cursor,
    style::Print,
    terminal,
};

use std::io::{Result, Stdout, Write, stdout};
use errno::errno;

//use crate::keyboard::*;

pub struct Editor {
    width: u16,
    height: u16,
}

impl Editor {
    pub fn new() -> Result<Self> {
        let (columns, rows) = crossterm::terminal::size()?;
        Ok(Self {
            width: columns,
            height: rows,
        })
    }

    pub fn editor_process_keypress(&self) -> bool {
        let c = self.editor_read_key();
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

    pub fn editor_draw_rows(&self, stdout: &mut Stdout) -> Result<()> {
        for row in 0..self.height {
            stdout
                .queue(cursor::MoveTo(row, 0))?
                .queue(Print("_".to_string()))?;
        }
        Ok(())
    }

    pub fn clear_screen(&self, stdout: &mut Stdout) -> Result<()> {
        stdout
            .queue(terminal::Clear(terminal::ClearType::All))?
            .queue(cursor::MoveTo(0, 0))?
            .flush()
    }

    pub fn editor_refresh_screen(&self) -> Result<()> {
        let mut stdout = stdout();
        self.clear_screen(&mut stdout)?;
        self.editor_draw_rows(&mut stdout)?;

        stdout.queue(cursor::MoveTo(0, 0))?.flush()
    }

    pub fn die<S: Into<String>>(&self, message: S) {
        let mut stdout = stdout();
        let _ = self.clear_screen(&mut stdout);
        let _ = terminal::disable_raw_mode();
        eprintln!("{}: {}", message.into(), errno());
    }

    pub fn editor_read_key(&self) -> Result<KeyEvent> {
        loop {
            if let Ok(event) = read() {
                if let Key(key_event) = event {
                    return Ok(key_event);
                } 
            } else {
                self.die("read fail");                
            }
        }
    }
}