use std::io::{self, Read, Write};
use std::net::TcpStream;

use crate::room::Room;
use crate::ui::{CLEAR_SCREEN, header};

struct Session {
    stream: TcpStream,
    name: String,
}

/// The whole life of a client: name, join, chat, leave
pub fn run(stream: TcpStream, room: &Room) -> io::Result<()> {
    let session = Session::new(stream)?;

    if let Err(e) = room.join(&session.name, session.stream.try_clone()?) {
        return send(&session.stream, &format!("\nConnection refused: {e}\n"));
    }

    // No `?` here: the user must always leave the room
    let result = session.chat(room);
    room.leave(&session.name);
    result
}

impl Session {

    fn new(mut stream: TcpStream) -> io::Result<Session> {
        let mut buffer = [0u8; 1024];

        send(&stream, "Welcome !\n\nPlease enter your name: ")?;

        let n = stream.read(&mut buffer)?;
        let name = String::from_utf8_lossy(&buffer[..n])
            .trim()
            .to_string();

        Ok(Session { stream, name })
    }

    fn chat(&self, room: &Room) -> io::Result<()> {
        let mut stream = &self.stream;

        send(stream, CLEAR_SCREEN)?;
        send(stream, &header(&self.name))?;

        let mut buffer = [0u8; 1024];
        loop {
            let n = match stream.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };

            let msg = String::from_utf8_lossy(&buffer[..n]);
            room.broadcast(&self.name, &msg);
        }

        Ok(())
    }

}

fn send(mut stream: &TcpStream, text: &str) -> io::Result<()> {
    stream.write_all(text.as_bytes())
}
