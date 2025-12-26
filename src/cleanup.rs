use std::process::Command;
use log::{info, warn, error};

pub struct CleanupManager {
    pub active_containers: Vec<String>,
    pub volumes_to_remove: Vec<String>,
}

impl CleanupManager {
    pub fn new() -> Self {
        CleanupManager {
            active_containers: Vec::new(),
            volumes_to_remove: Vec::new(),
        }
    }

    pub fn register_container(&mut self, container_id: String) {
        self.active_containers.push(container_id);
    }

    pub fn register_volume(&mut self, volume_name: String) {
        self.volumes_to_remove.push(volume_name);
    }

    pub fn cleanup_all(&self) {
        info!("Starting cleanup of {} containers", self.active_containers.len());
        
        // Stop and remove containers
        for container_id in &self.active_containers {
            if let Err(e) = self.cleanup_container(container_id) {
                warn!("Failed to cleanup container {}: {}", container_id, e);
            }
        }
        
        // Remove volumes
        for volume_name in &self.volumes_to_remove {
            if let Err(e) = self.remove_volume(volume_name) {
                warn!("Failed to remove volume {}: {}", volume_name, e);
            }
        }
        
        info!("Cleanup completed");
    }

    fn cleanup_container(&self, container_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Stop the container first
        let output = Command::new("docker")
            .args(&["stop", container_id])
            .output()?;

        if !output.status.success() {
            warn!("Failed to stop container {}: {}", container_id, String::from_utf8_lossy(&output.stderr));
        }

        // Remove the container
        let output = Command::new("docker")
            .args(&["rm", container_id])
            .output()?;

        if output.status.success() {
            info!("Successfully removed container: {}", container_id);
        } else {
            warn!("Failed to remove container {}: {}", container_id, String::from_utf8_lossy(&output.stderr));
        }

        Ok(())
    }

    fn remove_volume(&self, volume_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["volume", "rm", volume_name])
            .output()?;

        if output.status.success() {
            info!("Successfully removed volume: {}", volume_name);
        } else {
            warn!("Failed to remove volume {}: {}", volume_name, String::from_utf8_lossy(&output.stderr));
        }

        Ok(())
    }
}

impl Drop for CleanupManager {
    fn drop(&mut self) {
        self.cleanup_all();
    }
}