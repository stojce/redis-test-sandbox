use anyhow::Result;
use docker_api::Docker;
use log::{info, warn};
use std::time::Duration;
use tokio::time::sleep;

mod redis_test_env;
mod cleanup;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    info!("Starting Redis Test Sandbox");
    
    let docker = Docker::new("unix:///var/run/docker.sock")?;
    
    // Create a Redis container for testing
    let mut test_env = redis_test_env::RedisTestEnvironment::new(docker);
    let container_id = test_env.start_redis().await?;
    
    info!("Redis container started: {}", container_id);
    
    // Run tests would go here
    sleep(Duration::from_secs(5)).await; // Simulate test execution
    
    // Cleanup
    if let Err(e) = test_env.cleanup().await {
        warn!("Error during cleanup: {}", e);
    }
    
    info!("Redis Test Sandbox completed");
    Ok(())
}