// Redis client implementation for testing
use redis::{Client, Connection};
use std::time::Duration;

pub struct RedisClient {
    client: Client,
    connection: Option<Connection>,
}

impl RedisClient {
    pub fn new(url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::open(url)?;
        Ok(RedisClient {
            client,
            connection: None,
        })
    }

    pub fn get_connection(&mut self) -> Result<&mut Connection, Box<dyn std::error::Error>> {
        if self.connection.is_none() {
            self.connection = Some(self.client.get_connection()?);
            // Set connection timeout to prevent hanging connections
            if let Some(ref mut conn) = self.connection {
                redis::cmd("CLIENT")
                    .arg("SETNAME")
                    .arg("redis_test_sandbox")
                    .query::<()>(&*conn)
                    .ok();
            }
        }
        
        match self.connection.as_mut() {
            Some(conn) => Ok(conn),
            None => Err("Failed to establish connection".into()),
        }
    }

    pub fn ping(&mut self) -> Result<String, Box<dyn std::error::Error>> {
        let conn = self.get_connection()?;
        let result: String = redis::cmd("PING").query(conn)?;
        Ok(result)
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.get_connection()?;
        redis::cmd("SET").arg(key).arg(value).query(conn)?;
        Ok(())
    }

    pub fn get(&mut self, key: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let conn = self.get_connection()?;
        let result: Option<String> = redis::cmd("GET").arg(key).query(conn)?;
        Ok(result)
    }

    pub fn cleanup(&mut self) {
        // Close the connection explicitly to prevent resource leaks
        if let Some(_) = self.connection.take() {
            // Connection will be dropped when it goes out of scope
        }
    }
}

impl Drop for RedisClient {
    fn drop(&mut self) {
        self.cleanup();
    }
}