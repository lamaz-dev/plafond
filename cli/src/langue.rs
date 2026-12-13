//! Language of the messages shown to people: English by default, French when the system (or the
//! console page) is in French.
//!
//! - Terminal: `PLAFOND_LANGUE` (`fr` or `en`) wins; otherwise `LC_ALL`, `LC_MESSAGES`, `LANG`, and on
//!   Windows the user's locale (`HKCU\Control Panel\International\LocaleName`). French if the value
//!   starts with `fr`, English otherwise.
//! - Console: the page sends its language (`X-Langue`); the server answers in it for the duration of
//!   that request (`pour_la_requete`).
//!
//! Use `tr("texte", "text")` for a fixed message and `trf(format!(..), format!(..))` when values are
//! inserted. Messages read by programs (JSON keys, `motif` codes, agent protocol fields) never change.

use std::cell::Cell;
use std::sync::OnceLock;

thread_local! {
    static REQUETE: Cell<Option<bool>> = const { Cell::new(None) };
}

fn francais_dans(v: &str) -> bool {
    v.trim().to_ascii_lowercase().starts_with("fr")
}

#[cfg(windows)]
fn langue_windows() -> Option<String> {
    let sortie = std::process::Command::new("reg")
        .args(["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])
        .output()
        .ok()?;
    let texte = String::from_utf8_lossy(&sortie.stdout).to_string();
    texte.lines().find(|l| l.contains("LocaleName")).and_then(|l| l.split_whitespace().last()).map(str::to_string)
}

#[cfg(not(windows))]
fn langue_windows() -> Option<String> {
    None
}

/// Language of the system, read once.
fn systeme_francais() -> bool {
    static FR: OnceLock<bool> = OnceLock::new();
    *FR.get_or_init(|| {
        if let Ok(v) = std::env::var("PLAFOND_LANGUE") {
            return francais_dans(&v);
        }
        // Tests: French unless PLAFOND_LANGUE says otherwise (the existing tests read French messages).
        if cfg!(test) {
            return true;
        }
        for k in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(k) {
                if !v.is_empty() && v != "C" && v != "POSIX" && !v.starts_with("C.") {
                    return francais_dans(&v);
                }
            }
        }
        langue_windows().is_some_and(|v| francais_dans(&v))
    })
}

/// True when messages should be in French.
pub fn fr() -> bool {
    REQUETE.with(|r| r.get()).unwrap_or_else(systeme_francais)
}

/// Pick the message for the current language.
pub fn tr(fr_: &str, en: &str) -> String {
    if fr() { fr_.to_string() } else { en.to_string() }
}

/// Same as `tr`, for messages built with `format!`.
pub fn trf(fr_: String, en: String) -> String {
    if fr() { fr_ } else { en }
}

/// Run `f` with the language of a console request (`Some("fr")`, `Some("en")`, `Some("ja")`…);
/// `None` keeps the system language.
pub fn pour_la_requete<T>(langue: Option<&str>, f: impl FnOnce() -> T) -> T {
    let avant = REQUETE.with(|r| r.replace(langue.map(francais_dans)));
    let resultat = f();
    REQUETE.with(|r| r.set(avant));
    resultat
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_langue_de_la_requete_l_emporte_puis_disparait() {
        let systeme = fr();
        assert_eq!(pour_la_requete(Some("fr-FR"), fr), true);
        assert_eq!(pour_la_requete(Some("en"), fr), false);
        assert_eq!(pour_la_requete(Some("ja"), || tr("bonjour", "hello")), "hello");
        assert_eq!(pour_la_requete(None, fr), systeme);
        assert_eq!(fr(), systeme);
    }

    #[test]
    fn detection() {
        assert!(francais_dans("fr_FR.UTF-8"));
        assert!(francais_dans("fr-CA"));
        assert!(!francais_dans("en_US.UTF-8"));
        assert!(!francais_dans("de"));
    }
}
