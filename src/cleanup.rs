use anyhow::Result;
docker_api::Docker;
use log::{debug, error, info};

pub async fn cleanup_container(docker: &Docker, container_id: &str) -> Result<()> {
    let containers = docker.containers();
    let container = containers.get(container_id);
    
    // Stop the container
    match container.stop(None).await {
        Ok(_) => debug!("Container {} stopped", container_id),
        Err(e) => error!("Failed to stop container {}: {}", container_id, e),
    }
    
    // Remove the container
    match container.delete().await {
        Ok(_) => info!("Container {} removed", container_id),
        Err(e) => error!("Failed to remove container {}: {}", container_id, e),
    }
    
    Ok(())
}

pub async fn cleanup_by_label(docker: &Docker, label: &str) -> Result<()> {
    use docker_api::opts::ContainerListOpts;
    
    let opts = ContainerListOpts::builder()
        .filter([("label", label)])
        .build();
    
    let containers = docker.containers().list(&opts).await?;
    
    for container in containers {
        match cleanup_container(docker, &container.id).await {
            Ok(_) => {},
            Err(e) => error!("Failed to cleanup container {}: {}", container.id, e),
        }
    }
    
    Ok(())
}