use std::process::Command;
use std::io;

/// Handles cleanup of Docker containers and resources after tests
pub struct CleanupManager;

impl CleanupManager {
    /// Remove all Redis-related Docker containers and volumes
    pub fn cleanup_resources() -> io::Result<()> {
        println!("Cleaning up Docker resources...");
        
        // Stop and remove containers created by our docker-compose
        let output = Command::new("docker")
            .args(["compose", "down", "--volumes", "--remove-orphans"])
            .output()?;
        
        if !output.status.success() {
            eprintln!("Warning: Docker compose down failed: {}", 
                     String::from_utf8_lossy(&output.stderr));
        }
        
        // Remove any remaining Redis containers
        let _ = Command::new("docker")
            .args(["rm", "-f", "$(docker", "ps", "-aq", "-f", "name=redis-test)"])
            .output();
        
        // Clean up unused Docker images that might be related to tests
        let _ = Command::new("docker")
            .args(["image", "prune", "-f"])
            .output();
        
        println!("Cleanup completed.");
        Ok(())
    }
    
    /// Additional cleanup for specific container names
    pub fn cleanup_container(container_name: &str) -> io::Result<()> {
        let status = Command::new("docker")
            .args(["stop", container_name])
            .status()?;
            
        if status.success() {
            Command::new("docker")
                .args(["rm", "-f", container_name])
                .status()?;
        }
        
        Ok(())
    }
}