//! Le simulateur web (docs/simulateur) doit afficher exactement les bornes de la console.
//! Ce test calcule, avec le code de la console, les paramètres du contrat et la dépense maximale
//! pour une série de réglages, et les compare au fichier de vecteurs partagé avec le JavaScript
//! (tools/verifier-simulateur.js vérifie le même fichier côté simulateur).
//! Pour régénérer le fichier après un changement voulu : PLAFOND_ECRIRE_VECTEURS=1 cargo test simulateur.

use serde_json::{Value, json};

const CHEMIN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/simulateur/vecteurs.json");

fn vecteurs() -> Value {
    let kas = 100_000_000i64;
    // (budget par jour, maximum par paiement, pièces), en sompi
    let reglages: Vec<(i64, i64, i64)> = vec![
        (10 * kas, kas, 1),
        (10 * kas, kas / 2, 1),
        (100 * kas, 5 * kas, 1),
        (100 * kas, 5 * kas, 2),
        (7 * kas, 3 * kas, 1),
        (2 * kas, kas, 1),
        (1_000 * kas, 37 * kas, 4),
        (123_456_789, 1_000_000, 1),
        (50 * kas, 12_345_678, 3),
    ];
    let durees = [0i64, 36_000, crate::JOUR_DAA, 2 * crate::JOUR_DAA, 7 * crate::JOUR_DAA, 30 * crate::JOUR_DAA];
    let cas: Vec<Value> = reglages
        .iter()
        .map(|&(budget, plafond, pieces)| {
            let r = crate::Regles::calculer_k(budget, crate::JOUR_DAA, plafond, Some(pieces)).expect("réglages valides");
            json!({
                "budget": budget.to_string(),
                "plafond": plafond.to_string(),
                "pieces": pieces.to_string(),
                "recharge": r.recharge_daa.to_string(),
                "maximum_sur": durees.iter().map(|d| json!([d.to_string(), r.maximum_sur(*d).to_string()])).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({ "note": "généré par cli/src/simulateur_tests.rs ; ne pas modifier à la main", "cas": cas })
}

#[test]
fn le_simulateur_suit_les_bornes_de_la_console() {
    let attendu = vecteurs();
    if std::env::var("PLAFOND_ECRIRE_VECTEURS").is_ok() {
        std::fs::write(CHEMIN, serde_json::to_string_pretty(&attendu).unwrap() + "\n").unwrap();
    }
    let lu: Value = serde_json::from_str(&std::fs::read_to_string(CHEMIN).expect("docs/simulateur/vecteurs.json")).unwrap();
    assert_eq!(lu, attendu, "le fichier de vecteurs du simulateur ne suit plus la console : régénérez-le et relancez tools/verifier-simulateur.js");
}
