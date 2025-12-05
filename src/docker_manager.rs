use std::process::{Command, Output};
use std::io;

pub struct DockerManager;

impl DockerManager {
    pub fn up() -> io::Result<Output> {
        Command::new("docker")
            .args(&["compose", "up", "-d"])
            .output()
    }

    pub fn down() -> io::Result<Output> {
        Command::new("docker")
            .args(&["compose", "down"])
            .output()
    }

    pub fn is_running(container_name: &str) -> bool {
        match Command::new("docker")
            .args(&["ps", "--filter", &format!("name={}", container_name), "--format", "{{.Names}}"])
            .output() {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                stdout.contains(container_name)
            }
            Err(_) => false,
        }
    }
}
