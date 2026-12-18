// Hermes · point d'entrée, demande du port
// Auteur : ohromain

use std::io::{self, Write};

mod room;
mod server;
mod session;
mod ui;

fn main() -> io::Result<()> {

    println!("{}", ui::banner());

    print!("  Port : ");
    io::stdout().flush()?;

    let mut port = String::new();

    io::stdin().read_line(&mut port)?;

    let port: u16 = port.trim().parse().expect("port invalide");

    server::run(port)
}
