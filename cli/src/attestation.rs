//! Attestation de plafond (spec/attestation-plafond.md) : la perte maximale de chaque budget,
//! dans un fichier que n'importe qui (un assureur, un auditeur) vérifie lui-même sur le réseau,
//! sans faire confiance ni au propriétaire ni à Plafond.
//!
//! Chaque budget est identifié par sa fiche de dépôt, déjà signée par la clé du propriétaire et
//! vérifiable sur deux nœuds indépendants (`verification.rs`). L'attestation y ajoute ce que le
//! propriétaire déclare (pièces vivantes, valeur, pertes maximales) ; le vérificateur recalcule ces
//! chiffres depuis le réseau et signale tout ce qui dépasse la déclaration.
//!
//! Les bornes ne dépendent pas de l'âge des pièces : ce sont les pires cas à tout moment, et elles
//! se recalculent à l'identique, quel que soit l'instant de la vérification.

use serde::{Deserialize, Serialize};

use crate::coffre092::Fiche;
use crate::verification::Rapport;

pub const FORMAT: &str = "attestation-plafond-v0";
/// Fenêtre de la borne intermédiaire : 30 jours, la durée la plus parlante pour un contrat.
pub const FENETRE_DAA: i64 = 30 * crate::JOUR_DAA;

/// Les trois pertes maximales d'un budget (ou d'un ensemble de budgets), en sompi, en chaînes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Bornes {
    /// Au pire, dépensable d'un coup, à n'importe quel instant : min(V, n × C).
    pub immediate_sompi: String,
    /// Au pire, sur n'importe quelle fenêtre de `fenetre_daa` : min(V, n × (C + C × D / R)).
    pub fenetre_sompi: String,
    /// Au pire, sur toute la vie du budget : V, l'argent qui y est (tant que rien n'est ajouté).
    pub mandat_sompi: String,
}

/// Un budget attesté.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Budget {
    /// Nom donné par le propriétaire (libre, non vérifiable).
    pub nom: String,
    /// Fiche de dépôt signée : réglages, création, lignée, adresses. Tout s'y recalcule.
    pub fiche: Fiche,
    /// Déclaré à l'émission : pièces vivantes de la lignée et leur valeur totale.
    pub pieces_vivantes: usize,
    pub valeur_sompi: String,
    /// Budget fermé : plus aucune pièce vivante, plus rien à perdre.
    pub ferme: bool,
    pub perte_max: Bornes,
    /// Métriques supplémentaires (spec §8) : déclarées par l'émetteur, affichées comme telles,
    /// jamais comptées comme vérifiées tant qu'un vérificateur ne sait pas les recalculer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Attestation {
    pub format: String,
    /// Date d'émission (secondes Unix). Indicative : la vérification relit l'état présent.
    pub emise_le: u64,
    pub reseau: String,
    pub fenetre_daa: String,
    /// Unité des montants. La borne est exacte dans l'unité du budget ; toute conversion est indicative.
    pub unite: String,
    pub budgets: Vec<Budget>,
    pub total: Bornes,
    /// Ce que l'attestation ne couvre pas : à lire avant de s'y fier.
    pub non_couvert: Vec<String>,
    /// Facultatif : contre-valeur indicative (devise, taux, source, date). Jamais vérifiée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valeur_indicative: Option<serde_json::Value>,
    /// Métriques supplémentaires au niveau de l'attestation (spec §8), même règle que pour un budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<serde_json::Map<String, serde_json::Value>>,
}

/// Bornes d'un budget à `n` pièces vivantes de valeur totale `v`, réglages C et R, fenêtre D.
/// Calcul en entiers 128 bits, saturé (des réglages aberrants donnent un chiffre énorme, qui se voit).
pub fn bornes(n: usize, v: u64, c: i64, r: i64, d: i64) -> (u64, u64, u64) {
    let (n, v, c, r, d) = (n as u128, v as u128, c.max(0) as u128, r.max(1) as u128, d.max(0) as u128);
    let sat = |x: u128| x.min(u64::MAX as u128) as u64;
    (sat(v.min(n * c)), sat(v.min(n * (c + c * d / r))), sat(v))
}

fn chaines((i, f, m): (u64, u64, u64)) -> Bornes {
    Bornes { immediate_sompi: i.to_string(), fenetre_sompi: f.to_string(), mandat_sompi: m.to_string() }
}

fn nombres(b: &Bornes) -> Result<(u64, u64, u64), String> {
    let p = |s: &str| s.parse::<u64>().map_err(|_| format!("montant illisible : {s}"));
    Ok((p(&b.immediate_sompi)?, p(&b.fenetre_sompi)?, p(&b.mandat_sompi)?))
}

/// Ce que l'attestation ne couvre jamais (repris du moteur de risque).
pub fn non_couvert() -> Vec<String> {
    vec![
        "fonds hors des budgets Plafond (portefeuille ordinaire donné à un agent)".into(),
        "factures envoyées directement par les fournisseurs (abonnements, cloud) : seuls les paiements faits par l'agent depuis son budget sont bornés".into(),
        "clé du propriétaire compromise : elle ne peut renvoyer l'argent d'un budget que vers son adresse de retour (au plus C par pièce ailleurs, une fois, lors d'une fermeture)".into(),
        "vendeurs : le réseau ne limite pas qui l'agent peut payer, seulement combien".into(),
        "budgets créés ou rechargés après l'émission : vérifiez l'attestation, ne la gardez pas".into(),
        "contre-valeur en devise : la borne est exacte en KAS ; sa valeur en euros varie avec le cours".into(),
    ]
}

/// Construit une attestation à partir des budgets (fiche, pièces vivantes, valeur, fermé).
pub fn emettre(budgets: Vec<(String, Fiche, usize, u64)>, emise_le: u64) -> Attestation {
    let mut tot = (0u64, 0u64, 0u64);
    let budgets: Vec<Budget> = budgets
        .into_iter()
        .map(|(nom, fiche, n, v)| {
            let b = bornes(n, v, fiche.coffre.capacite, fiche.coffre.periode, FENETRE_DAA);
            tot = (tot.0.saturating_add(b.0), tot.1.saturating_add(b.1), tot.2.saturating_add(b.2));
            Budget { nom, pieces_vivantes: n, valeur_sompi: v.to_string(), ferme: n == 0, perte_max: chaines(b), fiche, extensions: None }
        })
        .collect();
    Attestation {
        format: FORMAT.into(),
        emise_le,
        reseau: "kaspa-testnet-10".into(),
        fenetre_daa: FENETRE_DAA.to_string(),
        unite: "sompi (1 KAS = 100 000 000 sompi)".into(),
        budgets,
        total: chaines(tot),
        non_couvert: non_couvert(),
        valeur_indicative: None,
        extensions: None,
    }
}

/// Verdict sur un budget.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Le réseau confirme le budget ; les pertes maximales constatées ne dépassent pas la déclaration.
    Conforme { constate: (u64, u64, u64), vivantes: usize, notes: Vec<String> },
    /// Le budget est réel, mais il peut aujourd'hui perdre PLUS que déclaré (argent ajouté depuis,
    /// ou déclaration fausse) : c'est le chiffre constaté qui compte.
    Depasse { declare: (u64, u64, u64), constate: (u64, u64, u64), vivantes: usize, notes: Vec<String> },
    /// Rien n'est attesté : fiche fausse, nœuds en désaccord, réseau injoignable…
    Refuse(String),
}

/// Compare un budget déclaré à ce que le réseau en dit (`Rapport` de la vérification des fiches).
/// Fonction pure : c'est elle que les tests attaquent.
pub fn comparer(b: &Budget, lecture: Result<Rapport, String>, fenetre_daa: i64) -> Verdict {
    let declare = match nombres(&b.perte_max) {
        Ok(x) => x,
        Err(e) => return Verdict::Refuse(e),
    };
    let r = match lecture {
        Ok(r) => r,
        Err(e) => return Verdict::Refuse(e),
    };
    if fenetre_daa != FENETRE_DAA {
        return Verdict::Refuse(format!("fenêtre inconnue ({fenetre_daa} DAA) : ce vérificateur ne connaît que {FENETRE_DAA}"));
    }
    let constate = bornes(r.vivantes, r.valeur, b.fiche.coffre.capacite, b.fiche.coffre.periode, fenetre_daa);
    let mut notes = r.notes.clone();
    if r.vivantes == 0 {
        notes.push("Budget fermé : il ne peut plus rien perdre.".into());
    }
    if constate.0 > declare.0 || constate.1 > declare.1 || constate.2 > declare.2 {
        Verdict::Depasse { declare, constate, vivantes: r.vivantes, notes }
    } else {
        if constate != declare {
            notes.push("Le budget a dépensé ou rendu de l'argent depuis l'émission : sa perte maximale a baissé.".into());
        }
        Verdict::Conforme { constate, vivantes: r.vivantes, notes }
    }
}

fn kas(s: u64) -> String {
    let e = s / 100_000_000;
    let f = s % 100_000_000;
    if f == 0 { format!("{e} KAS") } else { format!("{e}.{} KAS", format!("{f:08}").trim_end_matches('0')) }
}

/// Texte du verdict d'une attestation, pour la ligne de commande.
pub fn texte(a: &Attestation, verdicts: &[Verdict]) -> String {
    let mut t = String::new();
    let mut total = (0u64, 0u64, 0u64);
    let mut refus = 0;
    for (b, v) in a.budgets.iter().zip(verdicts) {
        t.push_str(&format!("\n« {} » — coffre {}\n  propriétaire (à comparer avec la clé que vous connaissez) : {}\n", b.nom, b.fiche.adresse_coffre, b.fiche.coffre.owner));
        let ligne = |x: (u64, u64, u64)| format!("tout de suite {} ; sur 30 jours {} ; sur toute sa vie {}", kas(x.0), kas(x.1), kas(x.2));
        match v {
            Verdict::Conforme { constate, vivantes, notes } => {
                total = (total.0 + constate.0, total.1 + constate.1, total.2 + constate.2);
                t.push_str(&format!("  CONFORME ({vivantes} pièce(s) vivante(s)). Perte maximale : {}\n", ligne(*constate)));
                notes.iter().for_each(|n| t.push_str(&format!("  note : {n}\n")));
            }
            Verdict::Depasse { declare, constate, vivantes, notes } => {
                total = (total.0 + constate.0, total.1 + constate.1, total.2 + constate.2);
                t.push_str(&format!("  DÉPASSE LA DÉCLARATION ({vivantes} pièce(s) vivante(s)).\n  déclaré : {}\n  constaté : {}\n  C'est le chiffre constaté qui compte.\n", ligne(*declare), ligne(*constate)));
                notes.iter().for_each(|n| t.push_str(&format!("  note : {n}\n")));
            }
            Verdict::Refuse(e) => {
                refus += 1;
                t.push_str(&format!("  NON VÉRIFIÉ : {e}\n"));
            }
        }
    }
    let tete = if refus > 0 {
        format!("ATTESTATION INCOMPLÈTE : {refus} budget(s) sur {} n'ont pas pu être vérifiés. Ne comptez que les budgets vérifiés.", a.budgets.len())
    } else {
        format!("ATTESTATION VÉRIFIÉE : {} budget(s), relus sur le réseau.", a.budgets.len())
    };
    format!(
        "{tete}\nPerte maximale constatée, budgets vérifiés : tout de suite {} ; sur 30 jours {} ; sur toute leur vie {}\n{t}\nNon couvert :\n{}",
        kas(total.0),
        kas(total.1),
        kas(total.2),
        a.non_couvert.iter().map(|n| format!("  - {n}")).collect::<Vec<_>>().join("\n")
    )
}

/// Lit un budget sur le réseau exactement comme le vérificateur le fera (deux nœuds indépendants),
/// pour que la déclaration parte du même constat.
pub async fn constater(nom: String, fiche: Fiche) -> Result<(String, Fiche, usize, u64), String> {
    let r = crate::verification::verifier_en_ligne_etat(&fiche, true).await.map_err(|e| e.to_string())?;
    Ok((nom, fiche, r.vivantes, r.valeur))
}

/// Maintenant, en secondes Unix.
pub fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Vérification complète en ligne : chaque fiche sur deux nœuds indépendants, puis comparaison.
pub async fn verifier_en_ligne(a: &Attestation) -> Result<Vec<Verdict>, String> {
    if a.format != FORMAT {
        return Err(format!("format inconnu : {} (attendu : {FORMAT})", a.format));
    }
    let d: i64 = a.fenetre_daa.parse().map_err(|_| "fenêtre illisible".to_string())?;
    let mut v = vec![];
    for b in &a.budgets {
        let r = crate::verification::verifier_en_ligne_etat(&b.fiche, true).await.map_err(|e| e.to_string());
        v.push(comparer(b, r, d));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bornes_de_la_spec() {
        // 3 pièces, 5 KAS en tout, C = 0,5 KAS, R = 1 jour.
        let (c, r) = (50_000_000, crate::JOUR_DAA);
        assert_eq!(bornes(3, 500_000_000, c, r, FENETRE_DAA), (150_000_000, 500_000_000, 500_000_000));
        // Beaucoup d'argent : la fenêtre borne avant le capital. 3 × (C + 30 C) = 93 C.
        assert_eq!(bornes(3, 100_000_000_000, c, r, FENETRE_DAA), (150_000_000, 93 * 50_000_000, 100_000_000_000));
        // Fermé : rien.
        assert_eq!(bornes(0, 0, c, r, FENETRE_DAA), (0, 0, 0));
        // Jamais plus que l'argent présent.
        assert_eq!(bornes(4, 10, c, r, FENETRE_DAA), (10, 10, 10));
        // Réglages aberrants : saturé, pas de débordement.
        assert_eq!(bornes(4, u64::MAX, i64::MAX, 1, i64::MAX).1, u64::MAX);
    }

    fn rapport(vivantes: usize, valeur: u64) -> Rapport {
        Rapport { k: 3, vivantes, valeur, etrangeres: 0, autres_lignees: 0, genese_relue: true, noeuds: vec!["a".into(), "b".into()], notes: vec![] }
    }

    fn budget(n: usize, v: u64) -> Budget {
        let fiche: Fiche = serde_json::from_value(serde_json::json!({
            "version": crate::coffre::VERSION_V092, "coffre": { "owner": "00", "agent": "00", "capacite": 50_000_000i64, "periode": crate::JOUR_DAA },
            "genese": { "txid": "00", "entree_txid": "00", "entree_index": 0, "valeurs": [1, 1, 1] }, "lignee": "00",
            "adresse_coffre": "", "adresse_depot": "", "max_frais_sompi": 0, "depot_minimal_sompi": 0, "attestation": ""
        }))
        .expect("fiche de test");
        emettre(vec![("test".into(), fiche, n, v)], 0).budgets.remove(0)
    }

    #[test]
    fn conforme_baisse_et_depassement() {
        let b = budget(3, 500_000_000);
        assert!(matches!(comparer(&b, Ok(rapport(3, 500_000_000)), FENETRE_DAA), Verdict::Conforme { .. }));
        // L'agent a dépensé : la perte maximale baisse, c'est conforme, avec une note.
        match comparer(&b, Ok(rapport(3, 300_000_000)), FENETRE_DAA) {
            Verdict::Conforme { notes, .. } => assert!(notes.iter().any(|n| n.contains("a baissé"))),
            v => panic!("{v:?}"),
        }
        // Le propriétaire a rechargé après l'émission : on montre le chiffre constaté, plus haut.
        match comparer(&b, Ok(rapport(3, 900_000_000)), FENETRE_DAA) {
            Verdict::Depasse { constate, .. } => assert_eq!(constate.2, 900_000_000),
            v => panic!("{v:?}"),
        }
        // Fermé depuis : conforme, perte nulle.
        assert!(matches!(comparer(&b, Ok(rapport(0, 0)), FENETRE_DAA), Verdict::Conforme { constate: (0, 0, 0), .. }));
        // Fiche refusée par le réseau : rien n'est attesté.
        assert!(matches!(comparer(&b, Err("REFUSÉ : x".into()), FENETRE_DAA), Verdict::Refuse(_)));
        // Fenêtre inconnue : refus plutôt qu'un chiffre faux.
        assert!(matches!(comparer(&b, Ok(rapport(3, 1)), 1), Verdict::Refuse(_)));
    }

    #[test]
    fn declaration_trafiquee() {
        // Un propriétaire qui sous-déclare sa perte maximale est démasqué par le constat.
        let mut b = budget(3, 500_000_000);
        b.perte_max = chaines((1, 1, 1));
        assert!(matches!(comparer(&b, Ok(rapport(3, 500_000_000)), FENETRE_DAA), Verdict::Depasse { .. }));
        b.perte_max.mandat_sompi = "beaucoup".into();
        assert!(matches!(comparer(&b, Ok(rapport(3, 500_000_000)), FENETRE_DAA), Verdict::Refuse(_)));
    }

    #[test]
    fn format_extensible() {
        // Un vérificateur v0 lit une attestation qui porte des champs et des métriques qu'il ne
        // connaît pas : il les ignore pour le verdict, sans refuser le fichier.
        let mut v = serde_json::to_value(emettre(vec![], 0)).unwrap();
        v["extensions"] = serde_json::json!({ "taux_incidents_90j": "0" });
        v["champ_futur"] = serde_json::json!(42);
        let a: Attestation = serde_json::from_value(v).expect("lisible par un vérificateur v0");
        assert_eq!(a.extensions.unwrap()["taux_incidents_90j"], "0");
    }

    #[test]
    fn totaux_et_format() {
        let a = emettre(vec![], 0);
        assert_eq!(a.format, FORMAT);
        assert_eq!(a.total, chaines((0, 0, 0)));
        assert!(a.non_couvert.len() >= 5);
        assert_eq!(kas(150_000_000), "1.5 KAS");
        assert_eq!(kas(500_000_000), "5 KAS");
    }
}

/// Vecteurs de test pour les vérificateurs écrits dans d'autres langages (page web) :
/// `cargo test --release vecteurs_web -- --ignored --nocapture > ../docs/attestation/vecteurs.json`
#[cfg(test)]
mod vecteurs {
    use crate::coeur::Coeur;
    use crate::lignee::Sas;
    use kaspa_addresses::{Address, Prefix};
    use kaspa_txscript::extract_script_pub_key_address;
    use secp256k1::Keypair;

    fn adr(spk: &kaspa_consensus_core::tx::ScriptPublicKey) -> Address {
        extract_script_pub_key_address(spk, Prefix::Testnet).unwrap()
    }

    #[test]
    #[ignore]
    fn vecteurs_web() {
        let mut graine: u64 = 0x5eed_1234_abcd;
        let mut alea = || {
            graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            graine >> 11
        };
        let capacites = [1i64, 16, 127, 128, 255, 256, 32767, 32768, 50_000_000, 2_147_483_647, 2_147_483_648, 1 << 40];
        let periodes = [1i64, 2, 100, 864_000, 8_640_000, 4_294_967_295];
        let mut v = vec![];
        for n in 0..36 {
            let ko = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[(n as u8) + 1; 32]).unwrap();
            let ka = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[(n as u8) + 101; 32]).unwrap();
            let c = capacites[n % capacites.len()];
            let r = periodes[(n / 2) % periodes.len()];
            if (c as i128) * (r as i128) > i64::MAX as i128 { continue; }
            let retour: Vec<u8> = (0..32).map(|i| (alea() as u8) ^ i).collect();
            let coeur = Coeur { owner: ko.x_only_public_key().0.serialize().to_vec(), agent: ka.x_only_public_key().0.serialize().to_vec(), capacite: c, periode: r, retour: Some(retour.clone()) , destinataire: None };
            let Ok(art) = coeur.artifact_v092() else { continue };
            let script = crate::bytecode(&art);
            let coffre = adr(&crate::vault_spk(&art));
            let k = 1 + (alea() % 4) as usize;
            let g = crate::coffre::Genese {
                txid: "00".repeat(32),
                entree_txid: hex::encode((0..32).map(|_| alea() as u8).collect::<Vec<u8>>()),
                entree_index: (alea() % 5) as u32,
                valeurs: (0..k).map(|_| 100_000_000 + alea() % 1_000_000_000).collect(),
                repere: None,
            };
            let x = crate::coffre092::lignee_recalculee(&coeur, &g).unwrap();
            let max_frais = [0i64, 1_000_000, c.min(5_000_000)][n % 3].min(c);
            let Ok(sas) = Sas::pour(&coeur, x, max_frais) else { continue };
            let sas_script = crate::bytecode(&sas.artifact().unwrap());
            let depot = adr(&crate::vault_spk(&sas.artifact().unwrap()));
            // Signature sans aléa auxiliaire : vecteurs reproductibles d'un passage à l'autre.
            let sig = hex::encode(secp256k1::SECP256K1.sign_schnorr_no_aux_rand(&crate::coffre092::message_depot(&coffre, &x, &depot), &ko).as_ref());
            assert!(crate::coffre092::attestation_valide(&coeur.owner, &coffre, &x, &depot, &sig));
            v.push(serde_json::json!({
                "owner": hex::encode(&coeur.owner), "agent": hex::encode(&coeur.agent), "capacite": c, "periode": r,
                "retour": hex::encode(&retour), "script_coffre": hex::encode(&script), "adresse_coffre": coffre.to_string(),
                "genese": g, "lignee": x.to_string(), "max_frais_sompi": max_frais,
                "script_depot": hex::encode(&sas_script), "adresse_depot": depot.to_string(), "attestation": sig,
                "depot_minimal_sompi": Sas::depot_minimal(&coeur, 0),
            }));
        }
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
    }

    /// Attestation d'exemple réaliste (démonstration, fiches réellement signées, adresses jamais
    /// financées) : `cargo test --release demo_attestation -- --ignored` écrit /tmp/demo-attestation.json.
    #[test]
    #[ignore]
    fn demo_attestation() {
        let j = crate::JOUR_DAA;
        let budgets = [("Agent de recherche", 50_000_000i64, j, 1usize, 2_000_000_000u64), ("Agent d'achats fournisseurs", 200_000_000, j, 2, 5_000_000_000), ("Agent support client", 20_000_000, j / 2, 1, 600_000_000)];
        let ko = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[77; 32]).unwrap();
        let mut lignes = vec![];
        let mut pieces = serde_json::Map::new();
        for (i, (nom, c, r, k, v)) in budgets.iter().enumerate() {
            let ka = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[(i as u8) + 90; 32]).unwrap();
            let retour = blake2b_simd::Params::new().hash_length(32).hash(nom.as_bytes()).as_bytes().to_vec();
            let coeur = Coeur { owner: ko.x_only_public_key().0.serialize().to_vec(), agent: ka.x_only_public_key().0.serialize().to_vec(), capacite: *c, periode: *r, retour: Some(retour.clone()) , destinataire: None };
            let art = coeur.artifact_v092().unwrap();
            let coffre = adr(&crate::vault_spk(&art));
            let g = crate::coffre::Genese { txid: "00".repeat(32), entree_txid: format!("{:02x}", i + 1).repeat(32), entree_index: 0, valeurs: vec![*v / *k as u64; *k], repere: None };
            let x = crate::coffre092::lignee_recalculee(&coeur, &g).unwrap();
            let sas = Sas::pour(&coeur, x, 1_000_000).unwrap();
            let depot = adr(&crate::vault_spk(&sas.artifact().unwrap()));
            let fiche: crate::coffre092::Fiche = serde_json::from_value(serde_json::json!({
                "version": crate::coffre::VERSION_V092,
                "coffre": { "owner": hex::encode(&coeur.owner), "agent": hex::encode(&coeur.agent), "capacite": c, "periode": r, "retour": hex::encode(&retour), "lignee": x.to_string() },
                "genese": g, "lignee": x.to_string(), "adresse_coffre": coffre.to_string(), "adresse_depot": depot.to_string(),
                "max_frais_sompi": 1_000_000, "depot_minimal_sompi": Sas::depot_minimal(&coeur, 0),
                "attestation": crate::coffre092::attester(&ko, &coffre, &x, &depot),
            })).unwrap();
            crate::coffre092::verifier_fiche(&fiche).unwrap();
            pieces.insert(coffre.to_string(), serde_json::json!({ "lignee": x.to_string(), "valeurs": vec![*v / *k as u64; *k] }));
            lignes.push((nom.to_string(), fiche, *k, *v));
        }
        let a = super::emettre(lignes, 1_796_200_000);
        std::fs::write("/tmp/demo-attestation.json", serde_json::to_string_pretty(&serde_json::json!({ "attestation": a, "pieces": pieces })).unwrap()).unwrap();
    }

    /// Plusieurs attestations de démonstration, une par propriétaire, décrites dans un fichier JSON
    /// (`DEMO_SPEC`, défaut /tmp/demo-spec.json : [{ "graine": 1, "emise_le": 0, "budgets":
    /// [[nom, C, R, k, V], …] }, …]). Écrit `DEMO_SORTIE` (défaut /tmp/demo-attestations.json).
    #[test]
    #[ignore]
    fn demo_attestations() {
        let spec: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(std::env::var("DEMO_SPEC").unwrap_or("/tmp/demo-spec.json".into())).unwrap()).unwrap();
        let mut sortie = vec![];
        for (n, client) in spec.iter().enumerate() {
            let graine = client["graine"].as_u64().unwrap() as u8;
            let ko = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[graine; 32]).unwrap();
            let mut lignes = vec![];
            let mut pieces = serde_json::Map::new();
            for (i, b) in client["budgets"].as_array().unwrap().iter().enumerate() {
                let (nom, c, r, k, v) = (b[0].as_str().unwrap(), b[1].as_i64().unwrap(), b[2].as_i64().unwrap(), b[3].as_u64().unwrap() as usize, b[4].as_u64().unwrap());
                let ka = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[graine.wrapping_add(100).wrapping_add(i as u8); 32]).unwrap();
                let retour = blake2b_simd::Params::new().hash_length(32).hash(format!("{n}/{nom}").as_bytes()).as_bytes().to_vec();
                let coeur = Coeur { owner: ko.x_only_public_key().0.serialize().to_vec(), agent: ka.x_only_public_key().0.serialize().to_vec(), capacite: c, periode: r, retour: Some(retour.clone()) , destinataire: None };
                let art = coeur.artifact_v092().unwrap();
                let coffre = adr(&crate::vault_spk(&art));
                let g = crate::coffre::Genese { txid: "00".repeat(32), entree_txid: format!("{:02x}{:02x}", graine, i).repeat(16), entree_index: 0, valeurs: vec![v / k as u64; k], repere: None };
                let x = crate::coffre092::lignee_recalculee(&coeur, &g).unwrap();
                let sas = Sas::pour(&coeur, x, 1_000_000).unwrap();
                let depot = adr(&crate::vault_spk(&sas.artifact().unwrap()));
                let fiche: crate::coffre092::Fiche = serde_json::from_value(serde_json::json!({
                    "version": crate::coffre::VERSION_V092,
                    "coffre": { "owner": hex::encode(&coeur.owner), "agent": hex::encode(&coeur.agent), "capacite": c, "periode": r, "retour": hex::encode(&retour), "lignee": x.to_string() },
                    "genese": g, "lignee": x.to_string(), "adresse_coffre": coffre.to_string(), "adresse_depot": depot.to_string(),
                    "max_frais_sompi": 1_000_000, "depot_minimal_sompi": Sas::depot_minimal(&coeur, 0),
                    "attestation": crate::coffre092::attester(&ko, &coffre, &x, &depot),
                })).unwrap();
                crate::coffre092::verifier_fiche(&fiche).unwrap();
                pieces.insert(coffre.to_string(), serde_json::json!({ "lignee": x.to_string(), "valeurs": vec![v / k as u64; k] }));
                lignes.push((nom.to_string(), fiche, k, v));
            }
            let a = super::emettre(lignes, client["emise_le"].as_u64().unwrap());
            sortie.push(serde_json::json!({ "attestation": a, "pieces": pieces }));
        }
        std::fs::write(std::env::var("DEMO_SORTIE").unwrap_or("/tmp/demo-attestations.json".into()), serde_json::to_string(&sortie).unwrap()).unwrap();
    }
}
