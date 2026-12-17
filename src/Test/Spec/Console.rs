use std::io::Write;

pub fn write(message: &str) {
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(message.as_bytes());
    let _ = stdout.flush();
}
