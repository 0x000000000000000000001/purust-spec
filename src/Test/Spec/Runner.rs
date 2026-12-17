use std::io::Write;

pub fn exit(code: i32) {
    // Flush the reporters' output before terminating the process.
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(code);
}
