// Hermes · écoute TCP, un thread par client
// Auteur : ohromain

use std::io;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use crate::room::Room;
use crate::{session, ui};

pub fn run(port: u16) -> io::Result<()> {
    let address = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&address)?;

    // Arc = pour partager la Room entre les threads
    let room = Arc::new(Room::new());
    println!("{}", ui::listening(&address));

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let room = Arc::clone(&room);

        // Démarre un thread pour chaque connexion
        thread::spawn(move || {
            if let Err(e) = session::run(stream, &room) {
                eprintln!("Erreur de session : {e}")
            }
        });
    }

    Ok(())
}
