const TITLE: &str = r#"     ____  ____
    |_   ||   _|
      | |__| |  .---.  _ .--.  _ .--..--.  .---.  .--.
      |  __  | / /__\\[ `/'`\][ `.-. .-. |/ /__\\( (`\]
     _| |  | |_| \__., | |     | | | | | || \__., `'.'.
    |____||____|'.__.'[___]   [___||__||__]'.__.'[\__) )
                                                          "#;

pub fn header(name: &str) -> String {
    format!("\n{TITLE}\n\n{}", message_you(name))
}

pub fn message_you(name: &str) -> String {
    format!("{name} :\n{}", " ".repeat(name.chars().count() + 3))
}

/// Clear the visible terminal and its scrollback buffer
pub const CLEAR_SCREEN: &str = "\x1b[2J\x1b[3J\x1b[1;1H";

const CLEAR_PROMPT: &str = "\r\x1b[2K\x1b[1A\x1b[2K";

pub fn message_others(src: &str, me: &str, msg: &str) -> String {
    format!("{CLEAR_PROMPT}{}{msg}\n{}", message_you(src), message_you(me))
}
