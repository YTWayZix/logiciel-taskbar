//! Arguments de la ligne de commande.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// Ouvrir la fenêtre de gestion.
    Manager,
    /// Ouvrir la popup d'un groupe.
    Open(String),
    /// Démarrer sans fenêtre (lancement avec Windows).
    Tray,
}

/// `args` inclut le nom de l'exécutable en premier, comme `std::env::args()`.
pub fn parse<I, S>(args: I) -> Launch
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args
        .into_iter()
        .skip(1)
        .map(|a| a.as_ref().to_string())
        .collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--open" => {
                if let Some(id) = args.get(i + 1).map(|s| s.trim()).filter(|s| is_id(s)) {
                    return Launch::Open(id.to_string());
                }
            }
            a if a.starts_with("--open=") => {
                let id = a["--open=".len()..].trim();
                if is_id(id) {
                    return Launch::Open(id.to_string());
                }
            }
            "--tray" => return Launch::Tray,
            _ => {}
        }
        i += 1;
    }
    Launch::Manager
}

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Arguments à inscrire dans le raccourci d'un groupe.
pub fn open_args(group_id: &str) -> String {
    format!("--open {group_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modes() {
        assert_eq!(parse(["tiroir.exe"]), Launch::Manager);
        assert_eq!(
            parse(["tiroir.exe", "--open", "abc123"]),
            Launch::Open("abc123".into())
        );
        assert_eq!(
            parse(["tiroir.exe", "--open=abc-1"]),
            Launch::Open("abc-1".into())
        );
        assert_eq!(parse(["tiroir.exe", "--tray"]), Launch::Tray);
        assert_eq!(parse(["tiroir.exe", "--autostart", "--tray"]), Launch::Tray);
    }

    #[test]
    fn rejects_bad_ids() {
        assert_eq!(parse(["t", "--open"]), Launch::Manager);
        assert_eq!(parse(["t", "--open", "..\\x"]), Launch::Manager);
        assert_eq!(parse(["t", "--open", ""]), Launch::Manager);
    }

    #[test]
    fn open_args_round_trip() {
        let line = open_args("f00d");
        let mut argv = vec!["tiroir.exe".to_string()];
        argv.extend(line.split(' ').map(String::from));
        assert_eq!(parse(argv), Launch::Open("f00d".into()));
    }
}
