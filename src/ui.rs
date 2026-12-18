// Hermes · affichage et styles ANSI
// Auteur : ohromain

const AUTHOR:  &str = "ohromain";
const VERSION: &str = env!("CARGO_PKG_VERSION");

const BOLD:   &str = "\x1b[1m";
const GRAY:   &str = "\x1b[38;5;245m";
const GREEN:  &str = "\x1b[32m";
const RED:    &str = "\x1b[31m";
const RESET:  &str = "\x1b[0m";


const CLEAR_SCREEN: &str = "\x1b[2J\x1b[3J\x1b[1;1H";
const CLEAR_PROMPT: &str = "\r\x1b[2K\x1b[1A\x1b[2K";


/// Nom du programme, version et auteur
pub fn banner() -> String {
    format!(
        "\n  {GRAY}⧓{RESET}  {BOLD}Hermes{RESET} {GRAY}v{VERSION}{RESET}\n     {GRAY}Auteur : {AUTHOR}{RESET}\n"
    )
}


/// Premier écran du chat
pub fn welcome(name: &str, online: usize) -> String {
    format!(
        "{CLEAR_SCREEN}{}     {GREEN}●{RESET} {online} en ligne\n\n{}",
        banner(),
        prompt(name)
    )
}

/// Le pseudo de l'utilisateur, avec le curseur placé en dessous
pub fn prompt(name: &str) -> String {
    let indent = " ".repeat(name.chars().count() + 3);
    format!("{name} :\n{indent}")
}

/// Le message d'un autre utilisateur, affiché à la place de l'invite du lecteur
pub fn incoming(from: &str, reader: &str, msg: &str) -> String {
    format!("{CLEAR_PROMPT}{}{msg}\n{}", prompt(from), prompt(reader))
}



/// Adresse d'écoute, affichée au démarrage
pub fn listening(address: &str) -> String {
    format!("\n  {GREEN}●{RESET} En écoute sur {BOLD}{address}{RESET}\n")
}

/// Arrivée d'un utilisateur
pub fn log_join(name: &str, online: usize) -> String {
    log_line(GREEN, "+", name, online)
}

/// Départ d'un utilisateur
pub fn log_leave(name: &str, online: usize) -> String {
    log_line(RED, "-", name, online)
}

fn log_line(color: &str, sign: &str, name: &str, online: usize) -> String {
    // le pseudo vient du client et peut contenir des séquences ANSI
    let name = name.escape_debug();
    format!("  {color}{sign}{RESET} {name} {GRAY}({online} en ligne){RESET}")
}
