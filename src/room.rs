// Hermes · salon partagé et diffusion des messages
// Auteur : ohromain

use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Mutex;

use crate::ui::{incoming, prompt};

pub struct Room {
    users: Mutex<HashMap<String, TcpStream>>,
}

pub enum JoinError {
    EmptyName,
    NameTaken,
}

impl fmt::Display for JoinError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            JoinError::EmptyName => write!(f, "empty name"),
            JoinError::NameTaken => write!(f, "name already taken"),
        }
    }
}

impl Room {

    pub fn new() -> Room {
        Room { users: Mutex::new(HashMap::new()) }
    }

    pub fn join(&self, name: &str, stream: TcpStream) -> Result<(), JoinError> {
        if name.is_empty() {
            return Err(JoinError::EmptyName);
        }

        // Même verrou pour la vérification et l'insertion,
        // pour que deux utilisateurs ne prennent pas le même pseudo
        let mut users = self.users.lock().unwrap();
        if users.contains_key(name) {
            return Err(JoinError::NameTaken);
        }
        users.insert(name.to_string(), stream);
        Ok(())
    }

    pub fn leave(&self, name: &str) {
        self.users.lock().unwrap().remove(name);
    }

    /// Renvoie le nombre d'utilisateurs actuellement connectés
    pub fn count(&self) -> usize {
        self.users.lock().unwrap().len()
    }

    /// Envoie le message donné à tous les utilisateurs connectés
    pub fn broadcast(&self, from: &str, msg: &str) {

        for (name, stream) in self.users.lock().unwrap().iter_mut() {

            let text = if name != from {
                incoming(from, name, msg)
            } else {
                format!("\n{}", prompt(from))
            };

            if let Err(e) = stream.write_all(text.as_bytes()) {
                eprintln!("Envoi impossible à {name} : {e}");
            }

        }
    }

}
