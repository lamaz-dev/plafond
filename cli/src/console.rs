//! Console du propriétaire (tableau de bord, alimenter, historique, arrêt d'urgence).
//!
//! Elle tourne sur l'ORDINATEUR du propriétaire, jamais sur le serveur de l'agent : c'est elle qui
//! tient la clé du propriétaire (fichier chiffré, déverrouillé dans le terminal au lancement ; le
//! mot de passe ne passe jamais par le navigateur). Protections :
//!  - écoute uniquement sur 127.0.0.1 ;
//!  - jeton de session aléatoire, exigé sur chaque appel d'API (comparaison en temps constant) ; il
//!    n'est jamais dans un lien : le lien d'ouverture porte un ticket à usage unique et de courte
//!    durée, que la page échange contre le jeton (R73) ;
//!  - en-tête Host vérifié (contre le « DNS rebinding ») et Origin vérifiée pour les actions ;
//!  - actions irréversibles soumises à une confirmation explicite ;
//!  - requêtes traitées une par une.

use crate::retrouver::{self, Mouvement};
use crate::*;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;

pub const PORT: u16 = 8404;
/// Taille maximale d'un corps de requête ; au-delà : refus (413), sans rien garder en mémoire.
const CORPS_MAX: usize = 16 * 1024;
const PAGE: &str = include_str!("../console/index.html");

fn egal(a: &[u8], b: &[u8]) -> bool {
    let mut d = (a.len() != b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        d |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    d == 0
}

fn reponse(statut: u16, type_: &str, corps: Vec<u8>) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    let h = |k: &str, v: &str| tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("en-tête");
    tiny_http::Response::from_data(corps)
        .with_status_code(statut)
        .with_header(h("Content-Type", type_))
        .with_header(h("Cache-Control", "no-store"))
        .with_header(h("X-Frame-Options", "DENY"))
        .with_header(h("X-Content-Type-Options", "nosniff"))
        .with_header(h("Referrer-Policy", "no-referrer"))
        .with_header(h("Content-Security-Policy", politique_csp()))
}

/// Politique CSP de la console. P12 : le script de la page n'est autorisé que par son empreinte
/// SHA-256 (plus de `'unsafe-inline'` pour les scripts) ; un script injecté un jour dans la page ne
/// s'exécuterait pas. Les styles en ligne restent permis (la page en pose par `style`).
fn politique_csp() -> &'static str {
    static CSP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CSP.get_or_init(|| {
        use base64::Engine;
        use sha2::Digest;
        format!(
            "default-src 'none'; script-src 'sha256-{}'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
            base64::engine::general_purpose::STANDARD.encode(sha2::Sha256::digest(script_de_la_page().as_bytes()))
        )
    })
}

/// Texte du script de la page tel que le navigateur le hache : fins de ligne ramenées à LF, comme
/// le fait l'analyseur HTML.
fn script_de_la_page() -> String {
    let script = PAGE.split_once("<script>").and_then(|(_, r)| r.split_once("</script>")).map(|(s, _)| s).unwrap_or("");
    script.replace("\r\n", "\n").replace('\r', "\n")
}

fn json_rep(statut: u16, v: Value) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    reponse(statut, "application/json; charset=utf-8", v.to_string().into_bytes())
}

use crate::financement::Cours;

/// Tarif de référence d'une requête standard (frais inclus), pour exprimer les budgets en requêtes.
fn tarif_reference() -> i64 {
    std::env::var("TARIF_REQUETE_SOMPI").ok().and_then(|v| v.parse().ok()).filter(|t| *t > 0).unwrap_or(crate::financement::TARIF_REFERENCE_SOMPI as i64)
}

/// QR code (SVG en URI data:) d'une adresse, généré localement, sans service tiers.
fn qr(texte: &str) -> Option<String> {
    use base64::Engine;
    let code = qrcode::QrCode::new(texte.as_bytes()).ok()?;
    let svg = code.render::<qrcode::render::svg::Color>().min_dimensions(180, 180).quiet_zone(true).build();
    Some(format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg)))
}

/// Règles d'un mandat : budget, période, plafond par achat et, en option, durée en jours.
/// Avec une durée, le capital alloué vaut budget × nombre de périodes : c'est la perte maximale
/// garantie du mandat sur toute sa vie (le coffre ne peut pas dépenser plus que ce qu'il contient).
#[cfg_attr(not(test), allow(dead_code))]
fn regles_mandat(v: &Value) -> Res<(crate::Regles, Option<i64>)> {
    regles_mandat_capital(v).map(|(r, d, _)| (r, d))
}

/// Marge gardée pour les frais quand on compare le capital d'un mandat à la trésorerie (0,05 jeton).
const MARGE_FRAIS: u64 = 5_000_000;

/// Plus petit montant de départ d'un coffre : une période de budget (et au moins 1 jeton), comme
/// un mandat sans échéance. Le reste se met ensuite avec « Ajouter ».
fn depot_minimum(r: &crate::Regles) -> u64 {
    (r.budget as u64).max(100_000_000)
}

/// La trésorerie couvre-t-elle ce qui sera bloqué dans le coffre à sa création (frais compris) ?
fn capital_tient(depot: u64, tresorerie: u64) -> bool {
    tresorerie >= depot.saturating_add(MARGE_FRAIS)
}

/// Montant de départ qui tient dans la trésorerie : un nombre entier de périodes de budget, au moins
/// le minimum, jamais plus que le capital de toute la durée. `None` : même le minimum ne tient pas.
fn depot_qui_tient(budget: u64, minimum: u64, capital: u64, tresorerie: u64) -> Option<u64> {
    let possible = tresorerie.saturating_sub(MARGE_FRAIS).min(capital);
    if possible < minimum {
        return None;
    }
    let b = budget.max(1);
    Some((possible / b * b).max(minimum))
}

/// Montant de départ conseillé quand la trésorerie ne couvre pas tout : peu au départ (trois périodes
/// de budget au plus, une au moins), dans la limite de ce qui tient. Le reste se met plus tard avec
/// « Ajouter » : le risque reste petit et la trésorerie n'est pas vidée d'un coup.
const PERIODES_CONSEILLEES: u64 = 3;
fn depot_conseille(budget: u64, minimum: u64, capital: u64, tresorerie: u64) -> Option<u64> {
    let tient = depot_qui_tient(budget, minimum, capital, tresorerie)?;
    Some(tient.min(budget.max(1).saturating_mul(PERIODES_CONSEILLEES).max(minimum)))
}

/// Message de refus quand la trésorerie ne couvre pas le capital bloqué à la création.
fn refus_capital(depot: u64, tresorerie: u64, propose: Option<u64>) -> String {
    let j = |x: u64| format!("{:.2}", x as f64 / 1e8);
    if !crate::langue::fr() {
        let base = format!("not enough in the treasury: this mandate locks {} coins in its vault at creation (the network only enforces the cap on money already in the vault), your treasury has {}", j(depot), j(tresorerie));
        return match propose {
            Some(p) => format!("{base}. Put {} at the start and top up later with \"Add\", or add funds to the treasury.", j(p)),
            None => format!("{base}. Add funds to the treasury or choose a smaller budget."),
        };
    }
    let base = format!("trésorerie insuffisante : ce mandat bloque {} jetons dans son coffre dès la création (le réseau ne fait respecter le plafond que sur l'argent déjà dans le coffre), votre trésorerie en a {}", j(depot), j(tresorerie));
    match propose {
        Some(p) => format!("{base}. Mettez {} au départ et rechargez ensuite avec « Ajouter », ou ajoutez des fonds à la trésorerie.", j(p)),
        None => format!("{base}. Ajoutez des fonds à la trésorerie ou choisissez un budget plus petit."),
    }
}

/// Comme `regles_mandat`, avec le capital de toute la durée (budget × périodes). Le champ facultatif
/// `depot_sompi` met moins au départ (petit coffre rechargé ensuite) : entre une période de budget et
/// ce capital. Le contrat ne change pas : seul le montant placé à la création change.
fn regles_mandat_capital(v: &Value) -> Res<(crate::Regles, Option<i64>, u64)> {
    let (mut r, duree) = regles_mandat_brut(v)?;
    let capital = r.depot;
    if let Some(d) = v["depot_sompi"].as_u64() {
        let min = depot_minimum(&r).min(capital);
        if d < min || d > capital {
            return Err(format!("montant de départ hors bornes : entre une période de budget ({} unités) et le capital de toute la durée ({} unités)", min, capital).into());
        }
        r.depot = d;
    } else if !v["depot_sompi"].is_null() {
        return Err("montant de départ invalide".into());
    }
    Ok((r, duree, capital))
}

fn regles_mandat_brut(v: &Value) -> Res<(crate::Regles, Option<i64>)> {
    let (Some(b), Some(p), Some(m)) = (v["budget_sompi"].as_i64(), v["periode_daa"].as_i64(), v["plafond_sompi"].as_i64()) else {
        return Err("budget, période et plafond par achat requis".into());
    };
    // Nombre de pièces : une par défaut ; de 1 à 4 sur demande explicite (borne multipliée d'autant).
    let pieces = match &v["pieces"] {
        Value::Null => None,
        k => Some(k.as_i64().ok_or("nombre de pièces invalide")?),
    };
    let mut r = crate::Regles::calculer_k(b, p, m, pieces)?;
    let duree = v["duree_jours"].as_i64().filter(|j| *j > 0);
    if let Some(j) = duree {
        if j > 366 {
            return Err("durée du mandat : 366 jours au plus".into());
        }
        let periodes = (j * crate::JOUR_DAA + p - 1) / p;
        r.depot = (b as u64).saturating_mul(periodes as u64).max(100_000_000);
    }
    Ok((r, duree))
}

/// Règles telles que l'utilisateur les lit (budget sur sa période, plafond, expositions).
fn regles_json(r: &crate::Regles) -> Value {
    json!({
        "budget_sompi": r.budget,
        "periode_daa": r.periode_daa,
        "periode_secondes": r.periode_daa / 10,
        "plafond_par_achat_sompi": r.plafond,
        "exposition_immediate_max_sompi": r.capacite * r.pieces.max(1),
        "pieces": r.pieces.max(1),
        "pieces_explication": crate::coffre092::avertissement_pieces(r),
        "maximum_24h_sompi": r.maximum_sur(crate::JOUR_DAA),
        "maximum_periode_sompi": r.maximum_sur(r.periode_daa),
        "recharge_secondes": r.recharge_daa / 10,
        "depot_initial_sompi": r.depot,
        // le mandat : capital alloué = perte maximale garantie sur toute sa vie
        "capital_alloue_sompi": r.depot,
        "perte_max_mandat_sompi": r.depot,
        "frais_max_par_achat_sompi": 3_000_000,
        // compatibilité
        "budget_garanti_par_periode_sompi": r.budget,
        "reserve_sompi": r.capacite,
    })
}

/// Mouvements d'un coffre, chacun sous son vrai nom : achat de l'agent, reprise vers l'adresse de
/// retour, dépôt reçu au sas puis versé, ajout depuis la trésorerie, ouverture. Plus récents d'abord.
fn mouvements(e: &crate::coffre::EtatCoeur) -> Vec<Value> {
    let repris: std::collections::HashSet<&str> = e.retraits.iter().map(|r| r.txid.as_str()).collect();
    let ouverture = e.genese.as_ref().map(|g| g.txid.clone()).or_else(|| e.apports.first().map(|a| a.txid.clone()));
    let retour = e.retour.clone();
    let mut v: Vec<Value> = e
        .achats
        .iter()
        // Anciennes lectures (avant la correction) : une reprise a pu être notée comme un achat.
        .filter(|a| !repris.contains(a.txid.as_str()))
        .map(|a| json!({ "genre": "achat", "txid": a.txid, "destinataire": format!("tx {}", &a.txid[..a.txid.len().min(12)]), "montant_sompi": a.sompi, "frais_sompi": 0, "instant_daa": a.daa }))
        .collect();
    v.extend(e.retraits.iter().map(|r| json!({ "genre": "reprise", "txid": r.txid, "destinataire": retour, "montant_sompi": r.sompi, "frais_sompi": 0, "instant_daa": r.daa })));
    // Les pièces d'une même transaction forment un seul mouvement.
    let mut vus: Vec<(String, u64, u64)> = vec![];
    for a in &e.apports {
        match vus.iter_mut().find(|x| x.0 == a.txid) {
            Some(x) => x.1 += a.sompi,
            None => vus.push((a.txid.clone(), a.sompi, a.daa)),
        }
    }
    for (txid, sompi, daa) in vus {
        let genre = if Some(&txid) == ouverture.as_ref() { "ouverture" } else if e.versements.contains(&txid) { "depot_verse" } else { "apport" };
        v.push(json!({ "genre": genre, "txid": txid, "montant_sompi": sompi, "frais_sompi": 0, "instant_daa": daa }));
    }
    v.sort_by_key(|m| std::cmp::Reverse(m["instant_daa"].as_u64().unwrap_or(0)));
    v
}

/// Archive laissée par la fermeture d'un coffre à lignée (la plus récente), avec sa date.
fn archive_fermee(etat: &str) -> Option<(std::path::PathBuf, u64)> {
    let p = std::path::Path::new(etat);
    let dossier = p.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    let prefixe = format!("{}.ferme-", p.file_name()?.to_str()?.trim_end_matches(".json"));
    fs::read_dir(dossier)
        .ok()?
        .filter_map(|d| d.ok())
        .filter(|d| d.file_name().to_str().is_some_and(|n| n.starts_with(&prefixe) && n.ends_with(".json")))
        .filter_map(|d| Some((d.path(), d.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs())))
        .max_by_key(|x| x.1)
}

/// Le coffre de ce mandat a-t-il été fermé (et n'y en a-t-il pas d'autre ouvert) ? Fermer est
/// définitif : la fiche le dit, avec la date, l'adresse de retour et les preuves.
fn fermeture_json(a: &agents::Agent, tresorerie: &str) -> Option<Value> {
    let archive = archive_fermee(&a.etat);
    if a.ferme.is_none() && archive.is_none() {
        return None;
    }
    let e: Option<crate::coffre::EtatCoeur> = archive.as_ref().and_then(|(p, _)| fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok());
    let f = a.ferme.clone();
    let le = f.as_ref().map(|f| f.le).or(archive.as_ref().map(|x| x.1)).unwrap_or(0);
    let retour = f.as_ref().and_then(|f| f.retour.clone()).or_else(|| a.retour.clone()).or_else(|| e.as_ref().and_then(|e| e.retour.clone())).unwrap_or_else(|| tresorerie.to_string());
    let transactions: Vec<String> = f.as_ref().map(|f| f.transactions.clone()).unwrap_or_default();
    let mut historique = e.as_ref().map(mouvements).unwrap_or_default();
    for t in transactions.iter().rev() {
        historique.insert(0, json!({ "genre": "fermeture", "txid": t, "destinataire": retour, "montant_sompi": 0, "frais_sompi": 0, "instant_ms": le * 1000 }));
    }
    Some(json!({
        "le": le,
        "retour": retour,
        "transactions": transactions,
        "preuves": transactions.iter().map(|t| explorer(t)).collect::<Vec<_>>(),
        "automatique": f.as_ref().is_some_and(|f| f.automatique),
        "historique": historique,
        "explication": "Coffre fermé définitivement : tout ce qu'il contenait est revenu à l'adresse de retour. Un coffre fermé ne se rouvre pas ; créez-en un nouveau.",
    }))
}

/// Note la fermeture d'un coffre réussie (transactions séparées par des virgules).
fn noter_fermeture(defaut: &str, a: &agents::Agent, txids: &str, tresorerie: &str, automatique: bool) {
    let transactions = txids.split(',').map(str::trim).filter(|t| t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit())).map(String::from).collect();
    let f = agents::Fermeture { le: crate::double_auth::maintenant(), transactions, retour: Some(a.retour.clone().unwrap_or_else(|| tresorerie.to_string())), automatique };
    let _ = agents::marquer_ferme(defaut, &a.id, f);
}

fn origine() -> Option<Etat> {
    serde_json::from_str(&fs::read_to_string(state_path().replace(".json", "-origine.json")).ok()?).ok()
}

/// Tableau de bord du coffre (cœur v0.6) : tout est lu sur le nœud (les pièces de l'adresse).
async fn tableau(owner: &Keypair, agent: &Keypair, cours: Option<Value>) -> Res<Value> {
    // Ancien coffre v0.5.1 : seulement s'il n'y a pas de coffre v0.6 (l'origine d'un ancien coffre
    // gelé peut rester sur le disque).
    if crate::coffre::charger().is_none() && (crate::load_state().is_ok() || origine().is_some()) {
        return tableau_ancien(owner, agent, cours).await;
    }
    let pk = xonly(owner);
    let rg = crate::regles();
    let regles = regles_json(&rg);
    let adresse = address(owner).to_string();
    let commun = json!({ "tarif_reference_sompi": tarif_reference(), "qr_adresse": qr(&adresse), "mot_de_passe_requis": std::env::var("PROPRIETAIRE_CLE").is_ok() });
    let Some(mut etat) = crate::coffre::charger() else {
        let mut r = json!({ "sante": "aucun", "regles": regles, "cours": cours, "adresse_proprietaire": adresse });
        fusion(&mut r, &commun);
        return Ok(r);
    };
    let c = connect_silencieux().await?;
    let v = crate::coffre::vue(&c, &pk, &crate::agent_pk(agent)).await;
    let solde_proprio: Res<u64> = async { Ok(c.get_utxos_by_addresses(vec![address(owner)]).await?.iter().map(|u| u.utxo_entry.amount).sum()) }.await;
    // Coffre à lignée : adresse de dépôt (recalculée et signée, jamais lue telle quelle) et dépôts en attente.
    let depot = depot_json(&c, owner, agent, &mut etat).await;
    liberer(&c).await?;
    let (mut v, solde_proprio) = (v?, solde_proprio?);
    if crate::coffre::suivre(&mut etat, &v.pieces, v.now) {
        crate::coffre::memoriser(&etat);
        v.etat = Some(etat.clone()); // la courbe affichée part des dates recalées (R57)
    }
    let solde = v.solde();
    let apports = v.apports();
    // Perte nette depuis la création : ce qui est sorti du coffre (paiements et frais).
    let depense = apports.saturating_sub(solde);
    let reserve = crate::coeur_plancher();
    let sante = if solde == 0 || solde <= reserve { "epuise" } else if depense * 5 >= apports * 4 { "alerte" } else { "normal" };
    let jour = crate::JOUR_DAA as u64;
    let delai_s = |montant: u64| crate::coffre::delai(&v.coeur, &v.pieces, v.now, montant + FEE).map(|d| d / 10);
    // La promesse faite à la création : perte nette maximale à chaque date (spec v0.6, §1b).
    let courbe: Vec<Value> = [0u64, 3_600, 86_400, 7 * 86_400, 30 * 86_400, 90 * 86_400]
        .iter()
        .map(|s| json!({ "secondes": s, "perte_max_sompi": v.courbe(etat.cree_daa + s * 10) }))
        .collect();
    // Achats de l'agent reconnus sur la chaîne (dépense frais compris), reprises vers l'adresse de
    // retour, dépôts versés, ajouts : chacun sous son nom (une reprise n'est jamais un achat).
    let historique: Vec<Value> = mouvements(&etat);
    let mut r = json!({
        "sante": sante,
        "regles": regles,
        "solde_coffre_sompi": solde,
        "exposition_immediate_sompi": v.immediate(),
        "pire_24h_sompi": v.fenetre(jour),
        "risque_pieces": v.pieces.iter().map(|p| json!({ "params": { "capacite": v.coeur.capacite, "periode": v.coeur.periode }, "creation": p.creation.unwrap_or(v.now), "valeur": p.valeur })).collect::<Vec<_>>(),
        "risque_now": v.now,
        "reserve_technique_sompi": reserve.min(solde),
        "depense_periode_sompi": depense,
        "depense_depuis_creation_sompi": depense,
        "apports_sompi": apports,
        "courbe": courbe,
        "perte_nette_depuis_creation_sompi": depense,
        "courbe_maintenant_sompi": v.courbe(v.now),
        "prochain_achat_min_secondes": delai_s(2_000_000),
        "prochain_achat_plafond_secondes": delai_s((rg.plafond as u64).saturating_sub(FEE)),
        "solde_proprietaire_sompi": solde_proprio,
        "adresse_proprietaire": adresse,
        // v0.7 : seule destination possible du gel et du retrait, même avec la clé du propriétaire.
        "adresse_retour": crate::coffre::adresse_retour(v.etat.as_ref(), &xonly(owner)).map(|a| a.to_string()).ok(),
        "retour_protege": v.coeur.retour.is_some() && v.etat.as_ref().is_some_and(|e| e.retour.is_some()),
        "historique": historique,
        "cours": cours,
        "technique": {
            "reseau": "Kaspa testnet-10",
            "contrat": if v.lignee.is_some() { "Plafond, cœur v0.9.2 (sans mémoire, lignée de pièces, adresse de retour, covenant SilverScript)" } else if v.coeur.retour.is_some() { "Plafond, cœur v0.7 (sans mémoire, adresse de retour, covenant SilverScript)" } else { "Plafond, cœur v0.6 (sans mémoire, covenant SilverScript)" },
            "lignee": v.lignee.map(|x| x.to_string()),
            "adresse_coffre": v.adresse,
            "pieces": v.pieces.len(),
            "capacite_sompi": v.coeur.capacite,
            "periode_daa": v.coeur.periode,
            "empreinte_source_contrat": hex::encode(blake2b_simd::Params::new().hash_length(32).hash(if v.lignee.is_some() { crate::coeur::SOURCE_V092 } else { crate::coeur::SOURCE }.as_bytes()).as_bytes()),
        },
    });
    // W11 : âge d'une pièce remis à zéro sans dépôt, hors de cet outil (clé du propriétaire).
    if !etat.ages_remis.is_empty() {
        r["ages_remis"] = json!(etat.ages_remis);
    }
    if v.lignee.is_some() {
        // Nombre RÉEL de pièces : celui de la création, engagé par la lignée. S'il diffère des
        // règles (création sur-allouée, règles modifiées), les chiffres affichés suivent le réel.
        if let Ok(k) = crate::coffre092::k_reel(&v.coeur, &etat) {
            let reelles = crate::Regles { pieces: k as i64, ..rg };
            r["pieces_reelles"] = json!(k);
            r["regles"]["pieces"] = json!(k);
            r["regles"]["exposition_immediate_max_sompi"] = json!(reelles.capacite * k as i64);
            r["regles"]["maximum_24h_sompi"] = json!(reelles.maximum_sur(crate::JOUR_DAA));
            r["regles"]["maximum_periode_sompi"] = json!(reelles.maximum_sur(reelles.periode_daa));
            r["regles"]["pieces_explication"] = json!(crate::coffre092::avertissement_pieces(&reelles));
            r["alerte_pieces"] = json!(crate::coffre092::ecart_pieces(rg.pieces, k, v.coeur.capacite));
        }
        // L1 : ce qui est à l'adresse sans porter la lignée n'est pas le coffre ; affiché à part.
        r["hors_lignee_sompi"] = json!(v.hors_lignee.iter().map(|p| p.valeur).sum::<u64>());
        r["hors_lignee_pieces"] = json!(v.hors_lignee.len());
        r["depot"] = depot;
        // Les trois gestes du propriétaire : Ajouter, Reprendre, Fermer.
        r["gestes"] = json!(["ajouter", "reprendre", "fermer"]);
        if let Some(rp) = crate::coffre092::reprise_possible(&v.coeur, &v.pieces, v.now) {
            r["reprise"] = json!({ "maximum_sompi": rp.maximum, "frais_sompi": rp.frais, "attente_secondes": rp.attente_secondes,
                "explication": "Reprendre renvoie une partie du coffre à l'adresse de retour sans le fermer. Une courte attente peut être demandée après un achat ou un ajout. Fermer est immédiat et définitif." });
        }
    }
    fusion(&mut r, &commun);
    Ok(r)
}

/// Adresse de dépôt d'un coffre à lignée, pour le tableau de bord. L5 : rien n'est publié tant que
/// la création n'est pas confirmée ; S7 : l'adresse est recalculée et signée ; S6 : le minimum est dit.
async fn depot_json(c: &kaspa_wrpc_client::KaspaRpcClient, owner: &Keypair, agent: &Keypair, etat: &mut crate::coffre::EtatCoeur) -> Value {
    if crate::coffre::lignee_de(Some(etat)).is_none() {
        return Value::Null;
    }
    let coeur = match crate::coffre::coeur_de(&xonly(owner), &crate::agent_pk(agent)) {
        Ok(c) => c,
        Err(e) => return json!({ "publie": false, "raison": e.to_string() }),
    };
    if etat.attestation.is_none() {
        // Sans attendre : si la création n'est pas encore inscrite, on le dit et on réessaiera.
        let inscrite = match coeur.artifact_lignee() {
            Ok(art) => crate::coffre::pieces(c, &art).await.map(|ps| ps.iter().any(|p| p.creation.is_some())).unwrap_or(false),
            Err(_) => false,
        };
        if !inscrite {
            return json!({ "publie": false, "raison": "création du coffre pas encore confirmée par le réseau" });
        }
        if let Err(e) = crate::coffre092::publier_depot(c, owner, &coeur, etat).await {
            return json!({ "publie": false, "raison": e.to_string() });
        }
    }
    let fiche = match crate::coffre092::fiche(&coeur.owner, &coeur.agent) {
        Ok(f) => f,
        Err(e) => return json!({ "publie": false, "raison": e.to_string() }),
    };
    let attente = match crate::coffre092::sas_de(&coeur, etat) {
        Ok(sas) => crate::coffre092::depots(c, &sas).await.unwrap_or_default(),
        Err(_) => vec![],
    };
    // Petits dépôts : trop petits pour être versés, et même pour être renvoyés par la fermeture.
    // Seul le renvoi assisté (frais payés par la trésorerie) les rend : /api/depot/renvoyer-petits.
    let petits = crate::coffre092::petits_du_sas(etat, owner, &attente).unwrap_or_default();
    json!({
        "publie": true,
        "adresse": fiche.adresse_depot,
        "qr": qr(&fiche.adresse_depot),
        "minimum_sompi": fiche.depot_minimal_sompi,
        "frais_max_sompi": fiche.max_frais_sompi,
        "en_attente_sompi": attente.iter().map(|d| d.1).sum::<u64>(),
        "en_attente": attente.len(),
        "sous_le_minimum": attente.iter().filter(|d| d.1 < fiche.depot_minimal_sompi).count(),
        // Sous le minimum mais assez gros pour payer leurs frais : la fermeture les renvoie.
        "sous_le_minimum_renvoyables": attente.iter().filter(|d| d.1 < fiche.depot_minimal_sompi && d.1 >= petits.seuil).count(),
        "petits": petits.nombre,
        "petits_sompi": petits.sompi,
        "petits_frais_estimes_sompi": petits.frais_estimes,
        "petits_seuil_sompi": petits.seuil,
        // Confirmés et au-dessus du minimum : la console les verse d'elle-même (sans clé).
        "a_verser": attente.iter().filter(|d| d.2 && d.1 >= fiche.depot_minimal_sompi).count(),
        "en_confirmation": attente.iter().filter(|d| !d.2).count(),
        "fiche": fiche,
        "explication": "Tout ce qui est envoyé à cette adresse ne peut que recharger ce coffre ou revenir à votre adresse de retour. Transmettez la fiche, pas seulement l'adresse : le payeur peut la vérifier.",
    })
}

/// Tableau de bord d'un ancien coffre v0.5.1 (historique vérifié saut par saut).
async fn tableau_ancien(owner: &Keypair, agent: &Keypair, cours: Option<Value>) -> Res<Value> {
    let pk = xonly(owner);
    let rg = crate::regles();
    let regles = regles_json(&rg);
    let cours_json = cours;
    let adresse = address(owner).to_string();
    let commun = json!({ "tarif_reference_sompi": tarif_reference(), "qr_adresse": qr(&adresse), "mot_de_passe_requis": std::env::var("PROPRIETAIRE_CLE").is_ok() });
    let Some(orig) = origine() else {
        let mut r = json!({ "sante": "aucun", "regles": regles, "cours": cours_json, "adresse_proprietaire": adresse });
        fusion(&mut r, &commun);
        return Ok(r);
    };
    // Historique vérifié depuis l'origine (chaîne du nœud, chaque saut recalculé ; indexeur en repli).
    let c = connect_silencieux().await?;
    let (issue, _, historique): (retrouver::Issue, usize, Vec<Mouvement>) = match crate::retrouver_lignee(&c, &pk, agent, &orig).await {
        Ok(r) => r,
        Err(e) => {
            liberer(&c).await?;
            return Err(e);
        }
    };
    // Bénéficiaire lisible : adresse plutôt que script brut ; plus récent en premier.
    let historique: Vec<Value> = historique
        .iter()
        .rev()
        .take(50)
        .map(|m| {
            let mut v = serde_json::to_value(m).unwrap_or(Value::Null);
            if let Some(h) = &m.destinataire {
                let adr = hex::decode(h).ok().and_then(|octets| {
                    let spk = kaspa_consensus_core::tx::ScriptPublicKey::new(0, octets.into());
                    kaspa_txscript::extract_script_pub_key_address(&spk, Prefix::Testnet).ok().map(|a| a.to_string())
                });
                v["destinataire"] = adr.map(Value::String).unwrap_or(Value::String(h.clone()));
            }
            v
        })
        .collect();
    let solde_proprio: u64 = c.get_utxos_by_addresses(vec![address(owner)]).await?.iter().map(|u| u.utxo_entry.amount).sum();
    let etat = match issue {
        retrouver::Issue::Ferme { txid } => {
            liberer(&c).await?;
            let mut r = json!({ "sante": "gele", "gel": txid, "regles": regles, "historique": historique, "cours": cours_json,
                "solde_proprietaire_sompi": solde_proprio, "adresse_proprietaire": adresse });
            fusion(&mut r, &commun);
            return Ok(r);
        }
        retrouver::Issue::Courant(mut e) => {
            e.valeur = montant_coffre(&c, &pk, agent, &e).await?;
            save_state(&e)?;
            e
        }
    };
    let creation = creation_coffre(&c, &pk, agent, &etat).await?;
    let now = (virtual_daa(&c).await? - DAA_MARGIN) as i64;
    liberer(&c).await?;
    let p = VaultParams::pour(&pk, agent, etat.tokens, etat.last_daa);
    let disponible = p.available(now, creation);
    let depense_periode: i64 = historique
        .iter()
        .filter(|m| m["genre"] == "achat" && m["instant_daa"].as_i64().is_some_and(|t| t > now - rg.periode_daa))
        .map(|m| m["montant_sompi"].as_i64().unwrap_or(0) + m["frais_sompi"].as_i64().unwrap_or(0))
        .sum();
    let min_achat = 2_000_000 + FEE as i64;
    // État vu par l'utilisateur : part du budget de la période déjà consommée (une attente de recharge
    // de quelques minutes n'est pas une alerte).
    let presque = depense_periode * 5 >= rg.budget * 4;
    let sante = if presque && disponible < min_achat { "epuise" } else if presque { "alerte" } else { "normal" };
    // Réserve technique : sous ce solde, plus aucun paiement n'est diffusable (masse de stockage,
    // KIP-9) ; elle reste dans le coffre jusqu'à ce que le propriétaire la récupère.
    let reserve = masse::survival_floor(FEE) as i64;
    // Moteur de risque (spec/moteur-de-risque.md) : bornes garanties par le contrat, sans déduire la
    // réserve technique (borne prudente : le chiffre affiché n'est jamais en dessous du vrai pire cas).
    let a = p.available(now, creation).clamp(0, etat.valeur as i64);
    let expo = a;
    let pire_24h = (a as i128 + p.capacity as i128 * crate::JOUR_DAA as i128 / p.refill_period.max(1) as i128).min(etat.valeur as i128) as i64;
    let mut r = json!({
        "sante": sante,
        "regles": regles,
        "solde_coffre_sompi": etat.valeur,
        "exposition_immediate_sompi": expo,
        "pire_24h_sompi": pire_24h,
        "reserve_technique_sompi": reserve.min(etat.valeur as i64),
        "depense_periode_sompi": depense_periode,
        "solde_proprietaire_sompi": solde_proprio,
        "adresse_proprietaire": adresse,
        "historique": historique,
        "cours": cours_json,
        "technique": {
            "reseau": "Kaspa testnet-10",
            "contrat": "AgentBudget v0.5.1 (covenant SilverScript)",
            "lignee": etat.cov_id,
            "sortie_courante": format!("{}:{}", etat.txid, etat.index),
            "explorateur": explorer(&etat.txid),
            "empreinte_source_contrat": hex::encode(blake2b_simd::Params::new().hash_length(32).hash(include_str!("../../contracts/agent_budget.sil").as_bytes()).as_bytes()),
        },
    });
    fusion(&mut r, &commun);
    Ok(r)
}

fn fusion(r: &mut Value, commun: &Value) {
    if let (Some(a), Some(b)) = (r.as_object_mut(), commun.as_object()) {
        for (k, v) in b {
            a.insert(k.clone(), v.clone());
        }
    }
}

/// P9 : le journal de la console (adresses, montants, identifiants de mandat) est rangé dans le
/// dossier du compte, celui du fichier d'état par défaut, et jamais dans le dossier de lancement.
fn chemin_journal() -> std::path::PathBuf {
    let etat = etat_par_defaut();
    let dossier = std::path::Path::new(&etat).parent().filter(|p| !p.as_os_str().is_empty()).map(std::path::Path::to_path_buf).unwrap_or_else(|| ".".into());
    dossier.join("console-journal.jsonl")
}

fn journal(entree: Value) {
    use std::io::Write;
    let ligne = json!({ "instant": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), "action": entree });
    let chemin = chemin_journal();
    if let Some(d) = chemin.parent() {
        let _ = fs::create_dir_all(d);
    }
    // Lisible par le seul utilisateur (0600, ou liste d'accès privée sous Windows) dès sa création ;
    // un journal laissé plus ouvert par une version précédente est restreint au passage.
    if !chemin.exists() {
        let _ = crate::prive::creer(&chemin);
    } else if !crate::prive::est_prive(&chemin).unwrap_or(true) {
        let _ = crate::prive::proteger(&chemin);
    }
    if let Ok(mut f) = fs::OpenOptions::new().append(true).open(&chemin) {
        let _ = writeln!(f, "{ligne}");
    }
    crate::sobriete::borner(&chemin.to_string_lossy(), crate::sobriete::JOURNAL_MAX);
}

/// La démo ouvre la console dans le navigateur par défaut (rien à recopier pour la filmer).
pub static OUVRIR_NAVIGATEUR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Réseau de test : adresse d'un second portefeuille créé avec le compte, proposée comme adresse de
/// retour des nouveaux mandats. Le développeur voit tout de suite un gel partir ailleurs que vers sa
/// trésorerie. Sa clé est sur le même ordinateur : elle sert à essayer, pas à se protéger.
pub static RETOUR_TEST: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// Fichier (chiffré) de la clé de ce portefeuille de retour de test : sert au bouton « Envoyer ».
static RETOUR_TEST_CLE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Parcours « Je n'ai rien » : adresse du portefeuille de retour qui vient d'être affiché (phrase
/// en attente de ressaisie), puis adresse confirmée par la ressaisie. Seules des ADRESSES sont
/// gardées ici, en mémoire : la phrase de secours ne l'est jamais, nulle part.
static RETOUR_AFFICHE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static RETOUR_CONFIRME: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Adresse de retour d'un nouveau mandat, selon la situation choisie (src/retour.rs). Vérifiée
/// côté serveur aussi : la page ne peut pas sauter une étape.
fn retour_du_mandat(v: &Value, tresorerie: &str) -> Res<Option<String>> {
    use crate::retour::{Profil, controler, message_a_signer, signature_valide};
    let saisie = v["retour"].as_str().map(str::trim).filter(|a| !a.is_empty());
    let Some(profil) = v["retour_profil"].as_str() else {
        // Ancien appel, sans situation : vide = la trésorerie ; sinon l'adresse, validée.
        return saisie.map(|a| crate::coffre::valider_retour(a).map(|adr| adr.to_string())).transpose();
    };
    let profil = Profil::lire(profil)?;
    let c = controler(profil, saisie.ok_or("adresse de retour manquante")?, v["retour_confirmation"].as_str(), &[], Some(tresorerie))?;
    match profil {
        Profil::Portefeuille => {
            // La signature est facultative (tous les portefeuilles ne signent pas de message) ; fournie, elle doit être juste.
            if let Some(sig) = v["retour_signature"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
                if !signature_valide(&c.adresse, &message_a_signer(&c.adresse), sig) {
                    return Err("la signature ne correspond pas à cette adresse et à ce message : mandat non créé".into());
                }
            }
            if v["retour_verifiee"].as_bool() != Some(true) {
                return Err("confirmez que l'adresse affichée est bien celle de votre portefeuille".into());
            }
        }
        Profil::Plateforme => {
            if v["retour_avertissement_lu"].as_bool() != Some(true) {
                return Err("confirmez avoir lu l'avertissement : cette adresse sera figée dans le coffre".into());
            }
        }
        Profil::Nouveau => {
            let confirmee = RETOUR_CONFIRME.lock().unwrap_or_else(|e| e.into_inner()).clone();
            if confirmee.as_deref() != Some(c.adresse.to_string().as_str()) {
                return Err("le portefeuille de retour n'a pas été vérifié par la ressaisie de ses 24 mots".into());
            }
        }
    }
    Ok(Some(c.adresse.to_string()))
}

/// P2 (intrusion du 29 nov. 2026) : ce mandat renverrait-il les fonds ailleurs que vers une clé gardée
/// par cette console (la trésorerie, ou le portefeuille de retour de test dont l'envoi demande déjà
/// le mot de passe) ? Créer un tel mandat puis le fermer revient à envoyer la trésorerie à cette
/// adresse : sans ce contrôle, le lien de session seul suffisait, sans mot de passe ni code.
fn retour_hors_ordinateur(v: &Value, tresorerie: &str) -> bool {
    let test = RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()).clone();
    retour_du_mandat(v, tresorerie).ok().flatten().is_some_and(|r| r != tresorerie && test.as_deref() != Some(r.as_str()))
}

/// Mode essai (interface d'essai, réseau de test) : compte créé sans mot de passe, dossier du compte.
/// Le fichier `essai.json` garde la source de la clé en clair : des TKAS sans valeur, rien d'autre.
pub static ESSAI: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn chemin_essai(dossier: &str) -> std::path::PathBuf {
    std::path::Path::new(dossier).join("essai.json")
}

fn est_essai() -> bool {
    ESSAI.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// Coffret du mode essai : relu, ou créé et écrit en clair (lisible par le seul utilisateur).
fn coffret_essai(dossier: &str) -> Res<cle::Coffret> {
    let chemin = chemin_essai(dossier);
    if let Ok(t) = fs::read_to_string(&chemin) {
        let v: Value = serde_json::from_str(&t)?;
        let e = hex::decode(v["entropie"].as_str().ok_or("essai.json illisible")?)?;
        return Ok(cle::Coffret { entropie: zeroize::Zeroizing::new(e), totp: None });
    }
    let c = cle::nouveau_coffret()?;
    let contenu = json!({
        "avertissement": "Mode essai (réseau de test) : clé NON protégée par un mot de passe. Fonds sans valeur uniquement. Pour la protéger : Paramètres > Sécurité > Protéger ce compte.",
        "entropie": hex::encode(&*c.entropie),
    });
    crate::prive::ecrire(&chemin, serde_json::to_string_pretty(&contenu)?.as_bytes())?;
    journal(json!({ "compte": "créé en mode essai (sans mot de passe)" }));
    Ok(c)
}

/// Faut-il ouvrir le mode essai ? Oui s'il existe déjà, ou s'il n'y a encore aucun compte (premier
/// lancement), sauf si `PLAFOND_PROTEGE` demande le parcours avec mot de passe.
pub fn mode_essai(dossier: &str) -> bool {
    if chemin_essai(dossier).exists() {
        return true;
    }
    !std::path::Path::new(&fichiers_compte(dossier).cle).exists() && std::env::var("PLAFOND_PROTEGE").is_err()
}

/// Interface d'essai : la console s'ouvre tout de suite, sans écran de mot de passe. Clé du
/// propriétaire depuis `essai.json`, clés d'agent chiffrées par elle (comme un compte protégé),
/// portefeuille de retour de test. « Protéger ce compte » passe ensuite au parcours complet.
pub fn lancer_essai(handle: Handle, dossier: String) -> Res<()> {
    fs::create_dir_all(&dossier)?;
    let fichiers = fichiers_compte(&dossier);
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(fichiers.etat.clone());
    let owner = cle::cle_du_coffret(&coffret_essai(&dossier)?)?;
    let enveloppe = cle::Enveloppe::du_proprietaire(&owner);
    let chemin = fichiers.agent.as_str();
    let agent: agents::Principal = match agents::lire_cle_stockee(chemin)? {
        Some(agents::CleStockee::Chiffree(f)) => enveloppe.dechiffrer(&f)?.into(),
        Some(agents::CleStockee::Claire(k)) => {
            agents::ecrire_cle(std::path::Path::new(chemin), &k, Some(&enveloppe))?;
            k.into()
        }
        None => {
            let k = cle::nouvelle()?;
            agents::ecrire_cle(std::path::Path::new(chemin), &k, Some(&enveloppe))?;
            k.into()
        }
    };
    let retour = portefeuille_retour_test(&dossier, &enveloppe)?;
    *RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(retour.clone());
    *ESSAI.lock().unwrap_or_else(|e| e.into_inner()) = Some(dossier.clone());
    println!("{}", crate::langue::trf(format!("Mode essai (réseau de test) : pas de mot de passe. Trésorerie : {}", address(&owner)), format!("Trial mode (test network): no password. Treasury: {}", address(&owner))));
    println!("{}", crate::langue::trf(format!("Adresse de retour de test : {retour}"), format!("Test return address: {retour}")));
    let session = std::sync::Arc::new(Session::nouvelle()?);
    let serveur = tiny_http::Server::http(format!("127.0.0.1:{PORT}")).map_err(|e| format!("écoute 127.0.0.1:{PORT} : {e}"))?;
    annoncer_lien("Plafond", &session)?;
    servir(&serveur, &session, handle, owner, agent, None, Some(enveloppe));
    Ok(())
}

/// « Protéger ce compte » : la même phrase (donc les mêmes adresses et les mêmes clés d'agent) est
/// chiffrée par un mot de passe dans `proprietaire.json`, puis `essai.json` est effacé. Au prochain
/// lancement, la console demande le mot de passe et propose de sauvegarder les 24 mots.
fn proteger_essai(mot_de_passe: &str) -> Res<()> {
    let dossier = ESSAI.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or("ce compte n'est pas en mode essai")?;
    let fichiers = fichiers_compte(&dossier);
    if std::path::Path::new(&fichiers.cle).exists() {
        return Err("un compte protégé existe déjà dans ce dossier".into());
    }
    let c = coffret_essai(&dossier)?;
    let f = cle::chiffrer_coffret(&c, mot_de_passe)?;
    cle::ecrire(&fichiers.cle, &f)?;
    // relu et vérifié avant d'effacer la version en clair
    if cle::cle_du_coffret(&c)?.secret_bytes() != cle::dechiffrer(&cle::lire(&fichiers.cle)?, mot_de_passe)?.secret_bytes() {
        let _ = fs::remove_file(&fichiers.cle);
        return Err("vérification du fichier protégé impossible : mode essai conservé".into());
    }
    ecrire_compte(&fichiers.cle, &Compte::default())?;
    let chemin = chemin_essai(&dossier);
    if let Ok(n) = fs::metadata(&chemin).map(|m| m.len() as usize) {
        let _ = fs::write(&chemin, vec![0u8; n]);
    }
    fs::remove_file(&chemin)?;
    *ESSAI.lock().unwrap_or_else(|e| e.into_inner()) = None;
    journal(json!({ "compte": "protégé par un mot de passe (fin du mode essai)" }));
    Ok(())
}

/// Portefeuille de retour de test du compte (`retour-test.key`, chiffré comme les clés d'agent) :
/// créé au premier lancement, relu ensuite. Seule son adresse sert à la console.
fn portefeuille_retour_test(dossier: &str, enveloppe: &cle::Enveloppe) -> Res<String> {
    let chemin = std::path::Path::new(dossier).join("retour-test.key");
    let ch = chemin.to_string_lossy().into_owned();
    *RETOUR_TEST_CLE.lock().unwrap_or_else(|e| e.into_inner()) = Some(ch.clone());
    let pk = match agents::lire_cle_stockee(&ch)? {
        Some(agents::CleStockee::Chiffree(f)) => secp256k1::PublicKey::from_slice(&hex::decode(&f.publique)?)?.x_only_public_key().0.serialize().to_vec(),
        Some(agents::CleStockee::Claire(k)) => xonly(&k),
        None => {
            let k = cle::nouvelle()?;
            agents::ecrire_cle(&chemin, &k, Some(enveloppe))?;
            journal(json!({ "retour_test": "portefeuille de retour de test créé" }));
            xonly(&k)
        }
    };
    Ok(Address::new(Prefix::Testnet, Version::PubKey, &pk).to_string())
}

/// Ouvre un lien local dans le navigateur par défaut ; un échec n'empêche rien (le lien est affiché).
fn ouvrir_navigateur(lien: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", lien]).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(lien).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(lien).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    if r.is_err() {
        eprintln!("{}", crate::langue::tr("(navigateur non ouvert automatiquement : ouvrez le lien ci-dessus)", "(browser not opened automatically: open the link above)"));
    }
}

/// Durée de vie d'un ticket d'ouverture : le temps d'ouvrir le lien, pas plus.
const TICKET_DUREE: Duration = Duration::from_secs(120);

/// Session de la console (R73). Le jeton de session n'apparaît jamais dans un lien : le lien affiché
/// dans le terminal et remis au navigateur ne porte qu'un ticket à usage unique, valable deux
/// minutes, que la page échange contre le jeton. Les arguments d'une commande étant lisibles par les
/// autres utilisateurs de l'ordinateur, un ticket lu trop tard ne vaut plus rien. Et si quelqu'un
/// l'échange avant le propriétaire, celui-ci le voit (« ce lien a déjà servi ») et reprend la main :
/// chaque échange ouvre une session neuve et ferme la précédente.
pub struct Session {
    jeton: std::sync::Mutex<String>,
    /// Tickets en attente (valeur, échéance).
    tickets: std::sync::Mutex<Vec<(String, Instant)>>,
    /// Tickets déjà échangés ou expirés (pour un message clair ; ils ne valent plus rien).
    servis: std::sync::Mutex<Vec<String>>,
    /// Faux dans les tests à jeton fixe : l'échange rend alors le jeton sans le renouveler.
    tournant: bool,
}

/// Pourquoi un ticket est refusé.
#[derive(Debug, PartialEq)]
pub enum TicketRefuse {
    DejaServi,
    Inconnu,
}

fn alea_hex() -> Res<String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|e| format!("aléa : {e}"))?;
    Ok(hex::encode(b))
}

impl Session {
    pub fn nouvelle() -> Res<Self> {
        Ok(Session { jeton: std::sync::Mutex::new(alea_hex()?), tickets: Default::default(), servis: Default::default(), tournant: true })
    }

    /// Session à jeton fixe, pour les tests des autres protections.
    #[cfg(test)]
    pub fn fixe(jeton: &str) -> Self {
        Session { jeton: std::sync::Mutex::new(jeton.into()), tickets: Default::default(), servis: Default::default(), tournant: false }
    }

    fn ranger_expires(&self, maintenant: Instant) {
        let mut tickets = self.tickets.lock().unwrap_or_else(|e| e.into_inner());
        let mut servis = self.servis.lock().unwrap_or_else(|e| e.into_inner());
        let (vivants, morts): (Vec<_>, Vec<_>) = tickets.drain(..).partition(|(_, fin)| maintenant < *fin);
        *tickets = vivants;
        servis.extend(morts.into_iter().map(|(t, _)| t));
        let trop = servis.len().saturating_sub(64);
        servis.drain(..trop);
    }

    /// Nouveau ticket à usage unique (8 en attente au plus : les plus anciens sont annulés).
    pub fn ticket(&self) -> Res<String> {
        self.ticket_a(Instant::now())
    }

    fn ticket_a(&self, maintenant: Instant) -> Res<String> {
        self.ranger_expires(maintenant);
        let t = alea_hex()?;
        let mut tickets = self.tickets.lock().unwrap_or_else(|e| e.into_inner());
        if tickets.len() >= 8 {
            tickets.remove(0);
        }
        tickets.push((t.clone(), maintenant + TICKET_DUREE));
        Ok(t)
    }

    /// Échange un ticket contre le jeton de session : une seule fois. La session précédente est fermée.
    pub fn echanger(&self, ticket: &str) -> Result<String, TicketRefuse> {
        self.echanger_a(ticket, Instant::now())
    }

    fn echanger_a(&self, ticket: &str, maintenant: Instant) -> Result<String, TicketRefuse> {
        self.ranger_expires(maintenant);
        let trouve = {
            let mut tickets = self.tickets.lock().unwrap_or_else(|e| e.into_inner());
            let i = tickets.iter().position(|(t, _)| egal(t.as_bytes(), ticket.as_bytes()));
            i.map(|i| tickets.remove(i).0)
        };
        let mut servis = self.servis.lock().unwrap_or_else(|e| e.into_inner());
        let Some(t) = trouve else {
            return Err(if servis.iter().any(|s| egal(s.as_bytes(), ticket.as_bytes())) { TicketRefuse::DejaServi } else { TicketRefuse::Inconnu });
        };
        servis.push(t);
        let mut jeton = self.jeton.lock().unwrap_or_else(|e| e.into_inner());
        if self.tournant {
            *jeton = alea_hex().map_err(|_| TicketRefuse::Inconnu)?;
        }
        Ok(jeton.clone())
    }

    fn jeton_ok(&self, presente: Option<String>) -> bool {
        let jeton = self.jeton.lock().unwrap_or_else(|e| e.into_inner());
        presente.is_some_and(|j| egal(j.as_bytes(), jeton.as_bytes()))
    }

    /// Réponse à `POST /api/session` (en-tête `X-Ticket`).
    fn repondre_echange(&self, ticket: Option<String>) -> Rep {
        match self.echanger(ticket.as_deref().unwrap_or("")) {
            Ok(jeton) => {
                journal(json!({ "session": "ouverte par un lien à usage unique" }));
                json_rep(200, json!({ "jeton": jeton }))
            }
            Err(TicketRefuse::DejaServi) => {
                journal(json!({ "session": "lien déjà utilisé présenté de nouveau" }));
                json_rep(410, json!({ "erreur": crate::langue::tr("ce lien a déjà servi ou a expiré (il ne s'ouvre qu'une fois, dans les deux minutes) : appuyez sur Entrée dans le terminal pour en obtenir un nouveau", "this link has already been used or has expired (it opens only once, within two minutes): press Enter in the terminal to get a new one"), "motif": "deja_servi" }))
            }
            Err(TicketRefuse::Inconnu) => json_rep(401, json!({ "erreur": crate::langue::tr("lien invalide : appuyez sur Entrée dans le terminal pour en obtenir un nouveau", "invalid link: press Enter in the terminal to get a new one"), "motif": "inconnu" })),
        }
    }
}

/// Lien affiché dans le terminal et remis au navigateur : il porte un ticket à usage unique dans
/// son fragment (jamais envoyé au serveur dans l'URL), jamais le jeton de session (R73).
fn lien_de_session(port: u16, session: &Session) -> Res<String> {
    Ok(format!("http://127.0.0.1:{port}/#ticket={}", session.ticket()?))
}

/// Affiche le lien d'ouverture, l'ouvre si demandé, puis écoute le clavier : chaque appui sur Entrée
/// affiche un nouveau lien (le précédent ne s'ouvre qu'une fois).
fn annoncer_lien(titre: &str, session: &std::sync::Arc<Session>) -> Res<()> {
    let lien = lien_de_session(PORT, session)?;
    if OUVRIR_NAVIGATEUR.load(std::sync::atomic::Ordering::Relaxed) {
        println!("{}", crate::langue::trf(format!("{titre} s'ouvre dans votre navigateur. Laissez cette fenêtre ouverte : elle fait tourner la console."), format!("{titre} is opening in your browser. Keep this window open: it runs the console.")));
        println!("{}", crate::langue::trf(format!("Si la page ne s'est pas ouverte, collez ce lien dans la barre d'adresse du navigateur : {lien}"), format!("If the page did not open, paste this link into the browser's address bar: {lien}")));
    } else {
        println!("{}", crate::langue::trf(format!("{titre} : ouvrez {lien}"), format!("{titre}: open {lien}")));
    }
    println!("{}", crate::langue::tr("(lien personnel : il ne s'ouvre qu'une fois, dans les deux minutes. Pour un nouveau lien, appuyez sur Entrée ici. Ctrl+C pour arrêter)", "(personal link: it opens only once, within two minutes. For a new link, press Enter here. Ctrl+C to stop)"));
    if OUVRIR_NAVIGATEUR.load(std::sync::atomic::Ordering::Relaxed) {
        ouvrir_navigateur(&lien);
    }
    let s = session.clone();
    std::thread::spawn(move || {
        let mut ligne = String::new();
        // fin de l'entrée (lancement sans terminal) : on arrête d'écouter, la console continue
        while std::io::stdin().read_line(&mut ligne).is_ok_and(|n| n > 0) {
            ligne.clear();
            match lien_de_session(PORT, &s) {
                Ok(l) => println!("{}", crate::langue::trf(format!("Nouveau lien (une seule ouverture, deux minutes ; il ferme la session précédente) : {l}"), format!("New link (opens once, two minutes; it closes the previous session): {l}"))),
                Err(e) => eprintln!("{}", crate::langue::trf(format!("nouveau lien impossible : {e}"), format!("cannot create a new link: {e}"))),
            }
        }
    });
    Ok(())
}

pub fn lancer(handle: Handle, owner: Keypair, agent: Keypair) -> Res<()> {
    let session = std::sync::Arc::new(Session::nouvelle()?);
    let serveur = tiny_http::Server::http(format!("127.0.0.1:{PORT}")).map_err(|e| format!("écoute 127.0.0.1:{PORT} : {e}"))?;
    annoncer_lien("Console du propriétaire", &session)?;
    servir(&serveur, &session, handle, owner, agent, std::env::var("PROPRIETAIRE_CLE").ok(), None);
    Ok(())
}

/// Fichiers du compte dans `dossier` : clé du propriétaire chiffrée, clé de l'agent principal, état.
pub struct FichiersCompte {
    pub cle: String,
    pub agent: String,
    /// Fichier d'état par défaut du compte : son dossier porte le registre des agents.
    pub etat: String,
}

pub fn fichiers_compte(dossier: &str) -> FichiersCompte {
    let p = std::path::Path::new(dossier);
    FichiersCompte {
        cle: p.join("proprietaire.json").to_string_lossy().into_owned(),
        agent: p.join("agent-principal.key").to_string_lossy().into_owned(),
        etat: p.join("etat-coffre.json").to_string_lossy().into_owned(),
    }
}

/// Clés d'agent du compte à son ouverture (mot de passe connu, clé du propriétaire en main). Elles
/// sont chiffrées sur le disque par une clé dérivée de la clé privée du propriétaire (`cle::Enveloppe`,
/// format v2) : la phrase de 24 mots recrée cette clé, donc une restauration garde les agents. Rend
/// l'agent principal et l'enveloppe de la session, qui chiffrera les clés des nouveaux agents.
/// Tout ce qui peut l'être est migré en v2 : clés en clair et ancien format v1 (mot de passe), pour
/// l'agent principal comme pour les mandats du registre. Fichier de l'agent principal :
///  - absent (premier lancement, ou restauration sur un autre ordinateur) : clé neuve, chiffrée ;
///  - en clair ou v1 ouvert par ce mot de passe : migré, l'original est effacé ;
///  - v2 : ouvert par la clé du propriétaire, quel que soit le mot de passe (compte restauré compris) ;
///  - illisible (v1 chiffré sous un ancien mot de passe, ou fichier d'un autre compte) : la clé publique
///    reste lisible et la console n'a besoin que d'elle (surveiller, alimenter, geler restent possibles).
fn cle_agent_compte(fichiers: &FichiersCompte, mot_de_passe: &str, owner: &Keypair) -> Res<(agents::Principal, cle::Enveloppe)> {
    let chemin = fichiers.agent.as_str();
    let enveloppe = cle::Enveloppe::du_proprietaire(owner);
    let mut v1 = None;
    let migration = agents::migrer_fichier(chemin, &enveloppe, Some(mot_de_passe), &mut v1);
    if matches!(migration, Ok(true)) {
        journal(json!({ "agent_principal": "clé chiffrée par la clé du propriétaire (elle était en clair ou à l'ancien format)" }));
    }
    drop(v1);
    let (migrees, restantes) = agents::migrer_cles(&fichiers.etat, &enveloppe, Some(mot_de_passe));
    if migrees > 0 || restantes > 0 {
        journal(json!({ "cles_agent": "chiffrées par la clé du propriétaire", "nombre": migrees, "ancien_format_illisible": restantes }));
    }
    let principal = match agents::lire_cle_stockee(chemin)? {
        Some(agents::CleStockee::Chiffree(f)) => match enveloppe.dechiffrer(&f) {
            Ok(k) => k.into(),
            Err(_) => {
                journal(json!({ "agent_principal": "clé chiffrée sous un ancien mot de passe ou pour un autre compte : clé publique seule" }));
                agents::Principal::publique_seule(secp256k1::PublicKey::from_slice(&hex::decode(&f.publique)?)?)
            }
        },
        // la migration d'une clé en clair a échoué : on ne continue pas avec une clé laissée en clair
        Some(agents::CleStockee::Claire(_)) => return Err(migration.err().unwrap_or_else(|| "clé de l'agent principal restée en clair".into())),
        None => {
            let k = cle::nouvelle()?;
            if let Some(d) = std::path::Path::new(chemin).parent() {
                fs::create_dir_all(d)?;
            }
            agents::ecrire_cle(std::path::Path::new(chemin), &k, Some(&enveloppe))?;
            k.into()
        }
    };
    Ok((principal, enveloppe))
}

/// Console du compte : s'ouvre verrouillée. La page propose de créer le compte (aucun fichier de clé)
/// ou de s'y connecter (mot de passe, puis code à 6 chiffres si la double authentification est active).
/// Rien ne quitte l'ordinateur : il n'y a ni serveur de comptes ni e-mail.
pub fn lancer_compte(handle: Handle, dossier: String) -> Res<()> {
    fs::create_dir_all(&dossier)?;
    let fichiers = fichiers_compte(&dossier);
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(fichiers.etat.clone());
    let session = std::sync::Arc::new(Session::nouvelle()?);
    let serveur = tiny_http::Server::http(format!("127.0.0.1:{PORT}")).map_err(|e| format!("écoute 127.0.0.1:{PORT} : {e}"))?;
    annoncer_lien("Plafond", &session)?;
    let (owner, agent, enveloppe) = porte(&serveur, &session, &fichiers)?;
    println!("{}", crate::langue::tr("Compte ouvert.", "Account open."));
    match portefeuille_retour_test(&dossier, &enveloppe) {
        Ok(a) => {
            println!("{}", crate::langue::trf(format!("Adresse de retour de test (proposée pour les nouveaux mandats) : {a}"), format!("Test return address (suggested for new mandates): {a}")));
            *RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
        }
        Err(e) => eprintln!("{}", crate::langue::trf(format!("portefeuille de retour de test indisponible : {e}"), format!("test return wallet unavailable: {e}"))),
    }
    servir(&serveur, &session, handle, owner, agent, Some(fichiers.cle), Some(enveloppe));
    Ok(())
}

/// Compte ouvert : clé du propriétaire, agent principal, et enveloppe qui chiffre les clés d'agent.
pub type CompteOuvert = (Keypair, agents::Principal, cle::Enveloppe);

/// Phase verrouillée : seules la page, l'état du compte, la création et la connexion répondent.
pub fn porte(serveur: &tiny_http::Server, session: &Session, fichiers: &FichiersCompte) -> Res<CompteOuvert> {
    let port = serveur.server_addr().to_ip().map(|a| a.port()).unwrap_or(PORT);
    // P11 : 127.0.0.1 seulement. La console n'écoute que là ; « localhost » peut désigner [::1], où
    // un autre programme de la machine peut écouter sur le même port et se faire passer pour elle.
    let (hotes, origines) = ([format!("127.0.0.1:{port}")], [format!("http://127.0.0.1:{port}")]);
    let mut garde = Garde::neuve();
    // Corps lu et réponse écrite hors de la boucle (src/entree.rs) : un client lent ne fige rien.
    let ouvert = crate::entree::boucle(serveur, CORPS_MAX, crate::entree::sans_priorite, |req, corps_recu| {
        let entetes: Vec<(String, String)> = req.headers().iter().map(|h| (h.field.as_str().as_str().to_ascii_lowercase(), h.value.as_str().to_string())).collect();
        let entete = |nom: &str| entetes.iter().find(|(k, _)| k == &nom.to_ascii_lowercase()).map(|(_, v)| v.clone());
        let chemin = req.url().split('?').next().unwrap_or("").to_string();
        let methode = req.method().as_str().to_string();
        let mut ouvert = None;
        let rep = if !entete("Host").is_some_and(|h| hotes.contains(&h)) {
            json_rep(421, json!({ "erreur": crate::langue::tr("hôte non autorisé", "host not allowed") }))
        } else if methode == "GET" && chemin == "/" {
            reponse(200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec())
        } else if methode == "GET" && chemin == "/favicon.ico" {
            // Le navigateur la demande sans jeton : réponse vide plutôt qu'un 401 dans sa console.
            reponse(204, "image/x-icon", Vec::new())
        } else if methode == "POST" && chemin == "/api/session" {
            if entete("Origin").is_none_or(|o| origines.contains(&o)) { session.repondre_echange(entete("X-Ticket")) } else { json_rep(403, json!({ "erreur": crate::langue::tr("origine refusée", "origin refused") })) }
        } else if !session.jeton_ok(entete("X-Jeton")) {
            json_rep(401, json!({ "erreur": crate::langue::tr("session fermée : dans la fenêtre du terminal où Plafond tourne, appuyez sur Entrée, puis ouvrez le nouveau lien affiché", "session closed: in the terminal window where Plafond is running, press Enter, then open the new link shown") }))
        } else if methode == "POST" && !entete("Origin").is_none_or(|o| origines.contains(&o)) {
            json_rep(403, json!({ "erreur": crate::langue::tr("origine refusée", "origin refused") }))
        } else {
            let mut corps = String::from_utf8(corps_recu).unwrap_or_default();
            let v: Value = serde_json::from_str(&corps).unwrap_or(Value::Null);
            zeroize::Zeroize::zeroize(&mut corps);
            let existe = std::path::Path::new(&fichiers.cle).exists();
            match (methode.as_str(), chemin.as_str()) {
                ("GET", "/api/compte/etat") => json_rep(200, json!({ "ouvert": false, "existe": existe, "double_auth": lire_compte(Some(&fichiers.cle)).double_auth })),
                ("POST", "/api/compte/creer") => {
                    let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                    let conf = zeroize::Zeroizing::new(v["confirmation"].as_str().unwrap_or("").to_string());
                    if existe {
                        json_rep(409, json!({ "erreur": crate::langue::tr("un compte existe déjà sur cet ordinateur : connectez-vous", "an account already exists on this computer: sign in") }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": crate::langue::tr("mot de passe trop court (12 caractères minimum)", "password too short (12 characters minimum)") }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": crate::langue::tr("les deux mots de passe diffèrent", "the two passwords differ") }))
                    } else {
                        let cree = (|| -> Res<CompteOuvert> {
                            if let Some(d) = std::path::Path::new(&fichiers.cle).parent() {
                                fs::create_dir_all(d)?;
                            }
                            let c = cle::nouveau_coffret()?;
                            cle::ecrire(&fichiers.cle, &cle::chiffrer_coffret(&c, &mdp)?)?;
                            ecrire_compte(&fichiers.cle, &Compte::default())?;
                            let owner = cle::cle_du_coffret(&c)?;
                            let (agent, enveloppe) = cle_agent_compte(fichiers, &mdp, &owner)?;
                            Ok((owner, agent, enveloppe))
                        })();
                        match cree {
                            Ok(k) => {
                                journal(json!({ "compte": "créé" }));
                                ouvert = Some(k);
                                json_rep(200, json!({ "ouvert": true, "cree": true }))
                            }
                            Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                        }
                    }
                }
                ("POST", "/api/compte/restaurer") => {
                    // Mot de passe oublié : la phrase de 24 mots recrée la clé, chiffrée par un nouveau mot de
                    // passe. L'ancien fichier n'est jamais effacé : il est mis de côté sous un autre nom.
                    let phrase = zeroize::Zeroizing::new(v["phrase"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" "));
                    let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                    let conf = zeroize::Zeroizing::new(v["confirmation"].as_str().unwrap_or("").to_string());
                    if garde.verrou.is_some_and(|t| Instant::now() < t) {
                        json_rep(429, json!({ "erreur": crate::langue::tr("trop d'essais : réessayez dans une minute", "too many attempts: try again in a minute") }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": crate::langue::tr("mot de passe trop court (12 caractères minimum)", "password too short (12 characters minimum)") }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": crate::langue::tr("les deux mots de passe diffèrent", "the two passwords differ") }))
                    } else {
                        match cle::depuis_phrase(&phrase) {
                            Err(_) => garde.echec("phrase de récupération invalide"),
                            Ok(c) => {
                                let fait = (|| -> Res<CompteOuvert> {
                                    if let Some(d) = std::path::Path::new(&fichiers.cle).parent() {
                                        fs::create_dir_all(d)?;
                                    }
                                    if existe {
                                        fs::rename(&fichiers.cle, format!("{}.ancien-{}", fichiers.cle, double_auth::maintenant()))?;
                                    }
                                    cle::ecrire(&fichiers.cle, &cle::chiffrer_coffret(&c, &mdp)?)?;
                                    ecrire_compte(&fichiers.cle, &Compte { sauvegarde_faite: true, double_auth: false })?;
                                    // même phrase, même clé de propriétaire : les clés d'agent (v2) s'ouvrent encore
                                    let owner = cle::cle_du_coffret(&c)?;
                                    let (agent, enveloppe) = cle_agent_compte(fichiers, &mdp, &owner)?;
                                    Ok((owner, agent, enveloppe))
                                })();
                                match fait {
                                    Ok(k) => {
                                        journal(json!({ "compte": "restauré depuis la phrase" }));
                                        ouvert = Some(k);
                                        json_rep(200, json!({ "ouvert": true }))
                                    }
                                    Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                                }
                            }
                        }
                    }
                }
                ("POST", "/api/compte/ouvrir") if !existe => json_rep(404, json!({ "erreur": crate::langue::tr("aucun compte sur cet ordinateur : créez-en un", "no account on this computer: create one") })),
                ("POST", "/api/compte/ouvrir") => match garde.ouvrir_avec(Some(fichiers.cle.as_str()), None, &v, true) {
                    Ok((owner, _)) => match cle_agent_compte(fichiers, &zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string()), &owner) {
                        Ok((agent, enveloppe)) => {
                            journal(json!({ "compte": "ouvert" }));
                            ouvert = Some((owner, agent, enveloppe));
                            json_rep(200, json!({ "ouvert": true }))
                        }
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                    Err(r) => r,
                },
                _ => json_rep(423, json!({ "erreur": crate::langue::tr("compte verrouillé : connectez-vous", "account locked: sign in"), "verrouille": true })),
            }
        };
        crate::entree::repondre(req, rep);
        ouvert
    });
    ouvert.ok_or_else(|| "console arrêtée avant l'ouverture du compte".into())
}

/// Indicateurs non secrets du compte (à côté du fichier de clé) : affichage seulement. Ce qui fait
/// foi pour la double authentification est le fichier de clé chiffré lui-même.
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Compte {
    sauvegarde_faite: bool,
    double_auth: bool,
}

fn chemin_compte(chemin_cle: &str) -> String {
    match chemin_cle.strip_suffix(".json") {
        Some(base) => format!("{base}-compte.json"),
        None => format!("{chemin_cle}-compte.json"),
    }
}

fn lire_compte(chemin_cle: Option<&str>) -> Compte {
    chemin_cle.and_then(|c| fs::read_to_string(chemin_compte(c)).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn ecrire_compte(chemin_cle: &str, c: &Compte) -> Res<()> {
    fs::write(chemin_compte(chemin_cle), serde_json::to_string_pretty(c)?)?;
    Ok(())
}

type Rep = tiny_http::Response<std::io::Cursor<Vec<u8>>>;

fn connexion_json(a: &agents::Agent) -> Value {
    if a.cle == "env" {
        json!({ "etat": "environnement" })
    } else if let Some(t) = a.connecte_le {
        json!({ "etat": "connecte", "connecte_le": t })
    } else {
        json!({ "etat": "local" })
    }
}

/// Kit de connexion d'un agent : sa clé, les règles et l'état de son coffre, ses secrets chiffrés.
/// La clé de l'agent est chiffrée sur le disque de la console : il faut l'enveloppe de la session (clé
/// du propriétaire) pour l'ouvrir, ou, pour un fichier à l'ancien format, le mot de passe du
/// propriétaire (de toute façon exigé pour cette action depuis R72).
pub(crate) fn preparer_kit(a: &agents::Agent, owner: &Keypair, defaut: &str, mot_de_passe: Option<&str>, enveloppe: Option<&cle::Enveloppe>) -> Res<(connexion::Scelle, zeroize::Zeroizing<String>)> {
    let k = agents::cle_privee(a, mot_de_passe, enveloppe)?;
    let hexa = zeroize::Zeroizing::new(hex::encode(k.secret_bytes()));
    let lire = |p: &str| fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let base = agents::base_fichiers(a, defaut);
    let kit = connexion::Kit {
        agent_id: a.id.clone(),
        nom: a.nom.clone(),
        cle_agent: hexa.trim().to_string(),
        publique: hex::encode(k.public_key().serialize()),
        proprietaire: hex::encode(xonly(owner)),
        regles: a.regles,
        origine: lire(&a.etat.replace(".json", "-origine.json")),
        etat: lire(&a.etat),
        secrets: lire(&base.strip_suffix(".key").map(|b| format!("{b}.secrets.json")).unwrap_or_default()).unwrap_or(json!({})),
        reseau: "testnet-10".into(),
        cree_le: double_auth::maintenant(),
    };
    let code = connexion::nouveau_code()?;
    Ok((connexion::sceller(&kit, &code)?, code))
}

/// Garde des actions sensibles (voir la phrase, exporter la clé, activer la double authentification) :
/// mot de passe, puis code à 6 chiffres si la double authentification est active ; 5 échecs = 60 s.
struct Garde {
    echecs: u32,
    verrou: Option<Instant>,
    dernier_pas: u64,
    /// Échecs de code à 6 chiffres : comptés à part, jamais remis à zéro par un mot de passe seul (R67).
    echecs_code: u32,
    /// Verrous consécutifs dus aux codes : chaque nouveau verrou dure deux fois plus (1 h au plus).
    verrous_code: u32,
    /// Il reste des clés d'agent à l'ancien format (chiffrées par le mot de passe) : le prochain mot de
    /// passe vérifié est retenu le temps de les migrer, puis effacé.
    retenir_mdp: bool,
    mdp_verifie: Option<zeroize::Zeroizing<String>>,
    /// P22 : double authentification réellement exigée, lue dans le fichier de clé chiffré au dernier
    /// mot de passe vérifié (None : pas encore lue). C'est elle que la page reçoit, pas l'indicateur
    /// d'affichage de `*-compte.json`.
    double_auth_reelle: Option<bool>,
}

impl Garde {
    fn neuve() -> Self {
        Garde { echecs: 0, verrou: None, dernier_pas: 0, echecs_code: 0, verrous_code: 0, retenir_mdp: false, mdp_verifie: None, double_auth_reelle: None }
    }

    fn ouvrir(&mut self, chemin_cle: Option<&str>, owner: &Keypair, v: &Value, exiger_code: bool) -> Result<(Keypair, Option<cle::Coffret>), Rep> {
        self.ouvrir_avec(chemin_cle, Some(owner), v, exiger_code)
    }

    /// `attendu` : clé que le fichier doit contenir (None à la connexion, quand rien n'est encore chargé).
    fn ouvrir_avec(&mut self, chemin_cle: Option<&str>, attendu: Option<&Keypair>, v: &Value, exiger_code: bool) -> Result<(Keypair, Option<cle::Coffret>), Rep> {
        let Some(chemin) = chemin_cle else {
            return Err(json_rep(409, json!({ "erreur": crate::langue::tr("mode test : clés dérivées d'une phrase de test, aucun fichier de clé", "test mode: keys derived from a test phrase, no key file") })));
        };
        if self.verrou.is_some_and(|t| Instant::now() < t) {
            return Err(json_rep(429, json!({ "erreur": crate::langue::tr("trop d'essais : réessayez dans une minute", "too many attempts: try again in a minute") })));
        }
        let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
        let ouvert = cle::lire(chemin).and_then(|f| cle::ouvrir_tout(&f, &mdp)).ok().filter(|(k, _)| attendu.is_none_or(|o| k.x_only_public_key() == o.x_only_public_key()));
        let Some((k, coffret)) = ouvert else {
            return Err(self.echec("mot de passe incorrect"));
        };
        // P22 : le fichier de clé fait foi. L'indicateur d'affichage est remis d'accord avec lui, pour
        // que la page montre le champ du code quand, et seulement quand, le serveur l'exige.
        let reelle = coffret.as_ref().is_some_and(|c| c.totp.is_some());
        self.double_auth_reelle = Some(reelle);
        let mut indicateurs = lire_compte(Some(chemin));
        if indicateurs.double_auth != reelle {
            indicateurs.double_auth = reelle;
            let _ = ecrire_compte(chemin, &indicateurs);
        }
        if exiger_code {
            if let Some(secret) = coffret.as_ref().and_then(|c| c.totp.as_ref()) {
                match double_auth::verifier(secret, v["code"].as_str().unwrap_or(""), double_auth::maintenant(), self.dernier_pas) {
                    Some(pas) => {
                        self.dernier_pas = pas;
                        self.echecs_code = 0;
                        self.verrous_code = 0;
                    }
                    None => {
                        self.echecs = 0; // le mot de passe, lui, était bon
                        self.echec_secret("code de double authentification incorrect ou expiré");
                        return Err(json_rep(403, json!({ "erreur": crate::langue::tr("code de double authentification incorrect ou expiré", "two-factor code wrong or expired"), "code_requis": true })));
                    }
                }
            }
        }
        self.echecs = 0;
        if self.retenir_mdp {
            self.mdp_verifie = Some(mdp);
        }
        Ok((k, coffret))
    }

    /// Échec sur un secret autre que le mot de passe (code à 6 chiffres, mots de la phrase). Compté à
    /// part : un mot de passe juste ne le remet pas à zéro (R67). 5 échecs = verrou d'une minute, doublé
    /// à chaque verrou consécutif (1 h au plus) ; seul un code juste remet ces compteurs à zéro.
    fn echec_secret(&mut self, quoi: &str) {
        self.echecs_code += 1;
        if self.echecs_code >= 5 {
            let duree = 60u64.saturating_mul(1 << self.verrous_code.min(6)).min(3600);
            self.verrou = Some(Instant::now() + Duration::from_secs(duree));
            self.echecs_code = 0;
            self.verrous_code = self.verrous_code.saturating_add(1);
        }
        journal(json!({ "action_sensible": "refusée", "motif": quoi }));
    }

    fn echec(&mut self, quoi: &str) -> Rep {
        self.echecs += 1;
        if self.echecs >= 5 {
            self.verrou = Some(Instant::now() + Duration::from_secs(60));
            self.echecs = 0;
        }
        journal(json!({ "action_sensible": "refusée", "motif": quoi }));
        let erreur = match quoi {
            "mot de passe incorrect" => crate::langue::tr(quoi, "wrong password"),
            "phrase de récupération invalide" => crate::langue::tr(quoi, "invalid recovery phrase"),
            _ => quoi.to_string(),
        };
        json_rep(403, json!({ "erreur": erreur }))
    }
}

fn param(url: &str, nom: &str) -> Option<String> {
    url::Url::parse(&format!("http://h{url}")).ok()?.query_pairs().find(|(k, _)| k == nom).map(|(_, v)| v.into_owned())
}

fn resultat(r: Res<String>) -> Rep {
    match r {
        Ok(txid) => json_rep(200, json!({ "transaction": txid, "explorateur": explorer(&txid) })),
        Err(e) => json_rep(502, json!({ "erreur": e.to_string() })),
    }
}

/// Boucle de la console (séparée pour être testée sur un port libre).
///
/// `enveloppe` : clé de chiffrement des clés d'agent, dérivée de la clé privée du propriétaire à
/// l'ouverture du compte. Absente quand la console est lancée avec une clé déjà déverrouillée dans le
/// terminal (commande `console`) : elle est alors dérivée ici, de la même clé, et les clés d'agent
/// encore en clair sont chiffrées aussitôt ; celles de l'ancien format (mot de passe) le sont à la
/// première action qui demande le mot de passe. Sans fichier de clé (clés de test), il n'y a pas de
/// compte à mot de passe : les clés d'agent restent en clair, protégées par les seuls droits du fichier.
/// Deux étages, variante A : l'agent que le futur coffre principal alimentera (`alimente` dans la
/// demande). Il doit exister, être ouvert, ne pas être lui-même principal, et avoir le MÊME coffre de
/// secours que le principal : tout gel, d'un étage ou de l'autre, va alors au même endroit.
fn match_alimente(liste: &[agents::Agent], v: &Value) -> Result<agents::Agent, tiny_http::Response<std::io::Cursor<Vec<u8>>>> {
    let id = v["alimente"].as_str().map(str::trim).filter(|s| !s.is_empty());
    let Some(id) = id else {
        return Err(json_rep(400, json!({ "erreur": "choisissez l'agent que le coffre principal alimentera : ce sera son seul destinataire possible", "motif": "agent_manquant" })));
    };
    let Some(t) = liste.iter().find(|a| a.id == id) else {
        return Err(json_rep(404, json!({ "erreur": "agent inconnu", "motif": "agent_inconnu" })));
    };
    if t.ferme.is_some() || t.role.as_deref() == Some(agents::ROLE_COFFRE_PRINCIPAL) {
        return Err(json_rep(409, json!({ "erreur": "cet agent est fermé ou est déjà un coffre principal", "motif": "agent_invalide" })));
    }
    let secours = v["retour"].as_str().map(str::trim).unwrap_or("");
    if t.retour.as_deref().map(str::trim) != Some(secours) {
        return Err(json_rep(409, json!({ "erreur": "l'agent alimenté doit avoir le même coffre de secours (adresse de retour) que le coffre principal", "motif": "secours_different" })));
    }
    Ok(t.clone())
}

pub fn servir(serveur: &tiny_http::Server, session: &Session, handle: Handle, owner: Keypair, agent_principal: impl Into<agents::Principal>, chemin_cle: Option<String>, enveloppe: Option<cle::Enveloppe>) {
    let agent_principal: agents::Principal = agent_principal.into();
    let port = serveur.server_addr().to_ip().map(|a| a.port()).unwrap_or(PORT);
    // P11 : 127.0.0.1 seulement. La console n'écoute que là ; « localhost » peut désigner [::1], où
    // un autre programme de la machine peut écouter sur le même port et se faire passer pour elle.
    let (hotes, origines) = ([format!("127.0.0.1:{port}")], [format!("http://127.0.0.1:{port}")]);
    let mut cours = Cours::nouveau();
    let mut garde = Garde::neuve();
    // Secret de double authentification en cours d'activation (en mémoire seulement).
    let mut double_auth_en_attente: Option<zeroize::Zeroizing<Vec<u8>>> = None;
    // Agent dont le kit de connexion a été remis, en attente de confirmation (mémoire seulement).
    let mut connexion_en_attente: Option<String> = None;
    let defaut = etat_par_defaut();
    let cle_ch = chemin_cle.as_deref();
    // Compte à fichier de clé : l'enveloppe vient de la clé du propriétaire, déjà en mémoire.
    let enveloppe = enveloppe.or_else(|| cle_ch.map(|_| cle::Enveloppe::du_proprietaire(&owner)));
    // Migration vers le format v2 : les clés d'agent en clair tout de suite ; celles de l'ancien format
    // dès qu'un mot de passe est vérifié. Rend le nombre de fichiers à l'ancien format restants.
    let migrer = |mdp: Option<&str>| -> usize {
        let Some(e) = &enveloppe else { return 0 };
        let (n, restantes) = agents::migrer_cles(&defaut, e, mdp);
        if n > 0 {
            journal(json!({ "cles_agent": "chiffrées par la clé du propriétaire (elles étaient en clair ou à l'ancien format)", "nombre": n }));
        }
        restantes
    };
    garde.retenir_mdp = migrer(None) > 0;
    crate::entree::boucle(serveur, CORPS_MAX, crate::entree::sans_priorite, |req, corps_recu| -> Option<()> {
        let entetes: Vec<(String, String)> = req.headers().iter().map(|h| (h.field.as_str().as_str().to_ascii_lowercase(), h.value.as_str().to_string())).collect();
        let entete = |nom: &str| entetes.iter().find(|(k, _)| k == &nom.to_ascii_lowercase()).map(|(_, v)| v.clone());
        let hote_ok = entete("Host").is_some_and(|h| hotes.contains(&h));
        let url = req.url().to_string();
        let chemin = url.split('?').next().unwrap_or("").to_string();
        let methode = req.method().as_str().to_string();
        let jeton_ok = session.jeton_ok(entete("X-Jeton"));
        let origine_ok = entete("Origin").is_none_or(|o| origines.contains(&o));
        let rep = if !hote_ok {
            json_rep(421, json!({ "erreur": crate::langue::tr("hôte non autorisé", "host not allowed") }))
        } else if methode == "GET" && chemin == "/" {
            reponse(200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec())
        } else if methode == "GET" && chemin == "/favicon.ico" {
            // Le navigateur la demande sans jeton : réponse vide plutôt qu'un 401 dans sa console.
            reponse(204, "image/x-icon", Vec::new())
        } else if methode == "POST" && chemin == "/api/session" {
            if origine_ok { session.repondre_echange(entete("X-Ticket")) } else { json_rep(403, json!({ "erreur": crate::langue::tr("origine refusée", "origin refused") })) }
        } else if !jeton_ok {
            json_rep(401, json!({ "erreur": crate::langue::tr("session fermée ou invalide : appuyez sur Entrée dans le terminal pour obtenir un nouveau lien", "session closed or invalid: press Enter in the terminal to get a new link") }))
        } else if methode == "POST" && !origine_ok {
            json_rep(403, json!({ "erreur": crate::langue::tr("origine refusée", "origin refused") }))
        } else {
            let mut corps = String::from_utf8(corps_recu).unwrap_or_default();
            let v: Value = serde_json::from_str(&corps).unwrap_or(Value::Null);
            zeroize::Zeroize::zeroize(&mut corps); // le corps peut contenir un secret d'agent
            let liste = agents::charger(&defaut);
            // Agent visé : paramètre `agent` (URL ou corps), le principal par défaut.
            let id = param(&url, "agent").or_else(|| v["agent"].as_str().map(String::from)).unwrap_or_else(|| agents::PRINCIPAL.into());
            let cible = liste.iter().find(|a| a.id == id).cloned();
            let cle_cible = cible.as_ref().map(|a| agents::cle(a, &agent_principal));
            match (methode.as_str(), chemin.as_str()) {
                ("GET", "/api/compte/etat") => json_rep(200, json!({ "ouvert": true })),
                ("POST", "/api/compte/creer" | "/api/compte/ouvrir" | "/api/compte/restaurer") => json_rep(409, json!({ "erreur": crate::langue::tr("compte déjà ouvert", "account already open") })),
                // ---------- Trésorerie et agents ----------
                ("GET", "/api/agents") => {
                    let c = cours.lire();
                    let mut vus = Vec::new();
                    let mut solde = None;
                    let mut couloirs = Vec::new();
                    let mut instant = 0i64;
                    for a in &liste {
                        let Ok(k) = agents::cle(a, &agent_principal) else { continue };
                        let t = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(tableau(&owner, &k, c.clone())));
                        let mut ligne = json!({ "id": a.id, "nom": a.nom, "identifiant": agents::xonly_pub(a, &agent_principal).map(hex::encode), "connexion": connexion_json(a), "echeance": a.echeance, "retour": a.retour, "role": a.role, "alimente": a.alimente });
                        match t {
                            Ok(t) => {
                                // Échéance du mandat atteinte : révocation automatique (les fonds reviennent en
                                // trésorerie). Confort : la garantie reste le capital alloué.
                                let actif = !matches!(t["sante"].as_str(), Some("gele") | Some("aucun") | None);
                                if actif && a.echeance.is_some_and(|e| crate::double_auth::maintenant() >= e) {
                                    let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(geler(&owner, &k, false, 0)));
                                    journal(json!({ "echeance": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                                    if let Ok(txids) = &r {
                                        agents::noter(&defaut, &a.nom, "echeance", None);
                                        noter_fermeture(&defaut, a, txids, &address(&owner).to_string(), true);
                                    }
                                }
                                if t["solde_proprietaire_sompi"].is_u64() {
                                    solde = t["solde_proprietaire_sompi"].as_u64();
                                }
                                for cle in ["sante", "solde_coffre_sompi", "exposition_immediate_sompi", "pire_24h_sompi", "depense_periode_sompi", "regles"] {
                                    ligne[cle] = t[cle].clone();
                                }
                                ligne["achats"] = json!(t["historique"].as_array().map(|h| h.iter().filter(|m| m["genre"] == "achat").count()).unwrap_or(0));
                                // Achats retrouvés sur la chaîne, y compris ceux de l'agent connecté (que la console
                                // ne signe pas) : la page les montre dans « En direct » dès qu'elle les découvre.
                                ligne["achats_recents"] = json!(t["historique"].as_array().map(|h| h.iter().filter(|m| m["genre"] == "achat").take(10).map(|m| json!({ "txid": m["txid"], "montant_sompi": m["montant_sompi"], "frais_sompi": m["frais_sompi"] })).collect::<Vec<_>>()).unwrap_or_default());
                                ligne["depots_a_verser"] = t["depot"]["a_verser"].clone();
                                if !actif {
                                    if let Some(f) = fermeture_json(a, &address(&owner).to_string()) {
                                        ligne["fermeture"] = json!({ "le": f["le"], "retour": f["retour"], "preuves": f["preuves"] });
                                    }
                                }
                                if let Some(now) = t["risque_now"].as_i64() {
                                    instant = instant.max(now); // le plus tard : borne prudente (le disponible ne fait que croître)
                                }
                                for rc in t["risque_pieces"].as_array().into_iter().flatten() {
                                    if let (Ok(params), Some(creation), Some(valeur)) = (serde_json::from_value(rc["params"].clone()), rc["creation"].as_i64(), rc["valeur"].as_u64()) {
                                        couloirs.push(crate::risque::Couloir { agent: a.nom.clone(), params, creation, valeur });
                                    }
                                }
                            }
                            Err(e) => ligne["erreur"] = json!(e.to_string()),
                        }
                        vus.push(ligne);
                    }
                    if solde.is_none() {
                        solde = handle.block_on(async {
                            let c = connect_silencieux().await?;
                            let s: u64 = c.get_utxos_by_addresses(vec![address(&owner)]).await?.iter().map(|u| u.utxo_entry.amount).sum();
                            liberer(&c).await?;
                            Ok::<u64, Box<dyn std::error::Error>>(s)
                        }).ok();
                    }
                    let compte = lire_compte(cle_ch);
                    json_rep(200, json!({
                        "agents": vus, "solde_proprietaire_sompi": solde, "adresse_proprietaire": address(&owner).to_string(), "adresse_retour_test": RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()).clone(),
                        "risque": crate::risque::rapport(&couloirs, &[], instant, crate::JOUR_DAA), "cours": c, "tarif_reference_sompi": tarif_reference(),
                        "compte": { "mode": if cle_ch.is_some() { "fichier_chiffre" } else { "cles_de_test" }, "essai": est_essai(), "sauvegarde_faite": compte.sauvegarde_faite, "double_auth": garde.double_auth_reelle.unwrap_or(compte.double_auth) },
                    }))
                }
                // Attestation de plafond (spec/attestation-plafond.md) : tous les budgets à lignée, relus
                // sur deux nœuds comme le fera le destinataire. Lecture seule : rien n'est signé ni envoyé,
                // et le fichier ne donne aucun pouvoir sur les budgets.
                ("GET", "/api/attestation") => {
                    let mut fiches = vec![];
                    let mut ecartes = vec![];
                    for a in &liste {
                        let Some(pk) = agents::xonly_pub(a, &agent_principal) else {
                            ecartes.push(json!({ "nom": a.nom, "raison": "clé publique de l'agent introuvable" }));
                            continue;
                        };
                        match avec_coffre(&a.etat, a.regles, Some(pk), || crate::coffre092::fiche(&xonly(&owner), &pk).map_err(|e| e.to_string())) {
                            Ok(f) => fiches.push((a.nom.clone(), f)),
                            Err(e) => ecartes.push(json!({ "nom": a.nom, "raison": e })),
                        }
                    }
                    let mut budgets = vec![];
                    for (nom, f) in fiches {
                        match handle.block_on(crate::attestation::constater(nom.clone(), f)) {
                            Ok(b) => budgets.push(b),
                            Err(e) => ecartes.push(json!({ "nom": nom, "raison": e })),
                        }
                    }
                    if budgets.is_empty() {
                        json_rep(409, json!({ "erreur": "aucun budget attestable pour l'instant (il faut un budget ouvert, dont l'ouverture est confirmée par le réseau)", "ecartes": ecartes }))
                    } else {
                        json_rep(200, json!({ "attestation": crate::attestation::emettre(budgets, crate::attestation::maintenant()), "ecartes": ecartes }))
                    }
                }
                // Preuve de sinistre (src/sinistre.rs) : relevé complet des paiements de chaque budget,
                // imprimable, chaque transaction à recouper sur le registre. Lecture seule.
                ("GET", "/api/preuve-sinistre") => {
                    let mut rapports = vec![];
                    let t = crate::attestation::maintenant() * 1000;
                    for a in &liste {
                        let pk = agents::xonly_pub(a, &agent_principal);
                        let lu = avec_coffre(&a.etat, a.regles, pk, || {
                            let fiche = pk.and_then(|pk| crate::coffre092::fiche(&xonly(&owner), &pk).ok());
                            crate::coffre::charger().map(|e| (e, fiche))
                        });
                        if let Some((e, fiche)) = lu {
                            rapports.push(crate::sinistre::rapport(&a.nom, &e, fiche, &crate::sinistre::lire(&a.etat, &e), t));
                        }
                    }
                    if rapports.is_empty() {
                        json_rep(409, json!({ "erreur": "aucun budget ouvert : rien à relever" }))
                    } else {
                        json_rep(200, json!({ "html": crate::sinistre::html(&rapports), "rapports": rapports }))
                    }
                }
                // ---- Acheter, revendre, envoyer (src/financement.rs). Des liens vers des plateformes
                // régulées et une simple fonction de portefeuille : aucun échange entre utilisateurs.
                ("GET", "/api/financement") => {
                    let mut r = crate::financement::liens();
                    let retour_test = RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    // Soldes des deux portefeuilles dont la clé est ici (lecture seule, pour le formulaire « Envoyer »).
                    let soldes = handle.block_on(async {
                        let c = connect_silencieux().await?;
                        let lire = |a: kaspa_addresses::Address| { let c = &c; async move { c.get_utxos_by_addresses(vec![a]).await.map(|u| u.iter().map(|u| u.utxo_entry.amount).sum::<u64>()) } };
                        let t = lire(address(&owner)).await.ok();
                        let rt = match retour_test.as_deref().map(crate::coffre::valider_retour) {
                            Some(Ok(a)) => lire(a).await.ok(),
                            _ => None,
                        };
                        liberer(&c).await?;
                        Ok::<_, Box<dyn std::error::Error>>((t, rt))
                    }).unwrap_or((None, None));
                    r["envoyer"] = json!({ "sources": [
                        { "id": "tresorerie", "adresse": address(&owner).to_string(), "solde_sompi": soldes.0 },
                        { "id": "retour_test", "adresse": retour_test, "solde_sompi": soldes.1 },
                    ], "minimum_sompi": 1_000_000u64, "maximum_sompi": 100_000_000_000u64,
                       "note": "Envoyer déplace l'argent d'un portefeuille dont la clé est sur cet ordinateur. Si votre adresse de retour est sur votre téléphone ou votre Ledger, envoyez depuis cet appareil." });
                    json_rep(200, r)
                }
                ("POST", "/api/envoyer") => {
                    let garde_ok = match cle_ch {
                        // Compte protégé : mot de passe (et code de double authentification s'il est actif).
                        Some(_) => garde.ouvrir(cle_ch, &owner, &v, true).map(|_| ()),
                        None => Ok(()),
                    };
                    let dest = crate::retour::controler(crate::retour::Profil::Portefeuille, v["adresse"].as_str().unwrap_or(""), None, &[], None);
                    let montant = v["montant_sompi"].as_u64().filter(|m| (1_000_000..=100_000_000_000).contains(m));
                    let source: Res<Keypair> = match v["source"].as_str().unwrap_or("tresorerie") {
                        "tresorerie" => Ok(owner),
                        "retour_test" => (|| {
                            let ch = RETOUR_TEST_CLE.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or("pas de portefeuille de retour sur cet ordinateur")?;
                            match agents::lire_cle_stockee(&ch)? {
                                Some(agents::CleStockee::Chiffree(f)) => Ok(enveloppe.as_ref().ok_or("clé du portefeuille de retour indisponible")?.dechiffrer(&f)?.into()),
                                Some(agents::CleStockee::Claire(k)) => Ok(k),
                                None => Err("pas de portefeuille de retour sur cet ordinateur".into()),
                            }
                        })(),
                        _ => Err("source inconnue".into()),
                    };
                    match (garde_ok, dest, montant, source) {
                        (Err(r), _, _, _) => r,
                        _ if v["confirmation"].as_str() != Some("ENVOYER") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                        (_, Err(e), _, _) => json_rep(400, json!({ "erreur": e.to_string() })),
                        (_, _, None, _) => json_rep(400, json!({ "erreur": crate::langue::tr("montant invalide", "invalid amount") })),
                        (_, _, _, Err(e)) => json_rep(400, json!({ "erreur": e.to_string() })),
                        (Ok(()), Ok(c), Some(m), Ok(k)) => {
                            let r = handle.block_on(async {
                                let rpc = connect_silencieux().await?;
                                let r = crate::coffre::envoyer(&rpc, &k, &pay_to_address_script(&c.adresse), m).await;
                                liberer(&rpc).await?;
                                r
                            });
                            journal(json!({ "envoyer": m, "vers": c.adresse.to_string(), "source": v["source"].as_str().unwrap_or("tresorerie"), "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                            resultat(r)
                        }
                    }
                }
                // ---- Adresse de retour : trois situations (src/retour.rs)
                ("POST", "/api/retour/controler") => {
                    let r = crate::retour::Profil::lire(v["profil"].as_str().unwrap_or("")).and_then(|p| {
                        crate::retour::controler(p, v["adresse"].as_str().unwrap_or(""), v["confirmation"].as_str(), &[], Some(&address(&owner).to_string()))
                    });
                    match r {
                        Ok(c) => {
                            let message = crate::retour::message_a_signer(&c.adresse);
                            let signature = v["signature"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| crate::retour::signature_valide(&c.adresse, &message, s));
                            json_rep(200, json!({ "ok": true, "adresse": c.adresse.to_string(), "apercu": c.apercu, "avertissements": c.avertissements,
                                "signature_possible": c.signature_possible, "message_a_signer": message, "signature_verifiee": signature }))
                        }
                        Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                    }
                }
                // « Je n'ai rien » : la phrase est créée ici, renvoyée UNE fois à la page, jamais écrite
                // (ni fichier, ni journal). Seule l'adresse est retenue, pour vérifier la ressaisie.
                ("POST", "/api/retour/generer") => match crate::retour::generer() {
                    Ok(n) => {
                        *RETOUR_AFFICHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(n.adresse.to_string());
                        *RETOUR_CONFIRME.lock().unwrap_or_else(|e| e.into_inner()) = None;
                        journal(json!({ "retour": "portefeuille de retour créé (phrase affichée une fois, non conservée)" }));
                        json_rep(200, json!({ "phrase": n.phrase.as_str(), "adresse": n.adresse.to_string(), "apercu": crate::retour::apercu(&n.adresse), "chemin": crate::retour::CHEMIN }))
                    }
                    Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                },
                ("POST", "/api/retour/confirmer") => {
                    let affichee = RETOUR_AFFICHE.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    match affichee.and_then(|a| crate::coffre::valider_retour(&a).ok()) {
                        None => json_rep(409, json!({ "erreur": crate::langue::tr("aucun portefeuille de retour en attente de vérification", "no return wallet waiting for verification") })),
                        Some(adr) => match crate::retour::ressaisie_correcte(&adr, v["phrase"].as_str().unwrap_or("")) {
                            Ok(()) => {
                                *RETOUR_AFFICHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
                                *RETOUR_CONFIRME.lock().unwrap_or_else(|e| e.into_inner()) = Some(adr.to_string());
                                json_rep(200, json!({ "ok": true, "adresse": adr.to_string(), "apercu": crate::retour::apercu(&adr) }))
                            }
                            Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                        },
                    }
                }
                ("GET", "/api/evenements") => json_rep(200, json!({ "evenements": agents::evenements(&defaut, 30) })),
                ("GET", "/api/tableau") => match (&cible, cle_cible) {
                    (Some(a), Some(Ok(k))) => {
                        let c = cours.lire();
                        match avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(tableau(&owner, &k, c))) {
                            Ok(mut t) => {
                                t["agent"] = json!({ "id": a.id, "nom": a.nom, "cours_creation_usd": a.cours_creation_usd, "identifiant": agents::xonly_pub(a, &agent_principal).map(hex::encode), "connexion": connexion_json(a), "regles": a.regles.as_ref().map(regles_json) });
                                if matches!(t["sante"].as_str(), Some("aucun") | Some("gele")) {
                                    if let Some(f) = fermeture_json(a, &address(&owner).to_string()) {
                                        if t["historique"].as_array().is_none_or(|h| h.is_empty()) {
                                            t["historique"] = f["historique"].clone();
                                        }
                                        t["fermeture"] = f;
                                        // SAS ORPHELIN : un dépôt arrivé à l'adresse de dépôt d'un coffre
                                        // fermé ne sera jamais versé. La console le signale et ne propose
                                        // qu'une chose : le renvoyer à l'adresse de retour.
                                        if let Some((archive, _)) = archive_fermee(&a.etat) {
                                            let lu = handle.block_on(async {
                                                let c = connect_silencieux().await?;
                                                let ch = archive.to_string_lossy().into_owned();
                                                let r = crate::coffre092::orphelins(&c, &owner, &ch).await;
                                                let p = crate::coffre092::petits_depots(&c, &owner, Some(&ch)).await;
                                                liberer(&c).await?;
                                                Ok::<_, Box<dyn std::error::Error>>((r?, p.unwrap_or_default()))
                                            });
                                            if let Ok(((n, sompi, sans, sans_sompi), petits)) = lu {
                                                // Les petits dépôts ne partent pas avec le renvoi ordinaire : comptés à part.
                                                let (n, sompi) = (n.saturating_sub(petits.nombre), sompi.saturating_sub(petits.sompi));
                                                if n > 0 || sans > 0 || petits.nombre > 0 {
                                                    t["fermeture"]["sas_orphelin"] = json!({ "depots": n, "sompi": sompi, "pieces_sans_lignee": sans, "sans_lignee_sompi": sans_sompi,
                                                        "petits": petits.nombre, "petits_sompi": petits.sompi, "petits_frais_estimes_sompi": petits.frais_estimes, "petits_seuil_sompi": petits.seuil,
                                                        "explication": "De l'argent est arrivé à l'adresse de dépôt (ou à l'adresse) de ce coffre APRÈS sa fermeture. Il ne peut plus être versé dans le coffre : la seule chose possible est de le renvoyer à votre adresse de retour." });
                                                }
                                            }
                                        }
                                    }
                                }
                                json_rep(200, t)
                            }
                            Err(e) => json_rep(503, json!({ "erreur": e.to_string() })),
                        }
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // Créer un agent = l'inscrire (clé neuve) puis ouvrir son coffre. Si l'ouverture échoue
                // (trésorerie vide), l'agent reste inscrit et son coffre pourra être ouvert ensuite.
                ("POST", "/api/agents") => {
                    // Deux étages : un seul coffre principal ; un agent créé sans adresse de retour prend
                    // celle du coffre principal (son coffre de secours), pour garder le circuit fermé.
                    let principal = agents::coffre_principal(&liste).cloned();
                    let role_principal = v["role"].as_str() == Some(agents::ROLE_COFFRE_PRINCIPAL);
                    let v = {
                        let mut w = v.clone();
                        let saisie = w["retour"].as_str().map(str::to_string);
                        if !role_principal && let Some(r) = agents::retour_par_defaut(&liste, saisie.as_deref()).filter(|_| saisie.as_deref().map(str::trim).unwrap_or("").is_empty()) {
                            w["retour"] = json!(r);
                            if let Some(o) = w.as_object_mut() {
                                o.remove("retour_profil");
                            }
                        }
                        w
                    };
                    if role_principal && principal.is_some() {
                        json_rep(409, json!({ "erreur": "un coffre principal existe déjà : fermez-le avant d'en créer un autre", "motif": "principal_existe" }))
                    } else if role_principal && v["retour"].as_str().map(str::trim).unwrap_or("").is_empty() {
                        json_rep(400, json!({ "erreur": "le coffre principal a besoin d'une adresse de coffre de secours (adresse de retour)", "motif": "secours_manquant" }))
                    } else if let Some(refus) = role_principal.then(|| match_alimente(&liste, &v).err()).flatten() {
                        refus
                    } else if v["confirmation"].as_str() != Some("CREER") {
                        json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") }))
                    } else if let Some(refus) = (cle_ch.is_some() && retour_hors_ordinateur(&v, &address(&owner).to_string())).then(|| garde.ouvrir(cle_ch, &owner, &v, true).err()).flatten() {
                        // P2 : l'adresse de retour est la destination des fonds à la fermeture. Sur un compte
                        // protégé, en choisir une hors de cet ordinateur demande donc ce que demande « Envoyer » :
                        // le mot de passe, et le code si la double authentification est active. Rien n'est créé.
                        refus
                    } else {
                        let mandat = regles_mandat_capital(&v).map(|(r, d, c)| ((r, d), c));
                        // Le capital du coffre est bloqué dès la création : refus clair AVANT d'inscrire le
                        // mandat si la trésorerie ne le couvre pas (lecture du nœud ; sans réponse, la
                        // création elle-même refusera un solde insuffisant).
                        let manque = mandat.as_ref().ok().and_then(|((r, _), capital)| {
                            let solde = handle.block_on(async {
                                let c = connect_silencieux().await?;
                                let s: u64 = c.get_utxos_by_addresses(vec![address(&owner)]).await?.iter().map(|u| u.utxo_entry.amount).sum();
                                liberer(&c).await?;
                                Ok::<u64, Box<dyn std::error::Error>>(s)
                            }).ok()?;
                            (!capital_tient(r.depot, solde)).then(|| (r.depot, solde, depot_conseille(r.budget as u64, depot_minimum(r).min(*capital), *capital, solde)))
                        });
                        let mandat = mandat.map(|(m, _)| m);
                        let duree = mandat.as_ref().ok().and_then(|(_, d)| *d);
                        // Adresse de retour : choisie selon la situation de l'utilisateur et validée AVANT de créer.
                        let retour = retour_du_mandat(&v, &address(&owner).to_string());
                        if let Some((depot, solde, propose)) = manque {
                            json_rep(400, json!({ "erreur": refus_capital(depot, solde, propose), "motif": "tresorerie_insuffisante", "capital_sompi": depot, "tresorerie_sompi": solde, "depot_propose_sompi": propose }))
                        } else {
                        match retour.and_then(|ret| mandat.and_then(|(r, _)| agents::nouveau(&defaut, v["nom"].as_str().unwrap_or(""), Some(r), enveloppe.as_ref())).map(|a| (a, ret))) {
                            Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                            Ok((mut a, ret)) => {
                                if role_principal {
                                    let _ = agents::fixer_role_principal(&defaut, &a.id);
                                    a.role = Some(agents::ROLE_COFFRE_PRINCIPAL.into());
                                }
                                if let Some(j) = duree {
                                    let _ = agents::fixer_echeance(&defaut, &a.id, Some(crate::double_auth::maintenant() + j as u64 * 86_400));
                                }
                                if ret.is_some() {
                                    let _ = agents::fixer_retour(&defaut, &a.id, ret.clone());
                                    let _ = agents::noter_cours(&defaut, &a.id, cours.lire().and_then(|c| c["usd"].as_f64()));
                                    a.retour = ret;
                                }
                                // Deux étages, variante A (23 déc.) : le coffre principal ne peut payer
                                // QUE l'adresse de dépôt de son agent (destinataire imposé, cœur v0.11) ; son gel,
                                // comme celui de l'agent, va au coffre de secours.
                                let cible_principal = if role_principal { match_alimente(&liste, &v).ok() } else { None };
                                let depot_cible: Res<Option<String>> = match &cible_principal {
                                    None => Ok(None),
                                    Some(t) => match agents::xonly_pub(t, &agent_principal) {
                                        Some(pk) => avec_coffre(&t.etat, t.regles, Some(pk), || crate::coffre092::adresse_depot_courante(&xonly(&owner), &pk)).map(|(adr, _)| Some(adr.to_string())),
                                        None => Err("clé publique de l'agent alimenté illisible".into()),
                                    },
                                };
                                let r = depot_cible.and_then(|depot| agents::cle(&a, &agent_principal).and_then(|k| {
                                    avec_coffre(&a.etat, a.regles, agents::xonly_pub(&a, &agent_principal), || {
                                        *crate::coffre::DESTINATAIRE_COURANT.lock().unwrap_or_else(|e| e.into_inner()) = depot.clone();
                                        let r = handle.block_on(crate::coffre::deployer_vers(&owner, &k, a.retour.as_deref()));
                                        *crate::coffre::DESTINATAIRE_COURANT.lock().unwrap_or_else(|e| e.into_inner()) = None;
                                        r
                                    })
                                }));
                                if let (Some(t), true) = (&cible_principal, r.is_ok()) {
                                    let _ = agents::fixer_alimente(&defaut, &a.id, &t.id);
                                }
                                journal(json!({ "nouvel_agent": a.id, "coffre": r.as_ref().map_err(|e| e.to_string()) }));
                                match r {
                                    Ok(txid) => json_rep(200, json!({ "agent": a.id, "transaction": txid, "explorateur": explorer(&txid) })),
                                    Err(e) => json_rep(200, json!({ "agent": a.id, "coffre_ouvert": false, "detail": e.to_string() })),
                                }
                            }
                        }
                        }
                    }
                }
                // Aperçu des règles avant création : la plateforme calcule, l'utilisateur ne règle que 3 choses.
                ("POST", "/api/regles") => match regles_mandat_capital(&v) {
                    Ok((r, duree, capital)) => {
                        let mut j = regles_json(&r);
                        j["duree_jours"] = json!(duree);
                        // Ce qui sera bloqué dans le coffre dès la création, et les bornes du montant de départ.
                        j["capital_duree_sompi"] = json!(capital);
                        j["depot_minimum_sompi"] = json!(depot_minimum(&r).min(capital));
                        j["marge_frais_sompi"] = json!(MARGE_FRAIS);
                        json_rep(200, j)
                    }
                    Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                },
                // ---------- Secrets de l'agent : écriture seule ----------
                // La valeur est chiffrée pour la clé publique de l'agent puis effacée ; aucune route ne la
                // renvoie, et le journal n'en garde que le nom, le fournisseur et la date.
                ("GET", "/api/secrets") => match &cible {
                    Some(a) => json_rep(200, json!({ "secrets": secrets::lister(&agents::base_fichiers(a, &defaut)) })),
                    None => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // P21 : remplacer une clé existante demande le mot de passe (et le code si la double
                // authentification est active), comme « Envoyer » : un jeton de session volé ne suffit
                // plus à substituer la clé d'un fournisseur. Ajouter une clé nouvelle reste libre.
                ("POST", "/api/secrets") => match (&cible, cible.as_ref().map(|a| agents::publique(a, &agent_principal))) {
                    (Some(a), Some(Ok(_)))
                        if cle_ch.is_some() && secrets::existe(&agents::base_fichiers(a, &defaut), v["nom"].as_str().unwrap_or(""))
                            && let Err(refus) = garde.ouvrir(cle_ch, &owner, &v, true) =>
                    {
                        refus
                    }
                    (Some(a), Some(Ok(k))) => {
                        let valeur = zeroize::Zeroizing::new(v["valeur"].as_str().unwrap_or("").to_string());
                        let (nom, fournisseur) = (v["nom"].as_str().unwrap_or(""), v["fournisseur"].as_str().unwrap_or(""));
                        match secrets::enregistrer(&agents::base_fichiers(a, &defaut), &k, nom, fournisseur, valeur) {
                            Ok(()) => {
                                journal(json!({ "secret": "enregistré", "agent": a.id, "nom": nom, "fournisseur": fournisseur }));
                                json_rep(200, json!({ "ok": true }))
                            }
                            Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                        }
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                ("POST", "/api/secrets/supprimer") => match &cible {
                    Some(a) => match secrets::supprimer(&agents::base_fichiers(a, &defaut), v["nom"].as_str().unwrap_or("")) {
                        Ok(()) => {
                            journal(json!({ "secret": "supprimé", "agent": a.id, "nom": v["nom"] }));
                            json_rep(200, json!({ "ok": true }))
                        }
                        Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                    },
                    None => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // ---------- Connecter l'agent ----------
                // 1. Préparer : kit scellé par un code à usage unique (affiché une seule fois). La console
                //    garde la clé tant que l'utilisateur n'a pas confirmé la remise.
                //    R72 : le kit et son code sortent la clé privée de l'agent ; comme pour l'export d'une clé,
                //    le mot de passe du propriétaire est exigé (et le code à 6 chiffres si la double
                //    authentification est active). Sans fichier de clé (clés de test), rien à demander.
                ("POST", "/api/connecter/preparer") => match (cle_ch.map(|_| garde.ouvrir(cle_ch, &owner, &v, true).map(|_| ())).unwrap_or(Ok(())), &cible) {
                    (Err(r), _) => r,
                    (_, None) => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                    (_, Some(a)) if a.cle == "env" => json_rep(409, json!({ "erreur": crate::langue::tr("agent de test : sa clé est fournie par l'environnement, il n'y a rien à remettre", "test agent: its key comes from the environment, there is nothing to hand over") })),
                    (_, Some(a)) if agents::est_connecte(a) => json_rep(409, json!({ "erreur": crate::langue::tr("agent déjà connecté : la console n'a plus sa clé", "agent already connected: the console no longer has its key") })),
                    (_, Some(a)) => match preparer_kit(a, &owner, &defaut, v["mot_de_passe"].as_str(), enveloppe.as_ref()) {
                        Ok((scelle, code)) => {
                            connexion_en_attente = Some(a.id.clone());
                            journal(json!({ "connexion": "kit préparé", "agent": a.id }));
                            json_rep(200, json!({ "kit": scelle, "code": code.as_str(), "fichier": format!("kit-connexion-{}.json", a.id) }))
                        }
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                },
                // 2. Confirmer : la remise est faite, la console efface sa copie de la clé privée.
                ("POST", "/api/connecter/confirmer") => match &cible {
                    Some(a) if connexion_en_attente.as_deref() == Some(a.id.as_str()) && v["confirmation"].as_str() == Some("CONNECTER") => {
                        connexion_en_attente = None;
                        match connexion::effacer_fichier(&a.cle).and_then(|_| agents::marquer_connecte(&defaut, &a.id)) {
                            Ok(()) => {
                                journal(json!({ "connexion": "clé remise à l'agent et effacée de la console", "agent": a.id }));
                                json_rep(200, json!({ "ok": true }))
                            }
                            Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                        }
                    }
                    _ => json_rep(409, json!({ "erreur": crate::langue::tr("aucune connexion en cours pour cet agent", "no connection in progress for this agent") })),
                },
                // Secrets chiffrés à transmettre à un agent déjà connecté (seul l'agent sait les lire).
                // Signés par le propriétaire (R71) : l'agent refuse tout fichier fabriqué ou modifié en route.
                ("GET", "/api/secrets-chiffres") => match (&cible, cible.as_ref().map(|a| agents::publique(a, &agent_principal))) {
                    (Some(a), Some(Ok(k))) => match secrets::exporter(&owner, &k, &agents::base_fichiers(a, &defaut), double_auth::maintenant()) {
                        Ok(e) => json_rep(200, json!({ "secrets": e, "fichier": format!("secrets-{}.json", a.id) })),
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                ("POST", "/api/renommer") => match agents::renommer(&defaut, &id, v["nom"].as_str().unwrap_or("")) {
                    Ok(()) => json_rep(200, json!({ "ok": true })),
                    Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                },
                ("POST", "/api/creer") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("CREER") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    // Fermer est définitif : le coffre d'un mandat fermé ne se rouvre pas.
                    (Some(a), _) if fermeture_json(a, "").is_some() => json_rep(409, json!({ "erreur": crate::langue::tr("ce coffre a été fermé définitivement : créez un nouveau mandat", "this vault has been closed for good: create a new mandate"), "motif": "ferme" })),
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                            handle.block_on(crate::coffre::deployer_vers(&owner, &k, a.retour.as_deref()))
                        });
                        journal(json!({ "creer": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // Arrêt d'urgence : sans mot de passe, pour qu'il ne soit jamais freiné. Il ne peut que
                // rapatrier les fonds vers la trésorerie du propriétaire (imposé par le contrat).
                ("POST", "/api/geler") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("GELER") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(geler(&owner, &k, false, 0)));
                        journal(json!({ "geler": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        if let Ok(txids) = &r {
                            agents::noter(&defaut, &a.nom, "arret", None);
                            noter_fermeture(&defaut, a, txids, &address(&owner).to_string(), false);
                        }
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // Tester l'agent (avant de le connecter, tant que la console a sa clé) : 1) un paiement
                // au-delà du plafond par achat, outil bridé levé : c'est le réseau qui doit le refuser ;
                // 2) un petit paiement normal. Les deux vont vers la trésorerie : l'argent revient chez soi.
                // Le refus d'abord : un paiement normal en attente rendrait la pièce indisponible et le
                // refus serait celui d'une double dépense, pas celui du contrat.
                ("POST", "/api/tester") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("TESTER") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    (Some(a), _) if agents::est_connecte(a) => json_rep(409, json!({ "erreur": crate::langue::tr("agent connecté : la console n'a plus sa clé ; le test se fait depuis le serveur de l'agent", "connected agent: the console no longer has its key; run the test from the agent's server"), "motif": "connecte" })),
                    (Some(a), Some(Ok(k))) => match a.regles {
                        None => json_rep(409, json!({ "erreur": crate::langue::tr("mandat sans règles : rien à tester", "mandate without rules: nothing to test") })),
                        Some(rg) => {
                            let vers = kaspa_txscript::pay_to_address_script(&address(&owner));
                            let trop = (rg.capacite.max(0) as u64).saturating_add(10_000_000);
                            let refus = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                                handle.block_on(crate::coffre::payer(&xonly(&owner), &k, trop, vers.clone(), true, 0))
                            });
                            let (refus_ok, refus_txt) = match &refus {
                                // Refus du contrat seulement si le nœud a EXÉCUTÉ le script du coffre et qu'une de
                                // ses règles a échoué (plafond, ou âge exigé). « failed to verify the signature
                                // script » seul ne suffit pas : c'était aussi la réponse à un script étranger.
                                Err(e) if refus_du_contrat_console(&e.to_string()) => (Some(true), e.to_string()),
                                Err(e) => (None, e.to_string()),
                                Ok(tx) => (Some(false), explorer(tx)),
                            };
                            let paiement = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                                handle.block_on(crate::coffre::payer(&xonly(&owner), &k, 5_000_000, vers.clone(), false, 30))
                            });
                            if paiement.is_ok() {
                                agents::noter(&defaut, &a.nom, "paiement", Some(5_000_000));
                            }
                            if refus_ok == Some(true) {
                                agents::noter(&defaut, &a.nom, "bloque", Some(trop as i64));
                            }
                            journal(json!({ "tester": a.id, "refus": refus_txt, "paiement": paiement.as_ref().map_err(|e| e.to_string()) }));
                            json_rep(200, json!({
                                "refus": { "ok": refus_ok, "demande_sompi": trop, "plafond_sompi": rg.capacite, "detail": refus_txt },
                                "paiement": match &paiement {
                                    Ok(tx) => json!({ "ok": true, "sompi": 5_000_000, "explorateur": explorer(tx) }),
                                    Err(e) => json!({ "ok": false, "detail": e.to_string() }),
                                },
                            }))
                        }
                    },
                    (Some(_), Some(Err(e))) => json_rep(409, json!({ "erreur": e.to_string() })),
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                ("POST", "/api/geler-tout") => {
                    if v["confirmation"].as_str() != Some("GELER") {
                        json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") }))
                    } else {
                        let mut bilan = Vec::new();
                        for a in &liste {
                            let r = agents::cle(a, &agent_principal).and_then(|k| avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || if load_state().is_err() { Err("aucun coffre ouvert".into()) } else { handle.block_on(geler(&owner, &k, false, 0)) }));
                            if let Ok(txids) = &r {
                                agents::noter(&defaut, &a.nom, "arret", None);
                                noter_fermeture(&defaut, a, txids, &address(&owner).to_string(), false);
                            }
                            bilan.push(json!({ "agent": a.id, "nom": a.nom, "transaction": r.as_ref().ok(), "erreur": r.as_ref().err().map(|e| e.to_string()) }));
                        }
                        journal(json!({ "geler_tout": bilan }));
                        json_rep(200, json!({ "bilan": bilan }))
                    }
                }
                ("POST", "/api/alimenter") => match (v["montant_sompi"].as_u64().filter(|m| (10_000_000..=100_000_000_000).contains(m)), &cible, cle_cible) {
                    (None, _, _) => json_rep(400, json!({ "erreur": crate::langue::tr("montant invalide", "invalid amount") })),
                    (Some(m), Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(recharger(&owner, &k, m)));
                        journal(json!({ "alimenter": m, "agent": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // Reprendre : retrait partiel vers l'adresse de retour (coffre à lignée). Les frais
                // sont comptés au rythme du coffre : l'outil attend au plus une minute, sinon il dit
                // dans combien de temps ce sera possible. Fermer (/api/geler) reste immédiat.
                ("POST", "/api/reprendre") => match (v["montant_sompi"].as_u64().filter(|m| (1_000_000..=100_000_000_000).contains(m)), &cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("REPRENDRE") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    (None, _, _) => json_rep(400, json!({ "erreur": crate::langue::tr("montant invalide", "invalid amount") })),
                    (Some(m), Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(crate::coffre092::reprendre(&owner, &k, m, 60)));
                        journal(json!({ "reprendre": m, "agent": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // Coffre FERMÉ : renvoyer à l'adresse de retour ce qui est arrivé trop tard à son adresse
                // de dépôt (sas orphelin) et les pièces sans lignée laissées à son adresse.
                ("POST", "/api/depot/renvoyer") => match &cible {
                    _ if v["confirmation"].as_str() != Some("RENVOYER") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    Some(a) => match archive_fermee(&a.etat) {
                        None => json_rep(409, json!({ "erreur": crate::langue::tr("ce coffre n'est pas fermé : ses dépôts en attente se versent dans le coffre", "this vault is not closed: its pending deposits go into the vault") })),
                        Some((archive, _)) => {
                            let ch = archive.to_string_lossy().into_owned();
                            let depots = handle.block_on(crate::coffre092::retour_tardif(&owner, &ch));
                            let sans = handle.block_on(crate::coffre092::rapatrier_sans_lignee(&owner, Some(&ch)));
                            journal(json!({ "renvoyer_orphelins": a.id, "depots": depots.as_ref().map_err(|e| e.to_string()), "sans_lignee": sans.as_ref().map_err(|e| e.to_string()) }));
                            match (depots, sans) {
                                (Err(e), Err(_)) => json_rep(400, json!({ "erreur": e.to_string() })),
                                (d, s) => {
                                    let txs: Vec<String> = [d.ok(), s.ok()].into_iter().flatten().collect();
                                    json_rep(200, json!({ "ok": true, "transactions": txs, "explorateur": txs.first().map(|t| explorer(t)) }))
                                }
                            }
                        }
                    },
                    None => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // PETITS DÉPÔTS (sous ~0,0105 KAS) : trop petits pour être versés, ni renvoyés par la
                // fermeture. Renvoyés ENTIERS à l'adresse de retour, frais payés par la trésorerie
                // (`coffre092::retour_petits`). Coffre ouvert, ou fermé (sas orphelin, par son archive).
                // Comme pour envoyer : confirmation, puis mot de passe (et code) si le compte est protégé.
                ("POST", "/api/depot/renvoyer-petits") => match &cible {
                    _ if v["confirmation"].as_str() != Some("RENVOYER_PETITS") => json_rep(400, json!({ "erreur": crate::langue::tr("confirmation requise", "confirmation required") })),
                    None => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                    Some(a) => match cle_ch.map(|_| garde.ouvrir(cle_ch, &owner, &v, true).map(|_| ())).unwrap_or(Ok(())) {
                        Err(r) => r,
                        Ok(()) => {
                            let ouvert = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || crate::coffre::charger().is_some_and(|e| crate::coffre::lignee_de(Some(&e)).is_some()));
                            let archive = if ouvert { None } else { archive_fermee(&a.etat).map(|(p, _)| p.to_string_lossy().into_owned()) };
                            if !ouvert && archive.is_none() {
                                json_rep(409, json!({ "erreur": crate::langue::tr("ce mandat n'a pas de coffre à adresse de dépôt (ni ouvert, ni fermé)", "this mandate has no vault with a deposit address (open or closed)") }))
                            } else {
                                let lancer = || {
                                    handle.block_on(async {
                                        let c = connect_silencieux().await?;
                                        let r = async {
                                            let petits = crate::coffre092::petits_depots(&c, &owner, archive.as_deref()).await?;
                                            let treso: Vec<u64> = c.get_utxos_by_addresses(vec![address(&owner)]).await?.iter().filter(|u| u.utxo_entry.block_daa_score != u64::MAX).map(|u| u.utxo_entry.amount).collect();
                                            Ok::<_, Box<dyn std::error::Error>>((petits.clone(), crate::coffre092::controle_retour_petits(&petits, &treso)))
                                        }
                                        .await;
                                        liberer(&c).await?;
                                        let (petits, controle) = r?;
                                        Ok::<_, Box<dyn std::error::Error>>(match controle {
                                            Err(e) => Err(e),
                                            Ok(()) => Ok((petits, crate::coffre092::retour_petits(&owner, archive.as_deref()).await)),
                                        })
                                    })
                                };
                                let r = if ouvert { avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), lancer) } else { lancer() };
                                match r {
                                    Err(e) => json_rep(503, json!({ "erreur": e.to_string() })),
                                    Ok(Err(refus)) => {
                                        journal(json!({ "renvoyer_petits": a.id, "refus": refus }));
                                        json_rep(409, json!({ "erreur": refus }))
                                    }
                                    Ok(Ok((petits, envoi))) => {
                                        journal(json!({ "renvoyer_petits": a.id, "depots": petits.nombre, "resultat": envoi.as_ref().map_err(|e| e.to_string()) }));
                                        match envoi {
                                            Ok(txs) => json_rep(200, json!({ "ok": true, "renvoyes": txs.len(), "transactions": txs, "preuves": txs.iter().map(|t| explorer(t)).collect::<Vec<_>>(), "explorateur": txs.first().map(|t| explorer(t)) })),
                                            Err(e) => json_rep(502, json!({ "erreur": e.to_string() })),
                                        }
                                    }
                                }
                            }
                        }
                    },
                },
                // Verser dans le coffre les dépôts en attente à son adresse de dépôt (sans clé).
                // Deux étages : le coffre principal alimente un agent. Paiement du coffre principal (clé de
                // distribution, au débit de ses règles) vers l'adresse de dépôt de l'agent, puis versement
                // sans clé du dépôt dans le coffre de l'agent. Le réseau borne le débit total, quoi qu'il arrive.
                ("POST", "/api/principal/alimenter") => {
                    let principal = agents::coffre_principal(&liste).cloned();
                    let montant = v["montant_sompi"].as_u64().filter(|m| (1..=100_000_000_000).contains(m));
                    match (principal, &cible, montant) {
                        (None, _, _) => json_rep(409, json!({ "erreur": "aucun coffre principal : créez-le d'abord", "motif": "pas_de_principal" })),
                        (_, None, _) => json_rep(404, json!({ "erreur": "agent inconnu" })),
                        (Some(p), Some(a), _) if p.id == a.id => json_rep(400, json!({ "erreur": "le coffre principal ne s'alimente pas lui-même" })),
                        (_, Some(a), _) if a.ferme.is_some() => json_rep(409, json!({ "erreur": "ce coffre d'agent est fermé", "motif": "ferme" })),
                        (Some(p), Some(a), _) if p.alimente.as_deref().is_some_and(|x| x != a.id) => json_rep(409, json!({ "erreur": "le coffre principal ne peut payer que l'agent choisi à sa création : le réseau refuserait tout autre versement", "motif": "pas_son_agent" })),
                        (_, _, None) => json_rep(400, json!({ "erreur": "montant invalide" })),
                        (Some(p), Some(a), Some(m)) => {
                            let pk_agent = agents::xonly_pub(a, &agent_principal);
                            let depot = match pk_agent {
                                Some(pk) => avec_coffre(&a.etat, a.regles, Some(pk), || crate::coffre092::adresse_depot_courante(&xonly(&owner), &pk)),
                                None => Err("clé publique de l'agent illisible".into()),
                            };
                            match (depot, agents::cle(&p, &agent_principal)) {
                                (Err(e), _) => json_rep(400, json!({ "erreur": e.to_string() })),
                                (Ok((_, min)), _) if m < min => json_rep(400, json!({ "erreur": format!("au moins {} KAS par versement (la capacité de l'agent plus les frais)", min as f64 / 1e8), "motif": "sous_le_minimum", "minimum_sompi": min })),
                                (Ok(_), _) if p.regles.is_some_and(|r| (m + crate::FEE) as i64 > r.capacite) => json_rep(400, json!({
                                    "erreur": "versement trop gros pour le coffre principal : sa capacité par paiement (frais compris) est dépassée ; versez moins, en plusieurs fois",
                                    "motif": "capacite_principal", "capacite_sompi": p.regles.map(|r| r.capacite),
                                })),
                                (_, Err(e)) => json_rep(500, json!({ "erreur": format!("clé de distribution du coffre principal illisible : {e}") })),
                                (Ok((adr, _)), Ok(kp)) => {
                                    let paiement = avec_coffre(&p.etat, p.regles, agents::xonly_pub(&p, &agent_principal), || {
                                        handle.block_on(crate::coffre::payer(&xonly(&owner), &kp, m, kaspa_txscript::pay_to_address_script(&adr), false, 60))
                                    });
                                    journal(json!({ "principal_alimente": a.id, "sompi": m, "resultat": paiement.as_ref().map_err(|e| e.to_string()) }));
                                    match paiement {
                                        Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                                        Ok(txid) => {
                                            // Le dépôt peut ne pas être encore visible : la console le versera au
                                            // prochain passage (même geste que « Verser les dépôts »).
                                            let verse = avec_coffre(&a.etat, a.regles, pk_agent, || handle.block_on(crate::coffre092::verser_depots(&xonly(&owner), &pk_agent.unwrap_or_default())));
                                            agents::noter(&defaut, &a.id, "alimente_par_principal", Some(m as i64));
                                            json_rep(200, json!({
                                                "ok": true,
                                                "paiement": explorer(&txid),
                                                "verses": verse.as_ref().map(|t| t.len()).unwrap_or(0),
                                                "versement_en_attente": verse.as_ref().map(|t| t.is_empty()).unwrap_or(true),
                                            }))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ("POST", "/api/depot/verser") => match (&cible, cle_cible) {
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(crate::coffre092::verser_depots(&xonly(&owner), &crate::agent_pk(&k))));
                        journal(json!({ "verser_depots": a.id, "resultat": r.as_ref().map(|t| t.len()).map_err(|e| e.to_string()) }));
                        match r {
                            Ok(txs) => json_rep(200, json!({ "ok": true, "verses": txs.len(), "explorateur": txs.last().map(|t| explorer(t)) })),
                            Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                        }
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                ("GET", "/api/solde") => match handle.block_on(async {
                    let c = connect_silencieux().await?;
                    let s: u64 = c.get_utxos_by_addresses(vec![address(&owner)]).await?.iter().map(|u| u.utxo_entry.amount).sum();
                    liberer(&c).await?;
                    Ok::<u64, Box<dyn std::error::Error>>(s)
                }) {
                    Ok(s) => json_rep(200, json!({ "solde_proprietaire_sompi": s })),
                    Err(e) => json_rep(503, json!({ "erreur": e.to_string() })),
                },
                ("GET", "/api/verifier-lignee") => match (&cible, cle_cible) {
                    // Coffre à lignée : la vérification qu'un tiers ferait (src/verification.rs) :
                    // fiche recalculée, création relue et auditée, deux nœuds d'accord.
                    (Some(a), Some(Ok(k))) if avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || crate::coffre::lignee_de(crate::coffre::charger().as_ref()).is_some()) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                            let f = crate::coffre092::fiche(&xonly(&owner), &crate::agent_pk(&k))?;
                            let r = handle.block_on(crate::verification::verifier_en_ligne(&f))?;
                            Ok::<_, Box<dyn std::error::Error>>((f, r))
                        });
                        match r {
                            Ok((f, r)) => json_rep(200, json!({ "ok": true, "lignee": f.lignee, "contrat": "Plafond, cœur v0.9.2", "pieces_creation": r.k, "pieces_vivantes": r.vivantes,
                                "genese_relue": r.genese_relue, "noeuds": r.noeuds, "pieces_etrangeres": r.etrangeres, "notes": r.notes, "detail": crate::verification::texte(&f, &r) })),
                            Err(e) => json_rep(200, json!({ "ok": false, "detail": e.to_string() })),
                        }
                    }
                    (Some(a), Some(Ok(k))) => {
                        let pk = xonly(&owner);
                        match avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(async {
                            let c = connect_silencieux().await?;
                            let e = retrouver_coffre(&c, &pk, &k).await;
                            liberer(&c).await?;
                            e
                        })) {
                            Ok(e) => json_rep(200, json!({ "ok": true, "lignee": e.cov_id, "sortie": format!("{}:{}", e.txid, e.index), "contrat": "AgentBudget v0.5.1" })),
                            Err(e) => json_rep(200, json!({ "ok": false, "detail": e.to_string() })),
                        }
                    }
                    _ => json_rep(404, json!({ "erreur": crate::langue::tr("agent inconnu", "unknown agent") })),
                },
                // ---------- Ajout de fonds à la trésorerie ----------
                // Dépôt crypto : seul Kaspa est réellement encaissable aujourd'hui ; les autres monnaies
                // demandent un prestataire (phase 2) : refus explicite, jamais d'adresse inventée.
                ("POST", "/api/depot") => match v["monnaie"].as_str() {
                    Some("kas") => {
                        let adresse = address(&owner).to_string();
                        json_rep(200, json!({ "adresse": adresse, "qr": qr(&adresse), "demo": false }))
                    }
                    Some(m) => json_rep(501, json!({ "erreur": crate::langue::trf(format!("Paiement en {} : disponible en phase 2. Utilisez Kaspa.", m.to_uppercase()), format!("Payment in {}: available in phase 2. Use Kaspa.", m.to_uppercase())) })),
                    None => json_rep(400, json!({ "erreur": crate::langue::tr("monnaie manquante", "currency missing") })),
                },
                // Carte / virement : aucun prestataire branché ; la console ne crédite jamais un solde fictif.
                ("POST", "/api/paiement") => json_rep(501, json!({ "erreur": crate::langue::tr("Paiement par carte ou virement : disponible en phase 2. Utilisez Kaspa ou les fonds de test.", "Card or bank transfer payment: available in phase 2. Use Kaspa or the test funds.") })),
                // ---------- Paramètres > Sécurité ----------
                ("GET", "/api/securite") => {
                    let adresse = address(&owner).to_string();
                    let compte = lire_compte(cle_ch);
                    let chiffrement = match cle_ch.map(cle::lire) {
                        Some(Ok(f)) => json!({ "mode": "fichier_chiffre", "algorithme": "Argon2id + XChaCha20-Poly1305", "memoire_kio": f.m_kio, "passes": f.t, "version": f.version, "phrase_disponible": f.version >= 2 }),
                        Some(Err(e)) => json!({ "mode": "erreur", "detail": e.to_string() }),
                        None => json!({ "mode": "cles_de_test" }),
                    };
                    json_rep(200, json!({ "adresse": adresse, "qr": qr(&adresse), "chiffrement": chiffrement, "essai": est_essai(), "sauvegarde_faite": compte.sauvegarde_faite, "double_auth": garde.double_auth_reelle.unwrap_or(compte.double_auth), "chemin_derivation": cle::CHEMIN_DERIVATION, "reseau": "testnet-10" }))
                }
                ("POST", "/api/compte/proteger") => {
                    let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                    let conf = zeroize::Zeroizing::new(v["confirmation"].as_str().unwrap_or("").to_string());
                    if !est_essai() {
                        json_rep(409, json!({ "erreur": crate::langue::tr("ce compte est déjà protégé", "this account is already protected") }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": crate::langue::tr("mot de passe trop court (12 caractères minimum)", "password too short (12 characters minimum)") }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": crate::langue::tr("les deux mots de passe diffèrent", "the two passwords differ") }))
                    } else {
                        match proteger_essai(&mdp) {
                            Ok(()) => json_rep(200, json!({ "protege": true })),
                            Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                        }
                    }
                }
                // Phrase de récupération : mot de passe + code si la double authentification est active.
                ("POST", "/api/recuperation") => match garde.ouvrir(cle_ch, &owner, &v, true) {
                    Err(r) => r,
                    Ok((_, None)) => json_rep(409, json!({ "erreur": crate::langue::tr("compte créé avant les phrases de récupération : sauvegardez le fichier de clé chiffré", "account created before recovery phrases: back up the encrypted key file") })),
                    Ok((_, Some(c))) => match cle::phrase(&c) {
                        Ok(p) => {
                            journal(json!({ "recuperation": "phrase affichée" }));
                            json_rep(200, json!({ "mots": p.split(' ').collect::<Vec<_>>() }))
                        }
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                },
                // Confirmation de la sauvegarde : 3 mots demandés au hasard par la page.
                ("POST", "/api/recuperation/confirmer") => match garde.ouvrir(cle_ch, &owner, &v, false) {
                    Err(r) => r,
                    Ok((_, None)) => json_rep(409, json!({ "erreur": crate::langue::tr("aucune phrase pour ce compte", "no recovery phrase for this account") })),
                    Ok((_, Some(c))) => {
                        let phrase = cle::phrase(&c).unwrap_or_default();
                        let mots: Vec<&str> = phrase.split(' ').collect();
                        let essais: Vec<(usize, String)> = v["positions"].as_array().into_iter().flatten().zip(v["mots"].as_array().into_iter().flatten()).filter_map(|(p, m)| Some((p.as_u64()? as usize, m.as_str()?.trim().to_lowercase()))).collect();
                        // R66 : trois positions DISTINCTES au moins (sinon un mot se devine seul, en 2048 essais),
                        // et chaque essai manqué compte pour le verrouillage.
                        let distinctes = essais.iter().map(|(p, _)| *p).collect::<std::collections::BTreeSet<_>>().len();
                        let juste = distinctes >= 3 && essais.iter().all(|(p, m)| mots.get(*p).is_some_and(|x| *x == m));
                        if !juste {
                            garde.echec_secret("mots de la phrase de récupération incorrects");
                            json_rep(400, json!({ "erreur": crate::langue::tr("un ou plusieurs mots ne correspondent pas : vérifiez votre sauvegarde", "one or more words do not match: check your backup") }))
                        } else {
                            let mut compte = lire_compte(cle_ch);
                            compte.sauvegarde_faite = true;
                            match ecrire_compte(cle_ch.unwrap_or_default(), &compte) {
                                Ok(()) => json_rep(200, json!({ "ok": true })),
                                Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                            }
                        }
                    }
                },
                // Export de la clé privée en clair : mot de passe + double authentification ; journalisé.
                ("POST", "/api/cle-export") => match garde.ouvrir(cle_ch, &owner, &v, true) {
                    Err(r) => r,
                    Ok((k, _)) => {
                        journal(json!({ "export_cle": "clé privée exportée" }));
                        json_rep(200, json!({ "cle_privee": hex::encode(k.secret_bytes()), "adresse": address(&k).to_string(), "chemin_derivation": cle::CHEMIN_DERIVATION }))
                    }
                },
                // R65 : ce fichier et le mot de passe suffisent, hors ligne, à retrouver la phrase : le code
                // de double authentification est donc exigé ici aussi quand elle est active.
                ("POST", "/api/cle-chiffree") => match garde.ouvrir(cle_ch, &owner, &v, true) {
                    Err(r) => r,
                    Ok(_) => match fs::read_to_string(cle_ch.unwrap_or_default()) {
                        Ok(t) => json_rep(200, json!({ "fichier": serde_json::from_str::<Value>(&t).unwrap_or(Value::Null) })),
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                },
                ("POST", "/api/double-auth/preparer") => match garde.ouvrir(cle_ch, &owner, &v, true) {
                    Err(r) => r,
                    Ok((_, None)) => json_rep(409, json!({ "erreur": crate::langue::tr("double authentification : nécessite un compte avec phrase de récupération", "two-factor authentication: requires an account with a recovery phrase") })),
                    Ok((_, Some(c))) if c.totp.is_some() => json_rep(409, json!({ "erreur": crate::langue::tr("double authentification déjà active", "two-factor authentication already active") })),
                    Ok(_) => match double_auth::nouveau_secret() {
                        Ok(s) => {
                            let lien = double_auth::lien(&s, "proprietaire");
                            let r = json_rep(200, json!({ "qr": qr(&lien), "secret": double_auth::base32(&s) }));
                            double_auth_en_attente = Some(zeroize::Zeroizing::new(s));
                            r
                        }
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                },
                ("POST", "/api/double-auth/activer") => match (double_auth_en_attente.take(), garde.ouvrir(cle_ch, &owner, &v, false)) {
                    (None, _) => json_rep(409, json!({ "erreur": crate::langue::tr("aucune activation en cours", "no activation in progress") })),
                    (_, Err(r)) => r,
                    (Some(_), Ok((_, None))) => json_rep(409, json!({ "erreur": crate::langue::tr("aucune phrase pour ce compte", "no recovery phrase for this account") })),
                    (Some(s), Ok((_, Some(mut c)))) => {
                        if double_auth::verifier(&s, v["code"].as_str().unwrap_or(""), double_auth::maintenant(), 0).is_none() {
                            double_auth_en_attente = Some(s);
                            json_rep(400, json!({ "erreur": crate::langue::tr("code incorrect : vérifiez l'heure de votre téléphone et réessayez", "wrong code: check your phone's clock and try again") }))
                        } else {
                            c.totp = Some(s);
                            let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                            let ch = cle_ch.unwrap_or_default();
                            match cle::chiffrer_coffret(&c, &mdp).and_then(|f| cle::remplacer(ch, &f)) {
                                Ok(()) => {
                                    let mut compte = lire_compte(cle_ch);
                                    compte.double_auth = true;
                                    let _ = ecrire_compte(ch, &compte);
                                    garde.double_auth_reelle = Some(true);
                                    journal(json!({ "double_auth": "activée" }));
                                    json_rep(200, json!({ "ok": true }))
                                }
                                Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                            }
                        }
                    }
                },
                // Restaurer un compte depuis sa phrase : crée un NOUVEAU fichier de clé (jamais d'écrasement),
                // à ouvrir au prochain lancement de la console.
                ("POST", "/api/restaurer") => {
                    let mdp = zeroize::Zeroizing::new(v["nouveau_mot_de_passe"].as_str().unwrap_or("").to_string());
                    let phrase = zeroize::Zeroizing::new(v["phrase"].as_str().unwrap_or("").to_string());
                    let base = cle_ch.and_then(|c| std::path::Path::new(c).parent().map(|p| p.to_path_buf())).unwrap_or_else(|| std::path::PathBuf::from("."));
                    let sortie = base.join(format!("cle-proprietaire-restauree-{}.json", double_auth::maintenant()));
                    if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": crate::langue::tr("mot de passe trop court (12 caractères minimum)", "password too short (12 characters minimum)") }))
                    } else {
                    match cle::depuis_phrase(&phrase).and_then(|c| {
                        let k = cle::cle_du_coffret(&c)?;
                        cle::ecrire(sortie.to_str().ok_or("chemin invalide")?, &cle::chiffrer_coffret(&c, &mdp)?)?;
                        Ok(k)
                    }) {
                        Ok(k) => {
                            journal(json!({ "restauration": address(&k).to_string() }));
                            json_rep(200, json!({ "adresse": address(&k).to_string(), "meme_compte": k.x_only_public_key() == owner.x_only_public_key(), "fichier": sortie.to_string_lossy() }))
                        }
                        Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                    }
                    }
                }
                _ => json_rep(404, json!({ "erreur": crate::langue::tr("inconnu", "unknown") })),
            }
        };
        // Clés d'agent à l'ancien format : le mot de passe vient d'être vérifié, elles sont migrées. Une
        // seule tentative par session (celles d'un ancien mot de passe ne s'ouvriront pas) ; il n'est pas gardé.
        if let Some(mdp) = garde.mdp_verifie.take() {
            migrer(Some(&mdp));
            garde.retenir_mdp = false;
        }
        crate::entree::repondre(req, rep);
        None
    });
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;

/// Données du tableau de bord, une fois (commande `tableau`, utile en CI et pour le support).
pub async fn tableau_json(owner: &Keypair, agent: &Keypair) -> Res<Value> {
    tableau(owner, agent, None).await
}

/// « Tester l'agent » : la réponse du nœud est-elle un refus par le contrat du coffre (le script a été
/// exécuté et la règle du plafond, ou l'âge exigé, a échoué) ? Même critère que la campagne publique.
pub fn refus_du_contrat_console(e: &str) -> bool {
    crate::campagne::refus_du_contrat(crate::campagne::Genre::AuDelaDuMaximum, e) || crate::campagne::refus_du_contrat(crate::campagne::Genre::TropTot, e)
}

#[cfg(test)]
mod tests_refus_console {
    #[test]
    fn seul_un_refus_du_script_du_coffre_compte() {
        let ok = "REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction ab: failed to verify the signature script: script ran, but verification failed";
        let tot = "RPC Server (remote error) -> Rejected transaction ab: failed to verify the signature script: Unsatisfied lock time";
        let etranger = "REFUSÉ par le réseau : Rejected transaction ab: failed to verify the signature script: wrong script hash";
        assert!(super::refus_du_contrat_console(ok) && super::refus_du_contrat_console(tot));
        assert!(!super::refus_du_contrat_console(etranger) && !super::refus_du_contrat_console("WebSocket is not connected"));
    }
}
