use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Mutex;

use crate::ui::{message_others, message_you};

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

        // Same lock for the check and the insert
        // so two users can't take the same name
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

    pub fn broadcast(&self, from: &str, msg: &str) {

        for (name, stream) in self.users.lock().unwrap().iter_mut() {

            let text = if name != from {
                message_others(from, name, msg)
            } else {
                format!("\n{}", message_you(from))
            };

            if let Err(e) = stream.write_all(text.as_bytes()) {
                eprintln!("Envoi impossible à {name} : {e}");
            }

        }
    }

}
