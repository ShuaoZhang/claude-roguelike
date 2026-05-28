use std::path::PathBuf;
use tokio::io::AsyncBufReadExt;
use tokio::net::UnixListener;
use tokio::sync::mpsc;

use super::GameEvent;

pub struct EventServer {
    socket_path: PathBuf,
}

impl EventServer {
    pub fn new(socket_path: PathBuf) -> Self {
        Self { socket_path }
    }

    pub async fn listen(
        &self,
        tx: mpsc::UnboundedSender<GameEvent>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.socket_path.exists() {
            std::fs::remove_file(&self.socket_path)?;
        }

        let listener = UnixListener::bind(&self.socket_path)?;

        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        let reader = tokio::io::BufReader::new(stream);
                        let mut lines = reader.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            if let Ok(event) = serde_json::from_str::<GameEvent>(&line) {
                                let is_shutdown = matches!(event, GameEvent::Shutdown { .. });
                                let _ = tx.send(event);
                                if is_shutdown {
                                    return;
                                }
                            }
                        }
                    });
                }
                Err(_) => continue,
            }
        }
    }

    pub fn cleanup(&self) {
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

impl Drop for EventServer {
    fn drop(&mut self) {
        self.cleanup();
    }
}
