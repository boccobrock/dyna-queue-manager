# Rust Queue Manager

This is a Rust application that can make HTTP calls to the dyna-queue-manager server running on localhost:3000 to create queues.

## Features

- Makes HTTP requests to the queue endpoint
- Creates multiple queues with different names
- Handles both regular and FIFO queues
- Uses the correct format as specified in the parent application

## Usage

To run the application:

```bash
cargo run
```

This will create several queues on the server:
- queue-1
- queue-2  
- my-fifo-queue.fifo
- another-queue
- test-queue.fifo

## Requirements

- The dyna-queue-manager server must be running on localhost:3000
- Rust toolchain with Cargo installed