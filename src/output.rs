
use std::io::{Result, Write, Stdout,stdout};
use crossterm::{QueueableCommand, cursor::{self, MoveTo}, style::Print, terminal};
use errno::errno;

pub fn editor_draw_rows(stdout: &mut Stdout) -> Result<()> {
   
    for row in 0..24{
        stdout.queue(MoveTo(row, 0))?
        .queue(Print("_".to_string()))?;     
    }
    Ok(())
   
}

pub fn clear_screen(stdout: &mut Stdout) -> Result<()> {
     stdout.queue(terminal::Clear(terminal::ClearType::All))?
    .queue(cursor::MoveTo(0, 0))?
    .flush()
   
}

pub fn editor_refresh_screen() -> Result<()> {
    let mut stdout = stdout();
    clear_screen(&mut stdout)?;
    editor_draw_rows(&mut stdout)?;

    stdout.queue(cursor::MoveTo(0,0))?
    .flush()

}


pub fn die<S: Into<String>>(message: S) {
    let mut stdout = stdout();
    let _ = clear_screen(&mut stdout);
    let _ = terminal::disable_raw_mode();
    eprintln!("{}: {}", message.into(), errno());
}