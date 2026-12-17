use std::io;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use crate::room::Room;
use crate::session;

pub fn run(port: u16) -> io::Result<()> {
    let address = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&address)?;

    // Arc = to share the room between the threads
    let room = Arc::new(Room::new());
    println!("\nListening on \x1b[4;37m{address}\x1b[0m");

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let room = Arc::clone(&room);

        // Start thread for each connection
        thread::spawn(move || {
            if let Err(e) = session::run(stream, &room) {
                eprintln!("Erreur de session : {e}")
            }
        });
    }

    Ok(())
}
