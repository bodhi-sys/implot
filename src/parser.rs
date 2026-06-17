#[allow(dead_code)]
pub enum TemplateOp {
    List,
    Load(String),
}

#[allow(dead_code)]
pub enum SpecialCommand {
    Help(Option<String>),
    Template(TemplateOp),
    Export { format: String, path: String },
    Preview { toggle: bool },
    Load { path: String },
    Save { path: String },
    Clear,
    History { pattern: Option<String> },
    Quit,
}

pub enum Command {
    Gnuplot(String),
    Special(SpecialCommand),
}

pub fn parse(input: &str) -> Command {
    let trimmed = input.trim();
    if let Some(cmd_part) = trimmed.strip_prefix(':') {
        let parts: Vec<&str> = cmd_part.split_whitespace().collect();
        if parts.is_empty() {
            return Command::Gnuplot(input.to_string());
        }

        match parts[0] {
            "quit" | "exit" => Command::Special(SpecialCommand::Quit),
            "help" => {
                let topic = parts.get(1).map(|s| s.to_string());
                Command::Special(SpecialCommand::Help(topic))
            }
            "clear" => Command::Special(SpecialCommand::Clear),
            "template" => {
                if let Some(name) = parts.get(1) {
                    Command::Special(SpecialCommand::Template(TemplateOp::Load(name.to_string())))
                } else {
                    Command::Special(SpecialCommand::Template(TemplateOp::List))
                }
            }
            "export" => {
                let format = parts.get(1).unwrap_or(&"").to_string();
                let path = parts.get(2).unwrap_or(&"").to_string();
                Command::Special(SpecialCommand::Export { format, path })
            }
            "preview" => {
                let toggle = parts.get(1).map(|s| *s != "off").unwrap_or(true);
                Command::Special(SpecialCommand::Preview { toggle })
            }
            "load" => {
                let path = parts.get(1).unwrap_or(&"").to_string();
                Command::Special(SpecialCommand::Load { path })
            }
            "save" => {
                let path = parts.get(1).unwrap_or(&"").to_string();
                Command::Special(SpecialCommand::Save { path })
            }
            "history" => {
                let pattern = parts.get(1).map(|s| s.to_string());
                Command::Special(SpecialCommand::History { pattern })
            }
            _ => Command::Gnuplot(input.to_string()),
        }
    } else {
        Command::Gnuplot(input.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_gnuplot() {
        let input = "plot sin(x)";
        match parse(input) {
            Command::Gnuplot(s) => assert_eq!(s, input),
            _ => panic!("Expected Gnuplot command"),
        }
    }

    #[test]
    fn test_parse_quit() {
        match parse(":quit") {
            Command::Special(SpecialCommand::Quit) => (),
            _ => panic!("Expected Quit command"),
        }
        match parse(":exit") {
            Command::Special(SpecialCommand::Quit) => (),
            _ => panic!("Expected Quit command"),
        }
    }

    #[test]
    fn test_parse_help() {
        match parse(":help") {
            Command::Special(SpecialCommand::Help(None)) => (),
            _ => panic!("Expected Help(None)"),
        }
        match parse(":help plot") {
            Command::Special(SpecialCommand::Help(Some(topic))) => assert_eq!(topic, "plot"),
            _ => panic!("Expected Help(Some)"),
        }
    }

    #[test]
    fn test_parse_template() {
        match parse(":template") {
            Command::Special(SpecialCommand::Template(TemplateOp::List)) => (),
            _ => panic!("Expected Template::List"),
        }
        match parse(":template line") {
            Command::Special(SpecialCommand::Template(TemplateOp::Load(name))) => {
                assert_eq!(name, "line")
            }
            _ => panic!("Expected Template::Load"),
        }
    }
}
