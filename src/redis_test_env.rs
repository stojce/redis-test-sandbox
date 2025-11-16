use anyhow::Result;
docker_api::api::*;
use docker_api::Docker;
use log::{debug, info};
use std::collections::HashMap;

pub struct RedisTestEnvironment {
    docker: Docker,
    container_id: Option<String>,
}

impl RedisTestEnvironment {
    pub fn new(docker: Docker) -> Self {
        RedisTestEnvironment {
            docker,
            container_id: None,
        }
    }

    pub async fn start_redis(&mut self) -> Result<String> {
        let config = Config {
            image: Some("redis:7-alpine".to_string()),
            host_config: Some(HostConfig {
                port_bindings: Some({
                    let mut ports = HashMap::new();
                    ports.insert("6379/tcp".to_string(), Some(vec![PortBinding {
                        host_ip: Some("127.0.0.1".to_string()),
                        host_port: Some("63790".to_string()),
                    }]));
                    ports
                }),
                ..Default::default()
            }),
            exposed_ports: Some({
                let mut ports = HashMap::new();
                ports.insert("6379/tcp".to_string(), HashMap::new());
                ports
            }),
            ..Default::default()
        };

        let opts = CreateContainerOptions {
            name: "redis-test-container",
        };

        let container = self.docker.containers().create(&opts, config).await?;
        
        self.container_id = Some(container.id.clone());
        
        container.start().await?;
        
        info!("Started Redis container: {}", container.id);
        
        Ok(container.id)
    }

    pub async fn get_connection_url(&self) -> Option<String> {
        self.container_id.as_ref().map(|id| {
            format!("redis://127.0.0.1:63790")
        })
    }
}
