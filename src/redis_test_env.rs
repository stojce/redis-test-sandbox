// Redis test environment manager
use crate::docker_manager::DockerManager;
use crate::redis_client::RedisTestClient;
use std::error::Error;
use std::thread;
use std::time::Duration;

pub struct RedisTestEnvironment {
    docker_manager: DockerManager,
    redis_client: Option<RedisTestClient>,
    container_name: String,
}

impl RedisTestEnvironment {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let docker_manager = DockerManager::new();
        let container_name = format!("redis-test-{}", uuid::Uuid::new_v4().to_string());
        
        Ok(RedisTestEnvironment {
            docker_manager,
            redis_client: None,
            container_name,
        })
    }

    pub fn setup(&mut self) -> Result<(), Box<dyn Error>> {
        // Start Redis container
        self.docker_manager.start_redis_container(&self.container_name)?;
        
        // Wait for Redis to be ready
        thread::sleep(Duration::from_secs(2));
        
        // Create Redis client
        let redis_url = format!("redis://localhost:6379/0");
        let mut client = RedisTestClient::new(&redis_url)?;
        
        // Retry connection establishment up to 5 times
        let mut attempts = 0;
        while !client.test_connection() && attempts < 5 {
            thread::sleep(Duration::from_millis(1000));
            attempts += 1;
        }
        
        if !client.test_connection() {
            return Err("Failed to connect to Redis after multiple attempts".into());
        }
        
        self.redis_client = Some(client);
        Ok(())
    }

    pub fn get_client(&mut self) -> Option<&mut RedisTestClient> {
        self.redis_client.as_mut()
    }

    pub fn cleanup(&self) -> Result<(), Box<dyn Error>> {
        self.docker_manager.stop_and_remove_container(&self.container_name)
    }
}