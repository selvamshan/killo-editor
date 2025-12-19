use crossterm::terminal;
use errno::errno;

pub fn die<S: Into<String>>(message: S) {
    let _ = terminal::disable_raw_mode();
    eprintln!("{}: {}", message.into(), errno());
}
