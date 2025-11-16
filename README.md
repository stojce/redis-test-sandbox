# Redis Test Sandbox

A Docker-based testing environment for Redis operations with GitHub Actions integration. Provides isolated Redis test environments for integration tests, allowing developers to test Redis-dependent code without affecting production instances.

## Features

- Automated Redis instance provisioning in Docker containers
- Test result persistence and cleanup mechanisms
- GitHub Actions workflow integration for continuous testing

## Prerequisites

- Rust toolchain (1.70+)
- Docker daemon running

## Building

```bash
# Clone the repository
cargo build --release
```

## Running

```bash
# Run the sandbox
cargo run

# With logging enabled
RUST_LOG=info cargo run
```

The application will automatically:
1. Start a Redis container using Docker
2. Wait for your test logic (implementation needed)
3. Clean up the container after completion

## Integration with Tests

To integrate with your own tests, you can modify the main function to connect to the Redis instance and run your test suite against it.