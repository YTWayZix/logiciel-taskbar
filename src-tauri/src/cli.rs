//! Arguments de la ligne de commande.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// Ouvrir la fenêtre de gestion.
    Manager,
    /// Ouvrir la popup d'un groupe.
    Open(String),
    /// Démarrer sans fenêtre (lancement avec Windows).
    Tray,
    /// Ouvrir la fenêtre de gestion sur un groupe (liste de raccourcis du bouton épinglé).
    Edit(String),
    /// Lancer toutes les apps d'un groupe (liste de raccourcis du bouton épinglé).
    LaunchAll(String),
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
    type Make = fn(String) -> Launch;
    const WITH_ID: [(&str, Make); 3] = [
        ("--open", Launch::Open),
        ("--edit", Launch::Edit),
        ("--launch-all", Launch::LaunchAll),
    ];
    for (i, arg) in args.iter().enumerate() {
        if arg == "--tray" {
            return Launch::Tray;
        }
        for (flag, make) in WITH_ID {
            let value = if arg == flag {
                args.get(i + 1).map(|s| s.trim())
            } else {
                arg.strip_prefix(flag)
                    .and_then(|r| r.strip_prefix('='))
                    .map(str::trim)
            };
            if let Some(id) = value.filter(|s| is_id(s)) {
                return make(id.to_string());
            }
        }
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

pub fn edit_args(group_id: &str) -> String {
    format!("--edit {group_id}")
}

pub fn launch_all_args(group_id: &str) -> String {
    format!("--launch-all {group_id}")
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
        assert_eq!(
            parse(["tiroir.exe", "--edit", "g1"]),
            Launch::Edit("g1".into())
        );
        assert_eq!(
            parse(["tiroir.exe", "--launch-all=g1"]),
            Launch::LaunchAll("g1".into())
        );
        assert_eq!(
            parse(["tiroir.exe", &edit_args("x")[..6], "x"]),
            Launch::Edit("x".into())
        );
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
