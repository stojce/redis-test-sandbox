// Redis client implementation
use redis::{Client, Connection, RedisResult};
use std::time::Duration;

pub struct RedisTestClient {
    client: Client,
    connection: Option<Connection>,
}

impl RedisTestClient {
    pub fn new(redis_url: &str) -> RedisResult<Self> {
        let client = Client::open(redis_url)?;
        Ok(RedisTestClient {
            client,
            connection: None,
        })
    }

    pub fn get_connection(&mut self) -> RedisResult<&mut Connection> {
        if self.connection.is_none() {
            self.connection = Some(self.client.get_connection()?);
        }
        
        // Set connection timeout to prevent hanging
        if let Some(conn) = &mut self.connection {
            conn.set_read_timeout(Some(Duration::from_secs(5)))?;
            conn.set_write_timeout(Some(Duration::from_secs(5)))?;
        }
        
        match &mut self.connection {
            Some(conn) => Ok(conn),
            None => Err(redis::RedisError::from((
                redis::ErrorKind::IoError,
                "Failed to establish connection",
            ))),
        }
    }

    pub fn test_connection(&mut self) -> bool {
        match self.get_connection() {
            Ok(conn) => {
                let result: Result<String, _> = redis::cmd("PING").query(conn);
                result.is_ok()
            }
            Err(_) => false,
        }
    }
}

impl Drop for RedisTestClient {
    fn drop(&mut self) {
        // Ensure connection is properly closed when the client is dropped
        self.connection = None;
    }
}