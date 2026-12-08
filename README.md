# TCP Chatroom Server

A multithreaded client-server chatroom application implemented in Rust using TCP/IP sockets, Docker, and an AI-assisted development approach.

This project was developed for the CMPT 352 Computer Networks course at Westminster University, with a focus on network programming, application-layer protocols, concurrency, containerization, and AI prompting as a software development and learning tool.

## AI-Assisted Development

This project was developed using AI prompting as an integral part of the learning and implementation process. Rather than generating a complete solution through a single prompt, the application was built incrementally through an iterative, conversational approach.

The development process involved:

- Breaking down complex protocol requirements into smaller, manageable tasks.
- Designing prompts to guide each implementation stage.
- Understanding the purpose and behavior of generated code.
- Implementing and testing individual functionalities.
- Identifying errors and refining solutions through follow-up prompts.
- Reviewing the implementation against the original protocol specifications.
- Configuring and deploying the application using Docker.

The goal was to explore how AI can support software engineering while maintaining human oversight, critical thinking, and technical understanding.

## Features

- TCP server listening on port 3500
- Multiple simultaneous client connections
- Thread-safe membership management
- Username validation
- Public and private messaging
- Automatic join and departure notifications
- Protocol-specific status codes
- UTF-8 validation
- CRLF message framing
- 8192-byte line limit
- Client disconnection handling
- Docker containerization
- TCP port mapping

## Technologies

- Rust
- Rust Standard Library
- TCP/IP
- Netcat
- Docker
- Git and GitHub
- ChatGPT — AI-assisted development and prompting

## Getting Started

### Prerequisites

- Rust and Cargo for local execution
- Docker Desktop for containerized execution
- Netcat for client connections

### Clone the Repository

```bash
git clone https://github.com/lhs0912/chatroom-server.git
cd chatroom-server
```

### Start the Server Locally

```bash
cargo run
```

### Connect a Client

Open a separate terminal and run:

```bash
nc -c 127.0.0.1 3500
```

Multiple clients can connect using separate terminal windows.

## Available Commands

| Command | Description |
|---|---|
| `JOIN username` | Join the chatroom |
| `PUBLIC message` | Send a message to all members |
| `PRIVATE username message` | Send a message to a specific user |
| `EXIT` | Leave the chatroom and close the connection |

## Status Codes

| Code | Description |
|---|---|
| 100 | Successfully joined the chatroom |
| 101 | Username already in use |
| 102 | Username exceeds 16 characters |
| 103 | Username contains invalid characters |
| 104 | Username is missing or empty |
| 200 | Successfully exited the chatroom |
| 300 | Public message accepted for delivery |
| 301 | Public message exceeds 1000 characters |
| 400 | Private message accepted for delivery |
| 401 | Recipient not found |
| 402 | Private message exceeds 1000 characters |
| 403 | Invalid recipient username |
| 500 | Invalid command, message, encoding, or connection state |

## Example

```text
JOIN Alice
100
JOINED Alice

PUBLIC Hello everyone
300
PUBLIC Alice Hello everyone

EXIT
200
```

## Technical Implementation

The server uses `TcpListener` and `TcpStream` to manage TCP connections. Each client connection is handled in a separate thread, allowing multiple users to communicate simultaneously.

Shared membership is managed using a `HashMap` protected by `Arc` and `Mutex`. Individual client writers are synchronized to prevent concurrent writes from interleaving.

Incoming data is processed using a buffered reader. Commands are identified using CRLF (`\r\n`) delimiters and validated according to the application-layer protocol.

The server maintains individual connection states, validates commands and usernames, manages membership, and distributes public and private messages to the appropriate recipients.

## Docker Deployment

The chatroom server can run inside a Docker container, providing an isolated and portable execution environment.

The Docker image contains the Rust application and the environment required to compile and execute the server.

### Build the Docker Image

Make sure Docker Desktop is running. From the project directory, execute:

```bash
docker build -t chatroom-server .
```

### Run the Container

Stop any locally running instance of the server before starting the container to avoid port conflicts.

```bash
docker run --name ChatServer -d -p 3500:3500 chatroom-server
```

The `-p 3500:3500` argument maps port 3500 on the host machine to port 3500 inside the container.

### Verify the Running Container

```bash
docker ps
```

### Connect to the Server

Open a separate terminal and run:

```bash
nc -c 127.0.0.1 3500
```

Clients interact with the containerized server using the same application-layer protocol as the locally running server.

### View Server Logs

```bash
docker logs ChatServer
```

To monitor server activity in real time:

```bash
docker logs -f ChatServer
```

### Stop the Container

```bash
docker stop ChatServer
```

### Restart the Container

```bash
docker start ChatServer
```

### Docker Networking and Isolation

Docker deployment demonstrates application containerization, process isolation, and TCP port mapping between the host operating system and the container.

Running the server inside a container provides an additional layer of isolation compared to executing the application directly on the host operating system.

## Project Structure

```text
chatroom/
├── src/
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── .dockerignore
├── .gitignore
└── README.md
```

## Learning Objectives

- AI prompting and iterative development
- AI-assisted debugging
- Critical evaluation of AI-generated code
- Socket programming
- Application-layer protocol implementation
- Multithreading and concurrency
- Shared state management
- Message parsing and validation
- Network communication and error handling
- Application containerization and isolation
- Docker image creation and container deployment
- Docker networking and TCP port mapping
- Version control using Git and GitHub

## Project Status

Core protocol features have been implemented, including membership management, public messaging, private messaging, and protocol-specific status codes.

The application has been successfully built into a Docker image and deployed as a running container.

JOIN, PUBLIC, and EXIT commands have been successfully tested through Netcat. Additional edge-case, concurrency, and multi-client container testing is pending.

## Author

**Larissa Helena Silveira**

Computer Science — Westminster University

CMPT 352 — Computer Networks
