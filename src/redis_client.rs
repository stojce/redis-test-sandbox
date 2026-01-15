use redis::{Client, Connection, RedisResult};
use std::time::Duration;

#[derive(Debug)]
pub struct RedisConnectionManager {
    client: Client,
}

impl RedisConnectionManager {
    pub fn new(redis_url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::open(redis_url)?;
        Ok(RedisConnectionManager { client })
    }

    pub fn get_connection(&self) -> RedisResult<Connection> {
        self.client.get_connection()
    }

    pub fn get_connection_with_timeout(
        &self,
        timeout: Duration,
    ) -> RedisResult<Connection> {
        self.client.get_connection_with_timeout(timeout)
    }

    pub fn is_available(&self) -> bool {
        match self.get_connection() {
            Ok(mut conn) => {
                redis::cmd("PING")
                    .query::<String>(&mut conn)
                    .is_ok()
            }
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::redis_test_env::RedisTestEnvironment;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_redis_connection_manager() {
        let env = RedisTestEnvironment::new();
        let _guard = env.setup().expect("Failed to setup test environment");
        
        // Wait a moment for Redis to be ready
        thread::sleep(Duration::from_secs(2));
        
        let manager = RedisConnectionManager::new("redis://127.0.0.1:6389/").unwrap();
        assert!(manager.is_available());
        
        let conn = manager.get_connection();
        assert!(conn.is_ok());
    }
}
