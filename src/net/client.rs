use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use super::GameEvent;

pub fn send_event(socket_path: &Path, event: &GameEvent) -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(socket_path)?;
    stream.set_write_timeout(Some(Duration::from_millis(30)))?;

    let json = serde_json::to_string(event)?;
    writeln!(stream, "{}", json)?;
    stream.flush()?;
    Ok(())
}

pub fn send_event_best_effort(event: &GameEvent) {
    let socket_path = super::default_socket_path();
    let _ = send_event(&socket_path, event);
}
