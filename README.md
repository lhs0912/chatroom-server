# TCP Chatroom Server

A multithreaded client-server chatroom application implemented in Rust using TCP/IP sockets and an AI-assisted development approach.

This project was developed for the CMPT 352 Computer Networks course at Westminster University, with a focus on network programming, application-layer protocols, concurrency, and AI prompting as a software development and learning tool.

## AI-Assisted Development

This project was developed using AI prompting as an integral part of the learning and implementation process. Rather than generating a complete solution through a single prompt, the application was built incrementally through an iterative, conversational approach.

The development process involved:

- Breaking down complex protocol requirements into smaller, manageable tasks.
- Designing prompts to guide each implementation stage.
- Understanding the purpose and behavior of generated code.
- Implementing and testing individual functionalities.
- Identifying errors and refining solutions through follow-up prompts.
- Reviewing the implementation against the original protocol specifications.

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
- Client disconnection handling

## Technologies

- Rust
- TCP/IP
- Netcat
- Rust Standard Library
- ChatGPT — AI-assisted development and prompting

## Getting Started

### Start the Server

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

The server uses `TcpListener` and `TcpStream` to manage TCP connections. Each client connection is handled in a separate thread.

Shared membership is managed using a `HashMap` protected by `Arc` and `Mutex`. Individual client writers are synchronized to prevent concurrent writes from interleaving.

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

## Project Status

Core protocol features have been implemented. Additional edge-case and concurrency testing is pending.

## Author

Larissa Helena Silveira

Computer Science — Westminster University
