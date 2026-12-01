use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

type ClientWriter = Arc<Mutex<TcpStream>>;
type Members = Arc<Mutex<HashMap<String, ClientWriter>>>;

// Send a line to a client
fn send_line(writer: &ClientWriter, line: &str) {
    let response = format!("{}\r\n", line);

    let mut stream = writer.lock().unwrap();

    if let Err(e) = stream.write_all(response.as_bytes()) {
        println!("Error sending line: {}", e);
    }
}

// Send a status code
fn send_status(writer: &ClientWriter, status: u16) {
    send_line(writer, &status.to_string());

    println!("Status reply: {}", status);
}

// Send a message to all members
fn broadcast(room: &HashMap<String, ClientWriter>, message: &str) {
    for writer in room.values() {
        send_line(writer, message);
    }
}

// Remove a user from the chatroom
fn remove_user(username: &mut Option<String>, members: &Members) {
    if let Some(name) = username.take() {
        let mut room = members.lock().unwrap();

        room.remove(&name);

        let announcement = format!("LEFT {}", name);

        broadcast(&room, &announcement);

        println!("User removed: {}", name);
        println!("Current members: {:?}", room.keys());
    }
}

// Process commands received from a client
fn process_command(
    line: &str,
    username: &mut Option<String>,
    members: &Members,
    writer: &ClientWriter,
) -> bool {
    let (command, argument) = line.split_once(' ').unwrap_or((line, ""));

    match command {
        // JOIN
        "JOIN" => {
            if username.is_some() {
                send_status(writer, 500);
            } else if argument.is_empty() {
                send_status(writer, 104);
            } else if argument.chars().count() > 16 {
                send_status(writer, 102);
            } else if !argument.chars().all(|c| c.is_ascii_alphanumeric()) {
                send_status(writer, 103);
            } else {
                let mut room = members.lock().unwrap();

                if room.contains_key(argument) {
                    send_status(writer, 101);
                } else {
                    room.insert(argument.to_string(), writer.clone());

                    *username = Some(argument.to_string());

                    send_status(writer, 100);

                    let announcement = format!("JOINED {}", argument);

                    broadcast(&room, &announcement);

                    println!("Current members: {:?}", room.keys());
                }
            }
        }

        // EXIT
        "EXIT" if line == "EXIT" => {
            remove_user(username, members);

            send_status(writer, 200);

            return false;
        }

        // PUBLIC
        "PUBLIC" => {
            if let Some(name) = username.as_ref() {
                if argument.contains('\r') || argument.contains('\n') {
                    send_status(writer, 500);
                } else if argument.chars().count() > 1000 {
                    send_status(writer, 301);
                } else {
                    let room = members.lock().unwrap();

                    send_status(writer, 300);

                    let message = format!("PUBLIC {} {}", name, argument);

                    broadcast(&room, &message);
                }
            } else {
                send_status(writer, 500);
            }
        }

        // PRIVATE
        "PRIVATE" => {
            if let Some(name) = username.as_ref() {
                let (recipient, message) = argument.split_once(' ').unwrap_or((argument, ""));

                if recipient.is_empty()
                    || recipient.chars().count() > 16
                    || !recipient.chars().all(|c| c.is_ascii_alphanumeric())
                {
                    send_status(writer, 403);
                } else if message.contains('\r') || message.contains('\n') {
                    send_status(writer, 500);
                } else if message.chars().count() > 1000 {
                    send_status(writer, 402);
                } else {
                    let room = members.lock().unwrap();

                    if let Some(recipient_writer) = room.get(recipient) {
                        send_status(writer, 400);

                        let private_message = format!("PRIVATE {} {}", name, message);

                        send_line(recipient_writer, &private_message);
                    } else {
                        send_status(writer, 401);
                    }
                }
            } else {
                send_status(writer, 500);
            }
        }

        // Invalid command
        _ => {
            println!("Invalid command");

            send_status(writer, 500);
        }
    }

    true
}

// Handle an individual client connection
fn handle_client(stream: TcpStream, members: Members) {
    println!("Client connected: {:?}", stream.peer_addr());

    println!("Current members: {:?}", members.lock().unwrap().keys());

    let writer = match stream.try_clone() {
        Ok(socket) => Arc::new(Mutex::new(socket)),

        Err(e) => {
            println!("Error cloning stream: {}", e);
            return;
        }
    };

    let mut reader = BufReader::new(stream);
    let mut buffer = Vec::new();
    let mut byte = [0u8; 1];

    let mut username: Option<String> = None;

    loop {
        match reader.read(&mut byte) {
            // Client disconnected
            Ok(0) => {
                println!("Client disconnected");
                break;
            }

            // Received data
            Ok(_) => {
                buffer.push(byte[0]);

                // Check for CRLF
                if buffer.ends_with(b"\r\n") {
                    match std::str::from_utf8(&buffer[..buffer.len() - 2]) {
                        Ok(command) => {
                            println!("Received command: {}", command);

                            let keep_connected =
                                process_command(command, &mut username, &members, &writer);

                            if !keep_connected {
                                break;
                            }
                        }

                        // Invalid UTF-8
                        Err(_) => {
                            println!("Invalid UTF-8");

                            send_status(&writer, 500);
                        }
                    }

                    buffer.clear();

                // Maximum line length
                } else if buffer.len() >= 8192 {
                    println!("Maximum line length exceeded");

                    break;
                }
            }

            Err(e) => {
                println!("Error reading: {}", e);
                break;
            }
        }
    }

    // Remove user after disconnection
    remove_user(&mut username, &members);
}

// Start the TCP server
fn main() {
    let listener = TcpListener::bind("0.0.0.0:3500").expect("Failed to bind");

    println!("Server listening on port 3500");

    let members: Members = Arc::new(Mutex::new(HashMap::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let members_clone = Arc::clone(&members);

                thread::spawn(move || {
                    handle_client(stream, members_clone);
                });
            }

            Err(e) => {
                println!("Connection failed: {}", e);
            }
        }
    }
}
