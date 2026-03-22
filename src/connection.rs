//! Irfan connection — Unix socket and TCP HTTP client.

use crate::error::TanurError;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::path::PathBuf;

/// Transport type for connecting to Irfan.
#[derive(Debug, Clone)]
pub enum Transport {
    /// Unix domain socket (default, local).
    Unix { path: PathBuf },
    /// TCP connection (remote Irfan).
    Tcp { host: String, port: u16 },
}

/// Connection to an Irfan server.
pub struct IrfanConnection {
    transport: Transport,
    client: reqwest::Client,
    base_url: String,
}

impl IrfanConnection {
    /// Connect via Unix socket.
    pub fn unix(path: PathBuf) -> Self {
        Self {
            transport: Transport::Unix { path: path.clone() },
            client: reqwest::Client::new(),
            base_url: format!("http://localhost"),
        }
    }

    /// Connect via TCP.
    pub fn tcp(host: &str, port: u16) -> Self {
        Self {
            transport: Transport::Tcp {
                host: host.to_string(),
                port,
            },
            client: reqwest::Client::new(),
            base_url: format!("http://{}:{}", host, port),
        }
    }

    /// Auto-detect: try Unix socket first, then TCP fallback.
    pub fn auto_connect(socket_path: PathBuf, tcp_fallback: Option<String>) -> Self {
        if socket_path.exists() {
            Self::unix(socket_path)
        } else if let Some(addr) = tcp_fallback {
            let parts: Vec<&str> = addr.splitn(2, ':').collect();
            let host = parts.first().unwrap_or(&"127.0.0.1");
            let port: u16 = parts.get(1).and_then(|p| p.parse().ok()).unwrap_or(8420);
            Self::tcp(host, port)
        } else {
            // Default to TCP localhost
            Self::tcp("127.0.0.1", 8420)
        }
    }

    /// Check if the connection to Irfan is healthy.
    pub async fn is_healthy(&self) -> bool {
        self.get::<serde_json::Value>("/health").await.is_ok()
    }

    /// GET request to Irfan.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, TanurError> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| TanurError::Request(e.to_string()))?;

        resp.json()
            .await
            .map_err(|e| TanurError::Request(e.to_string()))
    }

    /// POST request to Irfan.
    pub async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, TanurError> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .client
            .post(&url)
            .json(body)
            .send()
            .await
            .map_err(|e| TanurError::Request(e.to_string()))?;

        resp.json()
            .await
            .map_err(|e| TanurError::Request(e.to_string()))
    }

    /// DELETE request to Irfan.
    pub async fn delete(&self, path: &str) -> Result<(), TanurError> {
        let url = format!("{}{}", self.base_url, path);
        self.client
            .delete(&url)
            .send()
            .await
            .map_err(|e| TanurError::Request(e.to_string()))?;
        Ok(())
    }

    /// Get the transport type.
    pub fn transport(&self) -> &Transport {
        &self.transport
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_connect_tcp_fallback() {
        let conn = IrfanConnection::auto_connect(
            PathBuf::from("/nonexistent/socket"),
            Some("10.0.0.1:8420".to_string()),
        );
        match conn.transport() {
            Transport::Tcp { host, port } => {
                assert_eq!(host, "10.0.0.1");
                assert_eq!(*port, 8420);
            }
            _ => panic!("expected TCP transport"),
        }
    }

    #[test]
    fn tcp_base_url() {
        let conn = IrfanConnection::tcp("192.168.1.100", 8420);
        assert_eq!(conn.base_url, "http://192.168.1.100:8420");
    }
}
