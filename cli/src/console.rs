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
use std::io::Read;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;

pub const PORT: u16 = 8404;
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
        .with_header(h("Content-Security-Policy", "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"))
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
    let base = format!("trésorerie insuffisante : ce mandat bloque {} jetons dans son coffre dès la création (le réseau ne garantit le plafond que sur l'argent déjà dans le coffre), votre trésorerie en a {}", j(depot), j(tresorerie));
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
    let coeur = crate::coffre::coeur_de(&xonly(owner), &crate::agent_pk(agent));
    if etat.attestation.is_none() {
        // Sans attendre : si la création n'est pas encore inscrite, on le dit et on réessaiera.
        let inscrite = match coeur.artifact_v092() {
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

fn journal(entree: Value) {
    use std::io::Write;
    let ligne = json!({ "instant": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), "action": entree });
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open("console-journal.jsonl") {
        let _ = writeln!(f, "{ligne}");
    }
    crate::sobriete::borner("console-journal.jsonl", crate::sobriete::JOURNAL_MAX);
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
    println!("Mode essai (réseau de test) : pas de mot de passe. Trésorerie : {}", address(&owner));
    println!("Adresse de retour de test : {retour}");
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
        eprintln!("(navigateur non ouvert automatiquement : ouvrez le lien ci-dessus)");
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
                json_rep(410, json!({ "erreur": "ce lien a déjà servi ou a expiré (il ne s'ouvre qu'une fois, dans les deux minutes) : appuyez sur Entrée dans le terminal pour en obtenir un nouveau", "motif": "deja_servi" }))
            }
            Err(TicketRefuse::Inconnu) => json_rep(401, json!({ "erreur": "lien invalide : appuyez sur Entrée dans le terminal pour en obtenir un nouveau", "motif": "inconnu" })),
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
        println!("{titre} s'ouvre dans votre navigateur. Laissez cette fenêtre ouverte : elle fait tourner la console.");
        println!("Si la page ne s'est pas ouverte, collez ce lien dans la barre d'adresse du navigateur : {lien}");
    } else {
        println!("{titre} : ouvrez {lien}");
    }
    println!("(lien personnel : il ne s'ouvre qu'une fois, dans les deux minutes. Pour un nouveau lien, appuyez sur Entrée ici. Ctrl+C pour arrêter)");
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
                Ok(l) => println!("Nouveau lien (une seule ouverture, deux minutes ; il ferme la session précédente) : {l}"),
                Err(e) => eprintln!("nouveau lien impossible : {e}"),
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
    println!("Compte ouvert.");
    match portefeuille_retour_test(&dossier, &enveloppe) {
        Ok(a) => {
            println!("Adresse de retour de test (proposée pour les nouveaux mandats) : {a}");
            *RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
        }
        Err(e) => eprintln!("portefeuille de retour de test indisponible : {e}"),
    }
    servir(&serveur, &session, handle, owner, agent, Some(fichiers.cle), Some(enveloppe));
    Ok(())
}

/// Compte ouvert : clé du propriétaire, agent principal, et enveloppe qui chiffre les clés d'agent.
pub type CompteOuvert = (Keypair, agents::Principal, cle::Enveloppe);

/// Phase verrouillée : seules la page, l'état du compte, la création et la connexion répondent.
pub fn porte(serveur: &tiny_http::Server, session: &Session, fichiers: &FichiersCompte) -> Res<CompteOuvert> {
    let port = serveur.server_addr().to_ip().map(|a| a.port()).unwrap_or(PORT);
    let hotes = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let origines = [format!("http://127.0.0.1:{port}"), format!("http://localhost:{port}")];
    let mut garde = Garde::neuve();
    for mut req in serveur.incoming_requests() {
        let entetes: Vec<(String, String)> = req.headers().iter().map(|h| (h.field.as_str().as_str().to_ascii_lowercase(), h.value.as_str().to_string())).collect();
        let entete = |nom: &str| entetes.iter().find(|(k, _)| k == &nom.to_ascii_lowercase()).map(|(_, v)| v.clone());
        let chemin = req.url().split('?').next().unwrap_or("").to_string();
        let methode = req.method().as_str().to_string();
        let mut ouvert = None;
        let rep = if !entete("Host").is_some_and(|h| hotes.contains(&h)) {
            json_rep(421, json!({ "erreur": "hôte non autorisé" }))
        } else if methode == "GET" && chemin == "/" {
            reponse(200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec())
        } else if methode == "POST" && chemin == "/api/session" {
            if entete("Origin").is_none_or(|o| origines.contains(&o)) { session.repondre_echange(entete("X-Ticket")) } else { json_rep(403, json!({ "erreur": "origine refusée" })) }
        } else if !session.jeton_ok(entete("X-Jeton")) {
            json_rep(401, json!({ "erreur": "session fermée : dans la fenêtre du terminal où Plafond tourne, appuyez sur Entrée, puis ouvrez le nouveau lien affiché" }))
        } else if methode == "POST" && !entete("Origin").is_none_or(|o| origines.contains(&o)) {
            json_rep(403, json!({ "erreur": "origine refusée" }))
        } else {
            let mut corps = String::new();
            let _ = req.as_reader().take(16 * 1024).read_to_string(&mut corps);
            let v: Value = serde_json::from_str(&corps).unwrap_or(Value::Null);
            zeroize::Zeroize::zeroize(&mut corps);
            let existe = std::path::Path::new(&fichiers.cle).exists();
            match (methode.as_str(), chemin.as_str()) {
                ("GET", "/api/compte/etat") => json_rep(200, json!({ "ouvert": false, "existe": existe, "double_auth": lire_compte(Some(&fichiers.cle)).double_auth })),
                ("POST", "/api/compte/creer") => {
                    let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                    let conf = zeroize::Zeroizing::new(v["confirmation"].as_str().unwrap_or("").to_string());
                    if existe {
                        json_rep(409, json!({ "erreur": "un compte existe déjà sur cet ordinateur : connectez-vous" }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": "mot de passe trop court (12 caractères minimum)" }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": "les deux mots de passe diffèrent" }))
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
                        json_rep(429, json!({ "erreur": "trop d'essais : réessayez dans une minute" }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": "mot de passe trop court (12 caractères minimum)" }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": "les deux mots de passe diffèrent" }))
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
                ("POST", "/api/compte/ouvrir") if !existe => json_rep(404, json!({ "erreur": "aucun compte sur cet ordinateur : créez-en un" })),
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
                _ => json_rep(423, json!({ "erreur": "compte verrouillé : connectez-vous", "verrouille": true })),
            }
        };
        let _ = req.respond(rep);
        if let Some(k) = ouvert {
            return Ok(k);
        }
    }
    Err("console arrêtée avant l'ouverture du compte".into())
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
}

impl Garde {
    fn neuve() -> Self {
        Garde { echecs: 0, verrou: None, dernier_pas: 0, echecs_code: 0, verrous_code: 0, retenir_mdp: false, mdp_verifie: None }
    }

    fn ouvrir(&mut self, chemin_cle: Option<&str>, owner: &Keypair, v: &Value, exiger_code: bool) -> Result<(Keypair, Option<cle::Coffret>), Rep> {
        self.ouvrir_avec(chemin_cle, Some(owner), v, exiger_code)
    }

    /// `attendu` : clé que le fichier doit contenir (None à la connexion, quand rien n'est encore chargé).
    fn ouvrir_avec(&mut self, chemin_cle: Option<&str>, attendu: Option<&Keypair>, v: &Value, exiger_code: bool) -> Result<(Keypair, Option<cle::Coffret>), Rep> {
        let Some(chemin) = chemin_cle else {
            return Err(json_rep(409, json!({ "erreur": "mode test : clés dérivées d'une phrase de test, aucun fichier de clé" })));
        };
        if self.verrou.is_some_and(|t| Instant::now() < t) {
            return Err(json_rep(429, json!({ "erreur": "trop d'essais : réessayez dans une minute" })));
        }
        let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
        let ouvert = cle::lire(chemin).and_then(|f| cle::ouvrir_tout(&f, &mdp)).ok().filter(|(k, _)| attendu.is_none_or(|o| k.x_only_public_key() == o.x_only_public_key()));
        let Some((k, coffret)) = ouvert else {
            return Err(self.echec("mot de passe incorrect"));
        };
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
                        return Err(json_rep(403, json!({ "erreur": "code de double authentification incorrect ou expiré" })));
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
        json_rep(403, json!({ "erreur": quoi }))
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
pub fn servir(serveur: &tiny_http::Server, session: &Session, handle: Handle, owner: Keypair, agent_principal: impl Into<agents::Principal>, chemin_cle: Option<String>, enveloppe: Option<cle::Enveloppe>) {
    let agent_principal: agents::Principal = agent_principal.into();
    let port = serveur.server_addr().to_ip().map(|a| a.port()).unwrap_or(PORT);
    let hotes = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let origines = [format!("http://127.0.0.1:{port}"), format!("http://localhost:{port}")];
    let mut cours = Cours { valeur: None, lu: None };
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
    for mut req in serveur.incoming_requests() {
        let entetes: Vec<(String, String)> = req.headers().iter().map(|h| (h.field.as_str().as_str().to_ascii_lowercase(), h.value.as_str().to_string())).collect();
        let entete = |nom: &str| entetes.iter().find(|(k, _)| k == &nom.to_ascii_lowercase()).map(|(_, v)| v.clone());
        let hote_ok = entete("Host").is_some_and(|h| hotes.contains(&h));
        let url = req.url().to_string();
        let chemin = url.split('?').next().unwrap_or("").to_string();
        let methode = req.method().as_str().to_string();
        let jeton_ok = session.jeton_ok(entete("X-Jeton"));
        let origine_ok = entete("Origin").is_none_or(|o| origines.contains(&o));
        let rep = if !hote_ok {
            json_rep(421, json!({ "erreur": "hôte non autorisé" }))
        } else if methode == "GET" && chemin == "/" {
            reponse(200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec())
        } else if methode == "POST" && chemin == "/api/session" {
            if origine_ok { session.repondre_echange(entete("X-Ticket")) } else { json_rep(403, json!({ "erreur": "origine refusée" })) }
        } else if !jeton_ok {
            json_rep(401, json!({ "erreur": "session fermée ou invalide : appuyez sur Entrée dans le terminal pour obtenir un nouveau lien" }))
        } else if methode == "POST" && !origine_ok {
            json_rep(403, json!({ "erreur": "origine refusée" }))
        } else {
            let mut corps = String::new();
            let _ = req.as_reader().take(16 * 1024).read_to_string(&mut corps);
            let v: Value = serde_json::from_str(&corps).unwrap_or(Value::Null);
            zeroize::Zeroize::zeroize(&mut corps); // le corps peut contenir un secret d'agent
            let liste = agents::charger(&defaut);
            // Agent visé : paramètre `agent` (URL ou corps), le principal par défaut.
            let id = param(&url, "agent").or_else(|| v["agent"].as_str().map(String::from)).unwrap_or_else(|| agents::PRINCIPAL.into());
            let cible = liste.iter().find(|a| a.id == id).cloned();
            let cle_cible = cible.as_ref().map(|a| agents::cle(a, &agent_principal));
            match (methode.as_str(), chemin.as_str()) {
                ("GET", "/api/compte/etat") => json_rep(200, json!({ "ouvert": true })),
                ("POST", "/api/compte/creer" | "/api/compte/ouvrir" | "/api/compte/restaurer") => json_rep(409, json!({ "erreur": "compte déjà ouvert" })),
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
                        let mut ligne = json!({ "id": a.id, "nom": a.nom, "identifiant": agents::xonly_pub(a, &agent_principal).map(hex::encode), "connexion": connexion_json(a), "echeance": a.echeance, "retour": a.retour });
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
                        "compte": { "mode": if cle_ch.is_some() { "fichier_chiffre" } else { "cles_de_test" }, "essai": est_essai(), "sauvegarde_faite": compte.sauvegarde_faite, "double_auth": compte.double_auth },
                    }))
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
                        _ if v["confirmation"].as_str() != Some("ENVOYER") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                        (_, Err(e), _, _) => json_rep(400, json!({ "erreur": e.to_string() })),
                        (_, _, None, _) => json_rep(400, json!({ "erreur": "montant invalide" })),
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
                        None => json_rep(409, json!({ "erreur": "aucun portefeuille de retour en attente de vérification" })),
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
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // Créer un agent = l'inscrire (clé neuve) puis ouvrir son coffre. Si l'ouverture échoue
                // (trésorerie vide), l'agent reste inscrit et son coffre pourra être ouvert ensuite.
                ("POST", "/api/agents") => {
                    if v["confirmation"].as_str() != Some("CREER") {
                        json_rep(400, json!({ "erreur": "confirmation requise" }))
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
                                if let Some(j) = duree {
                                    let _ = agents::fixer_echeance(&defaut, &a.id, Some(crate::double_auth::maintenant() + j as u64 * 86_400));
                                }
                                if ret.is_some() {
                                    let _ = agents::fixer_retour(&defaut, &a.id, ret.clone());
                                    let _ = agents::noter_cours(&defaut, &a.id, cours.lire().and_then(|c| c["usd"].as_f64()));
                                    a.retour = ret;
                                }
                                let r = agents::cle(&a, &agent_principal).and_then(|k| {
                                    avec_coffre(&a.etat, a.regles, agents::xonly_pub(&a, &agent_principal), || {
                                        handle.block_on(crate::coffre::deployer_vers(&owner, &k, a.retour.as_deref()))
                                    })
                                });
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
                    None => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                ("POST", "/api/secrets") => match (&cible, cible.as_ref().map(|a| agents::publique(a, &agent_principal))) {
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
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                ("POST", "/api/secrets/supprimer") => match &cible {
                    Some(a) => match secrets::supprimer(&agents::base_fichiers(a, &defaut), v["nom"].as_str().unwrap_or("")) {
                        Ok(()) => {
                            journal(json!({ "secret": "supprimé", "agent": a.id, "nom": v["nom"] }));
                            json_rep(200, json!({ "ok": true }))
                        }
                        Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                    },
                    None => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // ---------- Connecter l'agent ----------
                // 1. Préparer : kit scellé par un code à usage unique (affiché une seule fois). La console
                //    garde la clé tant que l'utilisateur n'a pas confirmé la remise.
                //    R72 : le kit et son code sortent la clé privée de l'agent ; comme pour l'export d'une clé,
                //    le mot de passe du propriétaire est exigé (et le code à 6 chiffres si la double
                //    authentification est active). Sans fichier de clé (clés de test), rien à demander.
                ("POST", "/api/connecter/preparer") => match (cle_ch.map(|_| garde.ouvrir(cle_ch, &owner, &v, true).map(|_| ())).unwrap_or(Ok(())), &cible) {
                    (Err(r), _) => r,
                    (_, None) => json_rep(404, json!({ "erreur": "agent inconnu" })),
                    (_, Some(a)) if a.cle == "env" => json_rep(409, json!({ "erreur": "agent de test : sa clé est fournie par l'environnement, il n'y a rien à remettre" })),
                    (_, Some(a)) if agents::est_connecte(a) => json_rep(409, json!({ "erreur": "agent déjà connecté : la console n'a plus sa clé" })),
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
                    _ => json_rep(409, json!({ "erreur": "aucune connexion en cours pour cet agent" })),
                },
                // Secrets chiffrés à transmettre à un agent déjà connecté (seul l'agent sait les lire).
                // Signés par le propriétaire (R71) : l'agent refuse tout fichier fabriqué ou modifié en route.
                ("GET", "/api/secrets-chiffres") => match (&cible, cible.as_ref().map(|a| agents::publique(a, &agent_principal))) {
                    (Some(a), Some(Ok(k))) => match secrets::exporter(&owner, &k, &agents::base_fichiers(a, &defaut), double_auth::maintenant()) {
                        Ok(e) => json_rep(200, json!({ "secrets": e, "fichier": format!("secrets-{}.json", a.id) })),
                        Err(e) => json_rep(500, json!({ "erreur": e.to_string() })),
                    },
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                ("POST", "/api/renommer") => match agents::renommer(&defaut, &id, v["nom"].as_str().unwrap_or("")) {
                    Ok(()) => json_rep(200, json!({ "ok": true })),
                    Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                },
                ("POST", "/api/creer") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("CREER") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    // Fermer est définitif : le coffre d'un mandat fermé ne se rouvre pas.
                    (Some(a), _) if fermeture_json(a, "").is_some() => json_rep(409, json!({ "erreur": "ce coffre a été fermé définitivement : créez un nouveau mandat", "motif": "ferme" })),
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                            handle.block_on(crate::coffre::deployer_vers(&owner, &k, a.retour.as_deref()))
                        });
                        journal(json!({ "creer": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // Arrêt d'urgence : sans mot de passe, pour qu'il ne soit jamais freiné. Il ne peut que
                // rapatrier les fonds vers la trésorerie du propriétaire (imposé par le contrat).
                ("POST", "/api/geler") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("GELER") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(geler(&owner, &k, false, 0)));
                        journal(json!({ "geler": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        if let Ok(txids) = &r {
                            agents::noter(&defaut, &a.nom, "arret", None);
                            noter_fermeture(&defaut, a, txids, &address(&owner).to_string(), false);
                        }
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // Tester l'agent (avant de le connecter, tant que la console a sa clé) : 1) un paiement
                // au-delà du plafond par achat, outil bridé levé : c'est le réseau qui doit le refuser ;
                // 2) un petit paiement normal. Les deux vont vers la trésorerie : l'argent revient chez soi.
                // Le refus d'abord : un paiement normal en attente rendrait la pièce indisponible et le
                // refus serait celui d'une double dépense, pas celui du contrat.
                ("POST", "/api/tester") => match (&cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("TESTER") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    (Some(a), _) if agents::est_connecte(a) => json_rep(409, json!({ "erreur": "agent connecté : la console n'a plus sa clé ; le test se fait depuis le serveur de l'agent", "motif": "connecte" })),
                    (Some(a), Some(Ok(k))) => match a.regles {
                        None => json_rep(409, json!({ "erreur": "mandat sans règles : rien à tester" })),
                        Some(rg) => {
                            let vers = kaspa_txscript::pay_to_address_script(&address(&owner));
                            let trop = (rg.capacite.max(0) as u64).saturating_add(10_000_000);
                            let refus = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || {
                                handle.block_on(crate::coffre::payer(&xonly(&owner), &k, trop, vers.clone(), true, 0))
                            });
                            let (refus_ok, refus_txt) = match &refus {
                                // refus du contrat : le script du coffre a répondu « faux »
                                Err(e) if e.to_string().starts_with("REFUSÉ") && e.to_string().contains("script") => (Some(true), e.to_string()),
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
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                ("POST", "/api/geler-tout") => {
                    if v["confirmation"].as_str() != Some("GELER") {
                        json_rep(400, json!({ "erreur": "confirmation requise" }))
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
                    (None, _, _) => json_rep(400, json!({ "erreur": "montant invalide" })),
                    (Some(m), Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(recharger(&owner, &k, m)));
                        journal(json!({ "alimenter": m, "agent": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // Reprendre : retrait partiel vers l'adresse de retour (coffre à lignée). Les frais
                // sont comptés au rythme du coffre : l'outil attend au plus une minute, sinon il dit
                // dans combien de temps ce sera possible. Fermer (/api/geler) reste immédiat.
                ("POST", "/api/reprendre") => match (v["montant_sompi"].as_u64().filter(|m| (1_000_000..=100_000_000_000).contains(m)), &cible, cle_cible) {
                    _ if v["confirmation"].as_str() != Some("REPRENDRE") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    (None, _, _) => json_rep(400, json!({ "erreur": "montant invalide" })),
                    (Some(m), Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(crate::coffre092::reprendre(&owner, &k, m, 60)));
                        journal(json!({ "reprendre": m, "agent": a.id, "resultat": r.as_ref().map_err(|e| e.to_string()) }));
                        resultat(r)
                    }
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // Coffre FERMÉ : renvoyer à l'adresse de retour ce qui est arrivé trop tard à son adresse
                // de dépôt (sas orphelin) et les pièces sans lignée laissées à son adresse.
                ("POST", "/api/depot/renvoyer") => match &cible {
                    _ if v["confirmation"].as_str() != Some("RENVOYER") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    Some(a) => match archive_fermee(&a.etat) {
                        None => json_rep(409, json!({ "erreur": "ce coffre n'est pas fermé : ses dépôts en attente se versent dans le coffre" })),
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
                    None => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // PETITS DÉPÔTS (sous ~0,0105 KAS) : trop petits pour être versés, ni renvoyés par la
                // fermeture. Renvoyés ENTIERS à l'adresse de retour, frais payés par la trésorerie
                // (`coffre092::retour_petits`). Coffre ouvert, ou fermé (sas orphelin, par son archive).
                // Comme pour envoyer : confirmation, puis mot de passe (et code) si le compte est protégé.
                ("POST", "/api/depot/renvoyer-petits") => match &cible {
                    _ if v["confirmation"].as_str() != Some("RENVOYER_PETITS") => json_rep(400, json!({ "erreur": "confirmation requise" })),
                    None => json_rep(404, json!({ "erreur": "agent inconnu" })),
                    Some(a) => match cle_ch.map(|_| garde.ouvrir(cle_ch, &owner, &v, true).map(|_| ())).unwrap_or(Ok(())) {
                        Err(r) => r,
                        Ok(()) => {
                            let ouvert = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || crate::coffre::charger().is_some_and(|e| crate::coffre::lignee_de(Some(&e)).is_some()));
                            let archive = if ouvert { None } else { archive_fermee(&a.etat).map(|(p, _)| p.to_string_lossy().into_owned()) };
                            if !ouvert && archive.is_none() {
                                json_rep(409, json!({ "erreur": "ce mandat n'a pas de coffre à adresse de dépôt (ni ouvert, ni fermé)" }))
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
                ("POST", "/api/depot/verser") => match (&cible, cle_cible) {
                    (Some(a), Some(Ok(k))) => {
                        let r = avec_coffre(&a.etat, a.regles, agents::xonly_pub(a, &agent_principal), || handle.block_on(crate::coffre092::verser_depots(&xonly(&owner), &crate::agent_pk(&k))));
                        journal(json!({ "verser_depots": a.id, "resultat": r.as_ref().map(|t| t.len()).map_err(|e| e.to_string()) }));
                        match r {
                            Ok(txs) => json_rep(200, json!({ "ok": true, "verses": txs.len(), "explorateur": txs.last().map(|t| explorer(t)) })),
                            Err(e) => json_rep(400, json!({ "erreur": e.to_string() })),
                        }
                    }
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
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
                    _ => json_rep(404, json!({ "erreur": "agent inconnu" })),
                },
                // ---------- Ajout de fonds à la trésorerie ----------
                // Dépôt crypto : seul Kaspa est réellement encaissable aujourd'hui ; les autres monnaies
                // demandent un prestataire (phase 2) : refus explicite, jamais d'adresse inventée.
                ("POST", "/api/depot") => match v["monnaie"].as_str() {
                    Some("kas") => {
                        let adresse = address(&owner).to_string();
                        json_rep(200, json!({ "adresse": adresse, "qr": qr(&adresse), "demo": false }))
                    }
                    Some(m) => json_rep(501, json!({ "erreur": format!("Paiement en {} : disponible en phase 2. Utilisez Kaspa.", m.to_uppercase()) })),
                    None => json_rep(400, json!({ "erreur": "monnaie manquante" })),
                },
                // Carte / virement : aucun prestataire branché ; la console ne crédite jamais un solde fictif.
                ("POST", "/api/paiement") => json_rep(501, json!({ "erreur": "Paiement par carte ou virement : disponible en phase 2. Utilisez Kaspa ou les fonds de test." })),
                // ---------- Paramètres > Sécurité ----------
                ("GET", "/api/securite") => {
                    let adresse = address(&owner).to_string();
                    let compte = lire_compte(cle_ch);
                    let chiffrement = match cle_ch.map(cle::lire) {
                        Some(Ok(f)) => json!({ "mode": "fichier_chiffre", "algorithme": "Argon2id + XChaCha20-Poly1305", "memoire_kio": f.m_kio, "passes": f.t, "version": f.version, "phrase_disponible": f.version >= 2 }),
                        Some(Err(e)) => json!({ "mode": "erreur", "detail": e.to_string() }),
                        None => json!({ "mode": "cles_de_test" }),
                    };
                    json_rep(200, json!({ "adresse": adresse, "qr": qr(&adresse), "chiffrement": chiffrement, "essai": est_essai(), "sauvegarde_faite": compte.sauvegarde_faite, "double_auth": compte.double_auth, "chemin_derivation": cle::CHEMIN_DERIVATION, "reseau": "testnet-10" }))
                }
                ("POST", "/api/compte/proteger") => {
                    let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                    let conf = zeroize::Zeroizing::new(v["confirmation"].as_str().unwrap_or("").to_string());
                    if !est_essai() {
                        json_rep(409, json!({ "erreur": "ce compte est déjà protégé" }))
                    } else if mdp.chars().count() < 12 {
                        json_rep(400, json!({ "erreur": "mot de passe trop court (12 caractères minimum)" }))
                    } else if *mdp != *conf {
                        json_rep(400, json!({ "erreur": "les deux mots de passe diffèrent" }))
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
                    Ok((_, None)) => json_rep(409, json!({ "erreur": "compte créé avant les phrases de récupération : sauvegardez le fichier de clé chiffré" })),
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
                    Ok((_, None)) => json_rep(409, json!({ "erreur": "aucune phrase pour ce compte" })),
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
                            json_rep(400, json!({ "erreur": "un ou plusieurs mots ne correspondent pas : vérifiez votre sauvegarde" }))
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
                    Ok((_, None)) => json_rep(409, json!({ "erreur": "double authentification : nécessite un compte avec phrase de récupération" })),
                    Ok((_, Some(c))) if c.totp.is_some() => json_rep(409, json!({ "erreur": "double authentification déjà active" })),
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
                    (None, _) => json_rep(409, json!({ "erreur": "aucune activation en cours" })),
                    (_, Err(r)) => r,
                    (Some(_), Ok((_, None))) => json_rep(409, json!({ "erreur": "aucune phrase pour ce compte" })),
                    (Some(s), Ok((_, Some(mut c)))) => {
                        if double_auth::verifier(&s, v["code"].as_str().unwrap_or(""), double_auth::maintenant(), 0).is_none() {
                            double_auth_en_attente = Some(s);
                            json_rep(400, json!({ "erreur": "code incorrect : vérifiez l'heure de votre téléphone et réessayez" }))
                        } else {
                            c.totp = Some(s);
                            let mdp = zeroize::Zeroizing::new(v["mot_de_passe"].as_str().unwrap_or("").to_string());
                            let ch = cle_ch.unwrap_or_default();
                            match cle::chiffrer_coffret(&c, &mdp).and_then(|f| cle::remplacer(ch, &f)) {
                                Ok(()) => {
                                    let mut compte = lire_compte(cle_ch);
                                    compte.double_auth = true;
                                    let _ = ecrire_compte(ch, &compte);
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
                _ => json_rep(404, json!({ "erreur": "inconnu" })),
            }
        };
        // Clés d'agent à l'ancien format : le mot de passe vient d'être vérifié, elles sont migrées. Une
        // seule tentative par session (celles d'un ancien mot de passe ne s'ouvriront pas) ; il n'est pas gardé.
        if let Some(mdp) = garde.mdp_verifie.take() {
            migrer(Some(&mdp));
            garde.retenir_mdp = false;
        }
        let _ = req.respond(rep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_essai_puis_protege_garde_la_meme_cle() {
        let _v = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
        let d = std::env::temp_dir().join(format!("plafond-essai-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let dossier = d.to_string_lossy().into_owned();
        assert!(mode_essai(&dossier), "premier lancement : mode essai");
        let owner = cle::cle_du_coffret(&coffret_essai(&dossier).unwrap()).unwrap();
        assert_eq!(cle::cle_du_coffret(&coffret_essai(&dossier).unwrap()).unwrap().secret_bytes(), owner.secret_bytes(), "relu, pas recréé");
        *ESSAI.lock().unwrap() = Some(dossier.clone());
        let mdp = "un mot de passe assez long";
        proteger_essai(mdp).unwrap();
        assert!(!chemin_essai(&dossier).exists(), "la version en clair est effacée");
        assert!(!mode_essai(&dossier), "ensuite : parcours avec mot de passe");
        assert!(!est_essai());
        let rouvert = cle::dechiffrer(&cle::lire(&fichiers_compte(&dossier).cle).unwrap(), mdp).unwrap();
        assert_eq!(rouvert.secret_bytes(), owner.secret_bytes(), "mêmes adresses, mêmes clés d'agent");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn portefeuille_de_retour_de_test_cree_une_fois_et_chiffre() {
        let d = std::env::temp_dir().join(format!("plafond-retour-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let proprio = cle::nouvelle().unwrap();
        let env = cle::Enveloppe::du_proprietaire(&proprio);
        let dossier = d.to_string_lossy().into_owned();
        let a = portefeuille_retour_test(&dossier, &env).unwrap();
        assert!(a.starts_with("kaspatest:"));
        assert_ne!(a, address(&proprio).to_string(), "l'adresse de retour de test n'est pas la trésorerie");
        assert_eq!(portefeuille_retour_test(&dossier, &env).unwrap(), a, "relu, pas recréé");
        let texte = fs::read_to_string(d.join("retour-test.key")).unwrap();
        assert!(texte.trim_start().starts_with('{'), "clé chiffrée, jamais en clair");
        let _ = fs::remove_dir_all(&d);
    }

    /// Protections de la console, sans réseau : hôte, jeton, origine, confirmation.
    #[test]
    fn protections_de_la_console() {
        use std::sync::Arc;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = serveur.server_addr().to_ip().unwrap().port();
        let (s2, h) = (serveur.clone(), rt.handle().clone());
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let fil = std::thread::spawn(move || servir(&s2, &Session::fixe("jeton-de-test"), h, k(1), k(2), None, None));
        let base = format!("http://127.0.0.1:{port}");
        let statut = |r: Result<ureq::Response, ureq::Error>| match r {
            Ok(r) => r.status(),
            Err(ureq::Error::Status(c, _)) => c,
            Err(e) => panic!("{e}"),
        };
        // la page s'affiche sans jeton (elle l'obtient ensuite en échangeant le ticket du lien)
        assert_eq!(statut(ureq::get(&format!("{base}/")).call()), 200);
        // API sans jeton ou avec un mauvais jeton : refusée
        assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).call()), 401);
        assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).set("X-Jeton", "faux").call()), 401);
        // DNS rebinding : un autre nom d'hôte est refusé, même avec le bon jeton
        assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).set("Host", "attaquant.example").set("X-Jeton", "jeton-de-test").call()), 421);
        // action depuis une autre origine (CSRF) : refusée
        assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").set("Origin", "https://attaquant.example").send_string("{\"confirmation\":\"GELER\"}")), 403);
        // gel sans la confirmation explicite : refusé
        assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").send_string("{}")), 400);
        assert_eq!(statut(ureq::post(&format!("{base}/api/creer")).set("X-Jeton", "jeton-de-test").send_string("{\"confirmation\":\"oui\"}")), 400);
        // renvoi des petits dépôts sans la confirmation explicite : refusé
        assert_eq!(statut(ureq::post(&format!("{base}/api/depot/renvoyer-petits")).set("X-Jeton", "jeton-de-test").send_string("{}")), 400);
        // montant d'alimentation hors bornes : refusé avant toute transaction
        assert_eq!(statut(ureq::post(&format!("{base}/api/alimenter")).set("X-Jeton", "jeton-de-test").send_string("{\"montant_sompi\":1}")), 400);
        serveur.unblock();
        fil.join().unwrap();
    }

    /// Compte créé puis rouvert depuis la page : verrouillé tant qu'on n'est pas connecté, mot de passe
    /// vérifié, fichiers de clé lisibles par le seul utilisateur, et même clé du propriétaire à la réouverture.
    #[test]
    fn compte_cree_puis_rouvert_depuis_la_page() {
        let dossier = std::env::temp_dir().join(format!("plafond-compte-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let fichiers = fichiers_compte(&dossier.to_string_lossy());
        let statut = |r: Result<ureq::Response, ureq::Error>| match r {
            Ok(r) => r.status(),
            Err(ureq::Error::Status(c, _)) => c,
            Err(e) => panic!("{e}"),
        };
        let mdp = "un mot de passe assez long";
        let mut cles = Vec::new();
        let mut mandat = None;
        for tour in 0..2 {
            let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
            let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
            let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
            let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
            let get = |c: &str| ureq::get(&format!("{base}{c}")).set("X-Jeton", "jeton-de-test").call();
            let post = |c: &str, corps: Value| ureq::post(&format!("{base}{c}")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string());
            let etat: Value = serde_json::from_str(&get("/api/compte/etat").unwrap().into_string().unwrap()).unwrap();
            assert_eq!(etat["existe"], json!(tour == 1), "tour {tour}");
            // tant que le compte est fermé, le reste de l'API est verrouillé, et le jeton reste exigé
            assert_eq!(statut(get("/api/tableau")), 423);
            assert_eq!(statut(ureq::get(&format!("{base}/api/compte/etat")).call()), 401);
            if tour == 0 {
                assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }))), 404, "aucun compte à ouvrir");
                assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": "court", "confirmation": "court" }))), 400);
                assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": "un autre mot de passe" }))), 400);
                assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }))), 200);
            } else {
                assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }))), 409, "jamais d'écrasement");
                assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": "mauvais mot de passe" }))), 403);
                assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }))), 200);
            }
            let (owner, agent, enveloppe) = fil.join().unwrap().unwrap();
            assert_ne!(owner.x_only_public_key(), agent.publique.x_only_public_key());
            assert_eq!(agent.cle.public_key(), agent.publique, "clé de l'agent principal lisible avec le mot de passe");
            cles.push((owner.x_only_public_key(), agent.publique.x_only_public_key()));
            if tour == 1 {
                mandat = Some(agents::nouveau(&fichiers.etat, "Recherche", None, Some(&enveloppe)).unwrap());
            }
        }
        assert_eq!(cles[0], cles[1], "même compte à la réouverture");
        let mandat = mandat.unwrap();
        let cle_mandat = agents::cle_privee(&mandat, None, Some(&cle::Enveloppe::du_proprietaire(&cle::dechiffrer(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap()))).unwrap();
        // mot de passe oublié : la phrase recrée la même clé ; l'ancien fichier est mis de côté, pas effacé
        let phrase = cle::phrase(&cle::ouvrir_tout(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap().1.unwrap()).unwrap();
        let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
        let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
        let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
        let post = |corps: Value| ureq::post(&format!("{base}/api/compte/restaurer")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string());
        let nouveau = "un tout nouveau mot de passe";
        assert_eq!(statut(post(json!({ "phrase": "abandon ".repeat(24), "mot_de_passe": nouveau, "confirmation": nouveau }))), 403, "phrase invalide");
        assert_eq!(statut(post(json!({ "phrase": phrase.as_str(), "mot_de_passe": nouveau, "confirmation": nouveau }))), 200);
        let (owner, agent, enveloppe) = fil.join().unwrap().unwrap();
        assert_eq!((owner.x_only_public_key(), agent.publique.x_only_public_key()), cles[0], "même propriétaire et même agent");
        // les clés d'agent sont chiffrées par la clé du propriétaire, que la phrase recrée : elles restent
        // lisibles sous le NOUVEAU mot de passe (agent principal et mandat pas encore connecté)
        assert_eq!(agent.cle.public_key(), agent.publique, "clé privée de l'agent principal illisible après restauration");
        assert_eq!(agents::cle_privee(&mandat, Some(nouveau), Some(&enveloppe)).unwrap().secret_bytes(), cle_mandat.secret_bytes(), "clé du mandat illisible après restauration");
        assert!(cle::ouvrir_tout(&cle::lire(&fichiers.cle).unwrap(), nouveau).is_ok(), "nouveau mot de passe actif");
        assert!(fs::read_dir(&dossier).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains(".ancien-")), "ancien fichier conservé");
        for f in [&fichiers.cle, &fichiers.agent] {
            let f = std::path::Path::new(f);
            assert!(crate::prive::est_prive(f).unwrap(), "{} : {}", f.display(), crate::prive::droits(f));
        }
        let _ = fs::remove_dir_all(&dossier);
    }

    /// Actions sensibles : mot de passe puis double authentification ; verrouillage après 5 échecs ;
    /// le gel, lui, n'exige aucun mot de passe (il ne peut que rapatrier les fonds au propriétaire).
    #[test]
    fn actions_sensibles_mot_de_passe_double_auth_et_verrouillage() {
        let mdp = "le bon mot de passe";
        let mut c = cle::nouveau_coffret().unwrap();
        let owner = cle::cle_du_coffret(&c).unwrap();
        let chemin = std::env::temp_dir().join(format!("cle-console-{}.json", std::process::id()));
        let ch = chemin.to_str().unwrap();
        let _ = std::fs::remove_file(ch);
        cle::ecrire(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
        let mut g = Garde::neuve();
        assert!(g.ouvrir(None, &owner, &json!({}), true).is_err(), "mode test : rien à exporter");
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), true).ok().unwrap().1.is_some());
        let autre = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[9; 32]).unwrap();
        assert!(g.ouvrir(Some(ch), &autre, &json!({ "mot_de_passe": mdp }), true).is_err(), "fichier d'un autre propriétaire");
        // double authentification active : le code est exigé, et ne sert qu'une fois
        let secret = vec![3u8; 20];
        c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
        cle::remplacer(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
        let mut g = Garde::neuve();
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), true).is_err(), "code manquant");
        let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": code }), true).is_ok());
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": code }), true).is_err(), "rejeu refusé");
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false).is_ok(), "confirmation de sauvegarde : mot de passe seul");
        let mut g = Garde::neuve();
        for _ in 0..5 {
            assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": "mauvais" }), false).is_err());
        }
        assert!(g.verrou.is_some(), "verrouillé après 5 échecs");
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false).is_err(), "même le bon mot de passe attend une minute");
        for f in [ch.to_string(), format!("{ch}.precedent")] {
            let _ = std::fs::remove_file(f);
        }
    }

    /// Console de test avec un vrai fichier de clé (double authentification active ou non).
    /// Renvoie (base, serveur, fil, phrase, secret de double authentification, chemin du fichier).
    #[cfg(test)]
    /// Le dossier d'état par défaut est global au processus et `servir` le lit à son démarrage, où il
    /// chiffre aussitôt les clés d'agent en clair qu'il y trouve avec la clé de SON propriétaire. Les
    /// tests tournent en parallèle : ce verrou empêche une console de test de démarrer sur le dossier
    /// d'un autre test (ou sur le dossier de travail du développeur).
    static VERROU_ETAT: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Console de test sur un dossier d'état vide, à elle seule.
    fn console_avec_cle(nom: &str, double_auth_active: bool) -> (String, std::sync::Arc<tiny_http::Server>, std::thread::JoinHandle<()>, Vec<String>, Vec<u8>, String) {
        let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
        let vide = std::env::temp_dir().join(format!("plafond-etat-vide-{nom}-{}", std::process::id())).join("etat-coffre.json");
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(vide.to_string_lossy().into_owned());
        let console = demarrer_console_avec_cle(nom, double_auth_active);
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        console
    }

    /// Démarre la console et attend sa première réponse : `servir` a alors lu le dossier d'état par
    /// défaut. À appeler en tenant `VERROU_ETAT`.
    fn demarrer_console_avec_cle(nom: &str, double_auth_active: bool) -> (String, std::sync::Arc<tiny_http::Server>, std::thread::JoinHandle<()>, Vec<String>, Vec<u8>, String) {
        use std::sync::Arc;
        let mdp = "le bon mot de passe";
        let mut c = cle::nouveau_coffret().unwrap();
        let owner = cle::cle_du_coffret(&c).unwrap();
        let secret = vec![5u8; 20];
        if double_auth_active {
            c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
        }
        let phrase: Vec<String> = cle::phrase(&c).unwrap().split(' ').map(String::from).collect();
        let chemin = std::env::temp_dir().join(format!("cle-{nom}-{}.json", std::process::id()));
        let ch = chemin.to_str().unwrap().to_string();
        let _ = std::fs::remove_file(&ch);
        cle::ecrire(&ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
        let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = serveur.server_addr().to_ip().unwrap().port();
        let (s2, ch2) = (serveur.clone(), ch.clone());
        let fil = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            servir(&s2, &Session::fixe("jeton-de-test"), rt.handle().clone(), owner, Keypair::from_seckey_slice(secp256k1::SECP256K1, &[2; 32]).unwrap(), Some(ch2), None);
        });
        let base = format!("http://127.0.0.1:{port}");
        let _ = ureq::get(&format!("{base}/")).call();
        (base, serveur, fil, phrase, secret, ch)
    }

    #[cfg(test)]
    fn poster(base: &str, chemin: &str, corps: Value) -> (u16, Value) {
        match ureq::post(&format!("{base}{chemin}")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string()) {
            Ok(r) => (r.status(), r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)),
            Err(ureq::Error::Status(c, r)) => (c, r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)),
            Err(e) => panic!("{e}"),
        }
    }

    /// R65 : avec la double authentification active, le mot de passe seul ne doit pas suffire à
    /// sortir le fichier de clé chiffré (ce fichier + le mot de passe = la phrase et le secret de
    /// double authentification, hors ligne : la double authentification serait contournée).
    #[test]
    fn r65_fichier_de_cle_chiffre_exige_la_double_authentification() {
        let mdp = "le bon mot de passe";
        let (base, serveur, fil, _, secret, ch) = console_avec_cle("r65", true);
        let (statut, corps) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp }));
        assert_eq!(statut, 403, "mot de passe seul : le fichier chiffré ne sort pas ({corps})");
        assert!(corps["fichier"].is_null());
        let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        let (statut, corps) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp, "code": code }));
        assert_eq!(statut, 200, "mot de passe + code : sauvegarde permise ({corps})");
        assert!(corps["fichier"]["chiffre"].is_string());
        // la page demande bien le code pour cette action
        assert!(PAGE.contains("api(\"/api/cle-chiffree\",{mot_de_passe:mdp,code})"), "la page doit envoyer le code");
        serveur.unblock();
        fil.join().unwrap();
        let _ = std::fs::remove_file(ch);
    }

    /// R72 : préparer un kit de connexion, c'est sortir la clé privée d'un agent (kit + code dans la
    /// même réponse). Le lien de session seul ne doit pas y suffire : mot de passe du propriétaire, et
    /// code à 6 chiffres si la double authentification est active, comme pour exporter une clé.
    #[test]
    fn r72_kit_de_connexion_exige_le_mot_de_passe() {
        let mdp = "le bon mot de passe";
        let (base, serveur, fil, _, secret, ch) = console_avec_cle("r72", true);
        for corps in [json!({}), json!({ "mot_de_passe": "un mauvais mot de passe" }), json!({ "mot_de_passe": mdp })] {
            let (statut, rep) = poster(&base, "/api/connecter/preparer", corps);
            assert_eq!(statut, 403, "sans identification complète, pas de kit : {rep}");
            assert!(rep["kit"].is_null() && rep["code"].is_null());
        }
        // identification complète : la garde est passée (l'agent de test n'a simplement rien à remettre)
        let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        let (statut, rep) = poster(&base, "/api/connecter/preparer", json!({ "mot_de_passe": mdp, "code": code }));
        assert_eq!(statut, 409, "{rep}");
        assert!(PAGE.contains("api(\"/api/connecter/preparer\",{agent:etat.agent,mot_de_passe:mdp,code})"), "la page doit demander le mot de passe");
        serveur.unblock();
        fil.join().unwrap();
        let _ = std::fs::remove_file(ch);
    }

    /// Petits dépôts (sous ~0,0105 KAS) : leur renvoi assisté dépense une pièce de la trésorerie,
    /// il est donc protégé comme un envoi : confirmation explicite, mot de passe ET code si la double
    /// authentification est active, et refus clair quand il n'y a pas de coffre à adresse de dépôt.
    /// (Refus sans petit dépôt et refus si la trésorerie ne peut pas payer les frais :
    /// `coffre092::tests::petits_depots_selection_et_controle`, même contrôle que cette route.)
    #[test]
    fn renvoi_des_petits_depots_protege() {
        let mdp = "le bon mot de passe";
        let (base, serveur, fil, _, secret, ch) = console_avec_cle("petits", true);
        let route = "/api/depot/renvoyer-petits";
        let (statut, rep) = poster(&base, route, json!({ "mot_de_passe": mdp }));
        assert_eq!(statut, 400, "sans confirmation : refus ({rep})");
        let (statut, _) = poster(&base, route, json!({ "confirmation": "RENVOYER" }));
        assert_eq!(statut, 400, "la confirmation d'une autre action ne vaut pas");
        let (statut, _) = poster(&base, route, json!({ "confirmation": "RENVOYER_PETITS", "agent": "inconnu", "mot_de_passe": mdp }));
        assert_eq!(statut, 404);
        for corps in [json!({ "confirmation": "RENVOYER_PETITS" }), json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": "un mauvais mot de passe" }), json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": mdp })] {
            let (statut, rep) = poster(&base, route, corps);
            assert_eq!(statut, 403, "sans identification complète, rien ne part : {rep}");
            assert!(rep["transactions"].is_null());
        }
        let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        let (statut, rep) = poster(&base, route, json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": mdp, "code": code }));
        assert_eq!(statut, 409, "identification complète, mais aucun coffre : refus clair ({rep})");
        assert!(rep["erreur"].as_str().unwrap_or("").contains("pas de coffre"), "{rep}");
        assert!(PAGE.contains("api(\"/api/depot/renvoyer-petits\",{agent:etat.agent,confirmation:\"RENVOYER_PETITS\",mot_de_passe:mdp,code})"), "la page doit envoyer confirmation, mot de passe et code");
        serveur.unblock();
        fil.join().unwrap();
        let _ = std::fs::remove_file(ch);
    }

    /// Chaîne complète côté mandataire, par la console réelle (HTTP) : créer un secret, préparer le
    /// kit, l'installer côté agent, confirmer, transmettre de nouveaux secrets. À chaque étape : ni la
    /// clé privée de l'agent, ni la valeur d'un secret, ni le mot de passe, ni le code de connexion
    /// n'apparaissent dans une réponse où ils n'ont rien à faire, ni dans le journal de la console.
    #[test]
    fn chaine_complete_sans_fuite_de_cle_ni_de_secret() {
        let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
        let mdp = "le bon mot de passe";
        let d = std::env::temp_dir().join(format!("console-chaine-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let defaut = d.join("etat-coffre.json").to_string_lossy().into_owned();
        let a = agents::nouveau(&defaut, "Recherche", None, None).unwrap();
        let cle_agent = std::fs::read_to_string(&a.cle).unwrap();
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
        let (base, serveur, fil, _, secret_2fa, ch) = demarrer_console_avec_cle("chaine", true);
        // console lancée avec une clé déjà déverrouillée dans le terminal : dès son démarrage, la clé de
        // l'agent, qui était en clair sur le disque, est chiffrée par la clé du propriétaire
        let garde_par_la_console = std::fs::read_to_string(&a.cle).unwrap();
        assert!(garde_par_la_console.contains(cle::KDF_PROPRIETAIRE) && !garde_par_la_console.contains(cle_agent.trim()), "clé de l'agent restée en clair côté console");
        let code_2fa = |decalage: u64| format!("{:06}", double_auth::code(&secret_2fa, double_auth::maintenant() / 30 + decalage));
        let lire = |chemin: &str| -> (u16, String) {
            match ureq::get(&format!("{base}{chemin}")).set("X-Jeton", "jeton-de-test").call() {
                Ok(r) => (r.status(), r.into_string().unwrap()),
                Err(ureq::Error::Status(c, r)) => (c, r.into_string().unwrap()),
                Err(e) => panic!("{e}"),
            }
        };
        let mut reponses = String::new(); // tout ce que la console a répondu, hors le kit lui-même
        // 1. un secret : écriture seule
        let valeur = "sk-test-VALEUR-SECRETE-0123456789";
        let (statut, r) = poster(&base, "/api/secrets", json!({ "agent": a.id, "nom": "OpenAI", "fournisseur": "openai", "valeur": valeur }));
        assert_eq!(statut, 200, "{r}");
        reponses += &r.to_string();
        let (_, liste) = lire(&format!("/api/secrets?agent={}", a.id));
        assert!(liste.contains("OpenAI") && liste.contains("openai"));
        reponses += &liste;
        // 2. le kit : refusé sans identification, puis remis avec son code
        assert_eq!(poster(&base, "/api/connecter/preparer", json!({ "agent": a.id })).0, 403);
        assert_eq!(poster(&base, "/api/connecter/confirmer", json!({ "agent": a.id, "confirmation": "CONNECTER" })).0, 409, "rien à confirmer sans kit préparé");
        let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": a.id, "mot_de_passe": mdp, "code": code_2fa(0) }));
        assert_eq!(statut, 200, "{r}");
        let code_connexion = r["code"].as_str().unwrap().to_string();
        let kit: connexion::Scelle = serde_json::from_value(r["kit"].clone()).unwrap();
        assert!(!r["kit"].to_string().contains(cle_agent.trim()) && !r["kit"].to_string().contains(&code_connexion), "kit scellé : ni clé ni code en clair");
        // 3. côté agent : installation avec le code ; un mauvais code ne donne rien
        let dossier = d.join("serveur-agent").to_string_lossy().into_owned();
        assert!(connexion::installer_demo(&kit, "AAAAA-AAAAA-AAAAA-AAAAA", &dossier).is_err());
        connexion::installer_demo(&kit, &code_connexion, &dossier).unwrap();
        assert_eq!(connexion::verifier(&dossier).unwrap(), vec![("OpenAI".to_string(), true)]);
        // 4. confirmation : la console efface sa copie de la clé et ne peut plus préparer de kit
        assert!(std::path::Path::new(&a.cle).exists(), "la console garde la clé tant que la remise n'est pas confirmée");
        let (statut, r) = poster(&base, "/api/connecter/confirmer", json!({ "agent": a.id, "confirmation": "CONNECTER" }));
        assert_eq!(statut, 200, "{r}");
        reponses += &r.to_string();
        assert!(!std::path::Path::new(&a.cle).exists(), "copie de la console effacée");
        let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": a.id, "mot_de_passe": mdp, "code": code_2fa(1) }));
        assert_eq!(statut, 409, "agent connecté : plus de kit ({r})");
        reponses += &r.to_string();
        // 5. nouveaux secrets pour l'agent connecté : export signé, accepté par l'agent
        let valeur2 = "sk-test-SECONDE-VALEUR-9876543210";
        assert_eq!(poster(&base, "/api/secrets", json!({ "agent": a.id, "nom": "Stripe", "fournisseur": "stripe", "valeur": valeur2 })).0, 200);
        let (statut, export) = lire(&format!("/api/secrets-chiffres?agent={}", a.id));
        assert_eq!(statut, 200);
        reponses += &export;
        let export: Value = serde_json::from_str(&export).unwrap();
        let fichier = d.join("secrets-export.json");
        std::fs::write(&fichier, export["secrets"].to_string()).unwrap();
        assert_eq!(connexion::maj_secrets(&fichier.to_string_lossy(), &dossier).unwrap(), 2);
        assert_eq!(connexion::verifier(&dossier).unwrap().len(), 2);
        // un agent ne lit pas les secrets d'un autre : même fichier, autre clé
        let autre = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[9; 32]).unwrap();
        assert!(secrets::lire_pour_agent(&format!("{dossier}/agent.key"), &autre, "Stripe").is_err());
        reponses += &lire("/api/evenements").1;
        reponses += &lire("/api/securite").1;
        serveur.unblock();
        fil.join().unwrap();
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        // aucune fuite : réponses, journal de la console, fichiers restés côté console
        let journal_console = std::fs::read_to_string("console-journal.jsonl").unwrap_or_default();
        let mut cote_console = String::new();
        for f in [d.join("agents.json"), d.join("agents").join(format!("{}.secrets.json", a.id)), d.join("evenements.jsonl")] {
            cote_console += &std::fs::read_to_string(f).unwrap_or_default();
        }
        for (quoi, interdit) in [("clé privée de l'agent", cle_agent.trim()), ("valeur du secret", valeur), ("valeur du second secret", valeur2), ("mot de passe", mdp), ("code de connexion", code_connexion.as_str())] {
            assert!(!reponses.contains(interdit), "{quoi} dans une réponse de la console");
            assert!(!journal_console.contains(interdit), "{quoi} dans le journal de la console");
            assert!(!cote_console.contains(interdit), "{quoi} dans un fichier de la console");
        }
        assert!(journal_console.contains(&a.id), "les actions sont bien journalisées");
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_file(ch);
    }

    /// Page web malveillante ouverte dans le navigateur du propriétaire : elle ne connaît pas le jeton
    /// (jamais envoyé au serveur dans une URL, jamais accepté ailleurs que dans l'en-tête X-Jeton), ne
    /// peut pas se faire passer pour la console (Host, Origin), et la console ne lui ouvre aucun accès
    /// entre origines (aucun en-tête CORS, pas d'affichage en cadre).
    #[test]
    fn page_malveillante_sans_prise_sur_la_console() {
        use std::sync::Arc;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = serveur.server_addr().to_ip().unwrap().port();
        let (s2, h) = (serveur.clone(), rt.handle().clone());
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let fil = std::thread::spawn(move || servir(&s2, &Session::fixe("jeton-de-test"), h, k(1), k(2), None, None));
        let base = format!("http://127.0.0.1:{port}");
        let statut = |r: Result<ureq::Response, ureq::Error>| match r {
            Ok(r) => r.status(),
            Err(ureq::Error::Status(c, _)) => c,
            Err(e) => panic!("{e}"),
        };
        let geler = "{\"confirmation\":\"GELER\"}";
        // jeton ailleurs que dans l'en-tête : paramètre d'URL, cookie, Authorization : refusé
        assert_eq!(statut(ureq::get(&format!("{base}/api/securite?jeton=jeton-de-test&X-Jeton=jeton-de-test")).call()), 401);
        assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Cookie", "jeton=jeton-de-test; X-Jeton=jeton-de-test").call()), 401);
        assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Authorization", "Bearer jeton-de-test").call()), 401);
        // jeton presque juste (préfixe, suffixe, casse) : refusé
        for j in ["jeton-de-tes", "jeton-de-testX", "x jeton-de-test", "JETON-DE-TEST", ""] {
            assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("X-Jeton", j).call()), 401, "« {j} »");
        }
        // origines qui ne sont pas la console, même avec le bon jeton : action refusée
        for origine in ["null", "http://attaquant.example", &format!("http://127.0.0.1:{}", port + 1), &format!("https://127.0.0.1:{port}"), &format!("http://127.0.0.1:{port}.attaquant.example"), &format!("http://localhost.attaquant.example:{port}")] {
            assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").set("Origin", origine).send_string(geler)), 403, "origine {origine}");
        }
        // noms d'hôte qui ne sont pas la console (DNS rebinding) : refusés avant tout, page comprise
        for hote in ["attaquant.example", &format!("attaquant.example:{port}"), &format!("127.0.0.1.attaquant.example:{port}"), "127.0.0.1", &format!("[::1]:{port}"), &format!("0.0.0.0:{port}")] {
            assert_eq!(statut(ureq::get(&format!("{base}/")).set("Host", hote).call()), 421, "hôte {hote}");
            assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Host", hote).set("X-Jeton", "jeton-de-test").call()), 421, "hôte {hote}");
        }
        // aucune ouverture entre origines : pas d'en-tête CORS, pré-vérification sans effet, pas de cadre
        let r = ureq::get(&format!("{base}/api/securite")).set("X-Jeton", "jeton-de-test").set("Origin", "http://attaquant.example").call().unwrap();
        assert!(r.headers_names().iter().all(|n| !n.to_ascii_lowercase().starts_with("access-control-")), "aucun en-tête CORS");
        assert_eq!(r.header("X-Frame-Options"), Some("DENY"));
        assert_eq!(r.header("Cache-Control"), Some("no-store"));
        let r = ureq::request("OPTIONS", &format!("{base}/api/geler")).set("Origin", "http://attaquant.example").set("Access-Control-Request-Method", "POST").set("Access-Control-Request-Headers", "x-jeton").call();
        match r {
            Ok(r) => panic!("pré-vérification acceptée : {}", r.status()),
            Err(ureq::Error::Status(c, r)) => {
                assert_eq!(c, 401);
                assert!(r.header("Access-Control-Allow-Origin").is_none() && r.header("Access-Control-Allow-Headers").is_none());
            }
            Err(e) => panic!("{e}"),
        }
        // la page elle-même ne contient pas le jeton et interdit tout chargement extérieur
        let page = ureq::get(&format!("{base}/")).call().unwrap();
        assert!(page.header("Content-Security-Policy").is_some_and(|c| c.contains("default-src 'none'") && c.contains("frame-ancestors 'none'") && c.contains("connect-src 'self'")));
        assert!(!page.into_string().unwrap().contains("jeton-de-test"));
        serveur.unblock();
        fil.join().unwrap();
    }

    /// R73 : le lien remis au navigateur (argument de commande, lisible par les autres utilisateurs
    /// de l'ordinateur : `ps`, /proc) ne porte plus le jeton de session, mais un ticket à usage unique.
    #[test]
    fn r73_lien_remis_au_navigateur_sans_jeton_de_session() {
        let session = Session::nouvelle().unwrap();
        let jeton = session.jeton.lock().unwrap().clone();
        let lien = lien_de_session(PORT, &session).unwrap();
        assert!(!lien.contains(&jeton), "le lien passé en argument de commande contient le jeton de session");
        let ticket = lien.split("#ticket=").nth(1).expect("le lien porte un ticket");
        assert_eq!(ticket.len(), 64, "ticket de 256 bits");
        // le ticket s'échange une fois contre un jeton neuf ; le jeton d'avant l'échange ne vaut plus rien
        let nouveau = session.echanger(ticket).unwrap();
        assert!(nouveau != jeton && !lien.contains(&nouveau));
        assert!(session.jeton_ok(Some(nouveau.clone())) && !session.jeton_ok(Some(jeton)) && !session.jeton_ok(Some(ticket.into())) && !session.jeton_ok(None));
        assert_eq!(session.echanger(ticket), Err(TicketRefuse::DejaServi), "un ticket ne sert qu'une fois");
        assert_eq!(session.echanger(&"0".repeat(64)), Err(TicketRefuse::Inconnu));
        assert_eq!(session.echanger(""), Err(TicketRefuse::Inconnu));
        assert!(session.jeton_ok(Some(nouveau.clone())), "un échange refusé ne ferme pas la session en cours");
        // courte durée : passé deux minutes, le ticket est mort, et le dit
        let t0 = Instant::now();
        let vieux = session.ticket_a(t0).unwrap();
        assert_eq!(session.echanger_a(&vieux, t0 + TICKET_DUREE), Err(TicketRefuse::DejaServi));
        let frais = session.ticket_a(t0).unwrap();
        assert!(session.echanger_a(&frais, t0 + TICKET_DUREE - Duration::from_secs(1)).is_ok());
        // un nouveau lien ferme la session précédente (reprise en main si le lien a été intercepté)
        let suivant = session.echanger(&session.ticket().unwrap()).unwrap();
        assert!(session.jeton_ok(Some(suivant)) && !session.jeton_ok(Some(nouveau)));
        // pas d'accumulation : 8 tickets en attente au plus
        let lot: Vec<String> = (0..10).map(|_| session.ticket().unwrap()).collect();
        assert_eq!(session.echanger(&lot[0]), Err(TicketRefuse::Inconnu));
        assert!(session.echanger(&lot[9]).is_ok());
    }

    /// R73, de bout en bout par HTTP : la page échange le ticket (en-tête, jamais l'URL), une seule fois,
    /// depuis la console seulement ; le ticket n'ouvre rien d'autre ; un second lien ferme la première session.
    #[test]
    fn r73_ticket_a_usage_unique_par_http() {
        use std::sync::Arc;
        let dossier = std::env::temp_dir().join(format!("plafond-r73-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let fichiers = fichiers_compte(&dossier.to_string_lossy());
        let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = serveur.server_addr().to_ip().unwrap().port();
        let session = Arc::new(Session::nouvelle().unwrap());
        let (s2, se2) = (serveur.clone(), session.clone());
        let fil = std::thread::spawn(move || porte(&s2, &se2, &fichiers).map_err(|e| e.to_string()));
        let base = format!("http://127.0.0.1:{port}");
        let lire = |r: Result<ureq::Response, ureq::Error>| match r {
            Ok(r) => (r.status(), serde_json::from_str::<Value>(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null)),
            Err(ureq::Error::Status(c, r)) => (c, serde_json::from_str::<Value>(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null)),
            Err(e) => panic!("{e}"),
        };
        let echange = |ticket: &str| ureq::post(&format!("{base}/api/session")).set("X-Ticket", ticket);
        let etat = |jeton: &str| lire(ureq::get(&format!("{base}/api/compte/etat")).set("X-Jeton", jeton).call()).0;
        let ticket = session.ticket().unwrap();
        // le ticket n'est pas un jeton, et il ne passe ni par l'URL ni depuis une autre page ou un autre hôte
        assert_eq!(etat(&ticket), 401);
        assert_eq!(lire(ureq::post(&format!("{base}/api/session?ticket={ticket}&X-Ticket={ticket}")).call()).0, 401);
        assert_eq!(lire(ureq::get(&format!("{base}/api/session")).set("X-Ticket", &ticket).call()).0, 401);
        assert_eq!(lire(echange(&ticket).set("Origin", "http://attaquant.example").call()).0, 403);
        assert_eq!(lire(echange(&ticket).set("Host", "attaquant.example").call()).0, 421);
        // premier échange : le jeton de session ; il ouvre l'API
        let (c, r) = lire(echange(&ticket).call());
        assert_eq!(c, 200);
        let jeton = r["jeton"].as_str().unwrap().to_string();
        assert_eq!(etat(&jeton), 200);
        // second échange du même lien : refusé, avec un message qui dit quoi faire
        let (c, r) = lire(echange(&ticket).call());
        assert_eq!((c, r["motif"].as_str()), (410, Some("deja_servi")));
        assert!(r["erreur"].as_str().unwrap().contains("Entrée") && r["jeton"].is_null());
        assert_eq!(etat(&jeton), 200);
        let (c, r) = lire(echange(&"f".repeat(64)).call());
        assert_eq!((c, r["motif"].as_str()), (401, Some("inconnu")));
        // nouveau lien : nouvelle session, l'ancienne est fermée
        let (c, r) = lire(echange(&session.ticket().unwrap()).call());
        assert_eq!(c, 200);
        assert_eq!(etat(r["jeton"].as_str().unwrap()), 200);
        assert_eq!(etat(&jeton), 401);
        serveur.unblock();
        assert!(fil.join().unwrap().is_err());
        let _ = fs::remove_dir_all(&dossier);
    }

    /// Clés d'agent côté console : jamais en clair sur le disque quand le compte a un mot de passe,
    /// et chiffrées par la clé du propriétaire (format v2). Agent principal chiffré dès la création du
    /// compte ; clés d'une version précédente (en clair, ou chiffrées par le mot de passe : agent
    /// principal et mandats) migrées à l'ouverture suivante, l'original effacé ; « Connecter l'agent »
    /// remet toujours la bonne clé, avec le mot de passe déjà demandé (R72), sans autre question.
    #[test]
    fn cles_d_agent_chiffrees_sur_le_disque_de_la_console() {
        let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
        let dossier = std::env::temp_dir().join(format!("plafond-cles-agent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        let fichiers = fichiers_compte(&dossier.to_string_lossy());
        let defaut = fichiers.etat.clone();
        let mdp = "un mot de passe assez long";
        let ouvrir = |chemin: &str, corps: Value| {
            let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
            let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
            let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
            let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
            assert_eq!(poster(&base, chemin, corps).0, 200);
            fil.join().unwrap().unwrap()
        };
        let clair = |k: &Keypair| hex::encode(k.secret_bytes());
        let est_v2 = |chemin: &str| {
            let f = fs::read_to_string(chemin).unwrap();
            f.contains(cle::KDF_PROPRIETAIRE) && f.contains(cle::USAGE_AGENT) && !f.contains("argon2id")
        };
        // fichier d'une version précédente : clé d'agent chiffrée par le mot de passe (format v1)
        let ecrire_v1 = |chemin: &str, k: &Keypair, mot: &str| {
            let _ = fs::remove_file(chemin);
            let f = cle::EnveloppeMdp::avec_cout(mot, 19 * 1024, 2, 1).unwrap().chiffrer(k).unwrap();
            crate::prive::ecrire(std::path::Path::new(chemin), serde_json::to_string_pretty(&f).unwrap().as_bytes()).unwrap();
        };
        // 1. création du compte : la clé de l'agent principal est chiffrée d'emblée, en v2
        let (_, principal, enveloppe) = ouvrir("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }));
        let sur_disque = fs::read_to_string(&fichiers.agent).unwrap();
        assert!(!sur_disque.contains(&clair(&principal.cle)), "clé de l'agent principal en clair dans {}", fichiers.agent);
        assert!(est_v2(&fichiers.agent), "clé de l'agent principal chiffrée par la clé du propriétaire");
        // 2. nouveau mandat pendant la session : clé chiffrée sans redemander le mot de passe
        let a = agents::nouveau(&defaut, "Recherche", None, Some(&enveloppe)).unwrap();
        assert!(est_v2(&a.cle) && crate::prive::est_prive(std::path::Path::new(&a.cle)).unwrap());
        let p = agents::Principal::from(principal.cle);
        assert_eq!(agents::publique(&a, &p).unwrap().serialize().to_vec(), hex::decode(a.publique.as_ref().unwrap()).unwrap());
        assert_ne!(agents::cle(&a, &p).unwrap().public_key(), agents::publique(&a, &p).unwrap(), "les opérations du propriétaire n'ouvrent pas la clé");
        // 3. migration : fichiers d'une version précédente. Agent principal et un mandat en clair, un
        //    mandat chiffré par le mot de passe (v1), un autre par un ANCIEN mot de passe (illisible)
        let (ancien_principal, ancien_mandat) = (cle::nouvelle().unwrap(), cle::nouvelle().unwrap());
        fs::remove_file(&fichiers.agent).unwrap();
        fs::write(&fichiers.agent, clair(&ancien_principal)).unwrap();
        let b = agents::nouveau(&defaut, "Veille", None, None).unwrap();
        fs::remove_file(&b.cle).unwrap();
        fs::write(&b.cle, clair(&ancien_mandat)).unwrap();
        let v1 = agents::nouveau(&defaut, "Ancien format", None, None).unwrap();
        let cle_v1 = agents::cle(&v1, &p).unwrap();
        ecrire_v1(&v1.cle, &cle_v1, mdp);
        let perdu = agents::nouveau(&defaut, "Ancien mot de passe", None, None).unwrap();
        ecrire_v1(&perdu.cle, &agents::cle(&perdu, &p).unwrap(), "un mot de passe oublié");
        let fichier_perdu = fs::read_to_string(&perdu.cle).unwrap();
        // une migration interrompue juste avant le remplacement se termine à la lecture suivante
        let c = agents::nouveau(&defaut, "Interrompu", None, None).unwrap();
        let cle_c = agents::cle(&c, &p).unwrap();
        agents::ecrire_cle(std::path::Path::new(&format!("{}.chiffre", c.cle)), &cle_c, Some(&enveloppe)).unwrap();
        drop(enveloppe);
        // tout est migré à l'ouverture du compte (`porte`) : le mot de passe y est connu
        let (_, principal, enveloppe) = ouvrir("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }));
        assert_eq!(clair(&principal.cle), clair(&ancien_principal), "même agent principal après migration");
        assert!(est_v2(&fichiers.agent) && !fs::read_to_string(&fichiers.agent).unwrap().contains(&clair(&ancien_principal)), "clair de l'agent principal effacé");
        for (agent, cle_attendue) in [(&b, &ancien_mandat), (&c, &cle_c), (&v1, &cle_v1)] {
            assert!(est_v2(&agent.cle) && !fs::read_to_string(&agent.cle).unwrap().contains(&clair(cle_attendue)), "clé du mandat {} pas migrée", agent.nom);
            assert_eq!(clair(&agents::cle_privee(agent, None, Some(&enveloppe)).unwrap()), clair(cle_attendue), "clé du mandat {} changée", agent.nom);
            for suffixe in ["chiffre", "essai"] {
                assert!(!std::path::Path::new(&format!("{}.{suffixe}", agent.cle)).exists(), "pas de fichier intermédiaire laissé");
            }
            assert!(crate::prive::est_prive(std::path::Path::new(&agent.cle)).unwrap());
        }
        // le fichier chiffré sous un ancien mot de passe n'est ni migré ni abîmé ; message clair, pas de kit
        assert_eq!(fs::read_to_string(&perdu.cle).unwrap(), fichier_perdu);
        assert!(agents::cle_privee(&perdu, Some(mdp), Some(&enveloppe)).unwrap_err().to_string().contains("ancien format"));
        // agent principal à l'ancien format (v1) : migré à l'ouverture suivante, même clé
        ecrire_v1(&fichiers.agent, &ancien_principal, mdp);
        drop(enveloppe);
        let (_, principal, enveloppe) = ouvrir("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }));
        assert_eq!(clair(&principal.cle), clair(&ancien_principal), "même agent principal après migration v1");
        assert!(est_v2(&fichiers.agent));
        // la console : une clé en clair apparue entre-temps est chiffrée dès son démarrage (`servir`)
        let d = agents::nouveau(&defaut, "Tardif", None, None).unwrap();
        let cle_d = agents::cle(&d, &p).unwrap();
        let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
        let (s2, ch, owner) = (serveur.clone(), fichiers.cle.clone(), cle::dechiffrer(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap());
        let fil = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            servir(&s2, &Session::fixe("jeton-de-test"), rt.handle().clone(), owner, principal, Some(ch), Some(enveloppe));
        });
        assert_eq!(poster(&base, "/api/connecter/preparer", json!({ "agent": b.id })).0, 403, "toujours le mot de passe (R72)");
        assert!(est_v2(&d.cle) && !fs::read_to_string(&d.cle).unwrap().contains(&clair(&cle_d)), "clé en clair non chiffrée au démarrage");
        let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": perdu.id, "mot_de_passe": mdp }));
        assert!(statut != 200 && r["erreur"].as_str().unwrap_or("").contains("ancien format"), "{statut} {r}");
        // le kit porte bien la clé d'origine d'un mandat migré (ici depuis l'ancien format v1)
        let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": v1.id, "mot_de_passe": mdp }));
        assert_eq!(statut, 200, "{r}");
        let kit: connexion::Scelle = serde_json::from_value(r["kit"].clone()).unwrap();
        let installe = dossier.join("serveur-agent").to_string_lossy().into_owned();
        connexion::installer_demo(&kit, r["code"].as_str().unwrap(), &installe).unwrap();
        assert_eq!(fs::read_to_string(format!("{installe}/agent.key")).unwrap().trim(), clair(&cle_v1));
        // aucun fichier de la console ne contient une clé d'agent en clair
        let mut tout = String::new();
        for f in fs::read_dir(&dossier).unwrap().chain(fs::read_dir(dossier.join("agents")).unwrap()).filter_map(|e| e.ok()).filter(|e| e.path().is_file()) {
            tout += &fs::read_to_string(f.path()).unwrap_or_default();
        }
        for k in [&ancien_principal, &ancien_mandat, &cle_c, &cle_v1, &cle_d] {
            assert!(!tout.contains(&clair(k)), "clé d'agent en clair restée sur le disque de la console");
        }
        // un autre propriétaire n'ouvre pas la clé d'un mandat, quel que soit le mot de passe
        let f: cle::Fichier = serde_json::from_str(&fs::read_to_string(&c.cle).unwrap()).unwrap();
        let intrus = cle::Enveloppe::du_proprietaire(&cle::nouvelle().unwrap());
        assert!(cle::ouvrir_cle_agent(&f, Some(mdp), Some(&intrus)).is_err());
        assert!(cle::ouvrir_cle_agent(&f, Some(mdp), None).is_err());
        serveur.unblock();
        fil.join().unwrap();
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let _ = fs::remove_dir_all(&dossier);
    }

    /// R66 : la confirmation de sauvegarde (mot de passe seul) ne doit pas servir d'oracle pour
    /// deviner la phrase mot par mot : trois positions DISTINCTES exigées, échecs comptés.
    #[test]
    fn r66_confirmation_de_sauvegarde_sans_oracle() {
        let mdp = "le bon mot de passe";
        let (base, serveur, fil, phrase, _, ch) = console_avec_cle("r66", true);
        // un seul mot juste, répété trois fois à la même position : refusé (sinon 2048 essais par mot)
        let (statut, _) = poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [0, 0, 0], "mots": [phrase[0], phrase[0], phrase[0]] }));
        assert_eq!(statut, 400, "positions répétées : refus");
        assert!(!lire_compte(Some(&ch)).sauvegarde_faite);
        // les mauvais essais sont comptés : verrouillage après 5 échecs
        let mut statuts = Vec::new();
        for _ in 0..6 {
            statuts.push(poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [0, 1, 2], "mots": ["zoo", "zoo", "zoo"] })).0);
        }
        assert_eq!(statuts.last(), Some(&429), "essais illimités sur les mots de la phrase : {statuts:?}");
        serveur.unblock();
        fil.join().unwrap();
        for f in [ch.clone(), chemin_compte(&ch)] {
            let _ = std::fs::remove_file(f);
        }
    }

    /// R66 (suite) : trois positions distinctes et les bons mots : la sauvegarde est confirmée.
    #[test]
    fn r66_confirmation_de_sauvegarde_legitime() {
        let mdp = "le bon mot de passe";
        let (base, serveur, fil, phrase, _, ch) = console_avec_cle("r66b", false);
        let (statut, corps) = poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [3, 11, 23], "mots": [phrase[3], format!(" {} ", phrase[11].to_uppercase()), phrase[23]] }));
        assert_eq!(statut, 200, "{corps}");
        assert!(lire_compte(Some(&ch)).sauvegarde_faite);
        serveur.unblock();
        fil.join().unwrap();
        for f in [ch.clone(), chemin_compte(&ch)] {
            let _ = std::fs::remove_file(f);
        }
    }

    /// R67 : les échecs de code à 6 chiffres ne doivent pas être remis à zéro par une action au mot
    /// de passe seul (sinon : 4 codes faux, 1 action sans code, 4 codes faux… sans jamais de verrou).
    #[test]
    fn r67_essais_de_code_non_remis_a_zero_par_le_mot_de_passe_seul() {
        let mdp = "le bon mot de passe";
        let mut c = cle::nouveau_coffret().unwrap();
        let owner = cle::cle_du_coffret(&c).unwrap();
        let secret = vec![6u8; 20];
        c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
        let chemin = std::env::temp_dir().join(format!("cle-r67-{}.json", std::process::id()));
        let ch = chemin.to_str().unwrap();
        let _ = std::fs::remove_file(ch);
        cle::ecrire(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
        let p = double_auth::maintenant() / 30;
        let faux = (0..1_000_000u32).find(|n| (p.saturating_sub(2)..=p + 2).all(|q| double_auth::code(&secret, q) != *n)).unwrap();
        let faux = format!("{faux:06}");
        let mut g = Garde::neuve();
        let mut essais_de_code = 0;
        for _ in 0..3 {
            for _ in 0..4 {
                if g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": faux }), true).is_err() && g.verrou.is_none() {
                    essais_de_code += 1;
                }
            }
            let _ = g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false); // action au mot de passe seul
        }
        assert!(g.verrou.is_some(), "12 codes faux sans verrouillage");
        assert!(essais_de_code <= 5, "au plus 5 essais de code avant le verrou, obtenu {essais_de_code}");
        // les verrous successifs s'allongent (essais de code seulement) : 1 min, puis 2 min…
        let premier = g.verrou.unwrap();
        g.verrou = None;
        for _ in 0..5 {
            let _ = g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": faux }), true);
        }
        assert!(g.verrou.is_some_and(|v| v > premier && v.duration_since(Instant::now()) >= Duration::from_secs(100)), "le deuxième verrou dure au moins 2 minutes");
        // un bon code remet les compteurs à zéro
        g.verrou = None;
        let bon = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": bon }), true).is_ok());
        assert_eq!((g.echecs_code, g.verrous_code), (0, 0));
        let _ = std::fs::remove_file(ch);
    }

    #[test]
    fn mandat_finance_par_budget_fois_duree() {
        let v = |j: i64| json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": j });
        // 20 par jour pendant 30 jours : 600 alloués, perte maximale garantie du mandat = 600
        let (r, d) = regles_mandat(&v(30)).unwrap();
        assert_eq!((r.depot, d), (60_000_000_000, Some(30)));
        assert_eq!(regles_json(&r)["perte_max_mandat_sompi"], 60_000_000_000u64);
        // budget hebdomadaire sur 10 jours : 2 semaines entamées
        let mut w = v(10);
        w["periode_daa"] = json!(7 * crate::JOUR_DAA);
        assert_eq!(regles_mandat(&w).unwrap().0.depot, 4_000_000_000);
        // sans durée : une période, comme avant
        assert_eq!(regles_mandat(&v(0)).unwrap(), (crate::Regles::calculer(2_000_000_000, crate::JOUR_DAA, 200_000_000).unwrap(), None));
        assert!(regles_mandat(&v(400)).is_err());
    }

    /// Adresse de retour d'un nouveau mandat : chaque situation a ses contrôles, refaits côté serveur.
    #[test]
    fn adresse_de_retour_selon_la_situation() {
        use kaspa_addresses::{Address, Prefix, Version};
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let adr = |b: u8| Address::new(Prefix::Testnet, Version::PubKey, &k(b).x_only_public_key().0.serialize()).to_string();
        let (tresorerie, a) = (adr(1), adr(11));
        // Ancien appel, sans situation : vide = trésorerie, sinon adresse validée.
        assert_eq!(retour_du_mandat(&json!({}), &tresorerie).unwrap(), None);
        assert_eq!(retour_du_mandat(&json!({ "retour": a }), &tresorerie).unwrap(), Some(a.clone()));
        // Portefeuille : il faut avoir confirmé l'adresse affichée ; une signature fournie doit être juste.
        assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a }), &tresorerie).is_err());
        assert_eq!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a, "retour_verifiee": true }), &tresorerie).unwrap(), Some(a.clone()));
        assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a, "retour_verifiee": true, "retour_signature": "00" }), &tresorerie).is_err());
        assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": "", "retour_verifiee": true }), &tresorerie).is_err());
        assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a.replace("kaspatest:", "kaspa:"), "retour_verifiee": true }), &tresorerie).is_err());
        // Plateforme : double saisie identique et avertissement lu.
        let plateforme = |conf: &str, lu: bool| retour_du_mandat(&json!({ "retour_profil": "plateforme", "retour": a, "retour_confirmation": conf, "retour_avertissement_lu": lu }), &tresorerie);
        assert!(plateforme(&adr(12), true).is_err() && plateforme(&a, false).is_err() && plateforme("", true).is_err());
        assert_eq!(plateforme(&a, true).unwrap(), Some(a.clone()));
        // Je n'ai rien : seule l'adresse vérifiée par la ressaisie des 24 mots est acceptée.
        *RETOUR_CONFIRME.lock().unwrap() = None;
        assert!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).is_err());
        *RETOUR_CONFIRME.lock().unwrap() = Some(adr(12));
        assert!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).is_err(), "une autre adresse que celle vérifiée");
        *RETOUR_CONFIRME.lock().unwrap() = Some(a.clone());
        assert_eq!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).unwrap(), Some(a));
        *RETOUR_CONFIRME.lock().unwrap() = None;
        assert!(retour_du_mandat(&json!({ "retour_profil": "inconnu", "retour": adr(11) }), &tresorerie).is_err());
        // Ordre de l'écran de création : téléphone (recommandé) d'abord, plateforme, puis la
        // création locale présentée comme solution de secours, chacune avec sa raison.
        let pos = |motif: &str| PAGE.find(motif).unwrap_or_else(|| panic!("absent de la page : {motif}"));
        let (a, b, c) = (pos(r#"name="a-profil" value="portefeuille""#), pos(r#"name="a-profil" value="plateforme""#), pos(r#"name="a-profil" value="nouveau""#));
        assert!(a < b && b < c, "ordre des situations : portefeuille, plateforme, nouveau");
        assert_eq!(crate::retour::ORDRE, [crate::retour::Profil::Portefeuille, crate::retour::Profil::Plateforme, crate::retour::Profil::Nouveau]);
        let premier = &PAGE[a..b];
        assert!(premier.contains("Recommandé") && premier.contains("téléphone") && premier.contains("Kaspium") && premier.contains(crate::retour::POURQUOI_TELEPHONE), "le téléphone est recommandé en premier, avec sa raison");
        assert!(PAGE[c..c + 600].contains("Solution de secours") && PAGE[c..c + 600].contains("Moins sûr"), "la création locale est présentée comme un secours");
        assert!(crate::retour::Profil::Portefeuille.titre().starts_with("Recommandé") && crate::retour::Profil::Nouveau.titre().starts_with("Solution de secours"));
        // La phrase de secours n'est jamais écrite : ni la page ni le serveur ne la mettent dans un stockage.
        assert!(!PAGE.contains("localStorage") || !PAGE.contains("rt-phrase\",localStorage"), "la page ne range pas la phrase");
        let source = include_str!("console.rs");
        let generer = &source[source.find("(\"POST\", \"/api/retour/generer\")").unwrap()..source.find("(\"POST\", \"/api/retour/confirmer\")").unwrap()];
        assert!(!generer.contains("fs::") && !generer.contains("enregistrer") && generer.matches("journal(").count() == 1 && !generer[generer.find("journal(").unwrap()..generer.find("json_rep(200").unwrap()].contains("phrase.as"), "la phrase ne va ni sur disque ni au journal");
    }

    /// Création d'un mandat : le capital bloqué est dit, comparé à la trésorerie, et un montant de
    /// départ plus petit (rechargé ensuite) est possible sans toucher au contrat.
    #[test]
    fn capital_bloque_et_montant_de_depart() {
        let v = |j: i64| json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": j });
        // 20 par jour pendant 30 jours : 600 bloqués
        let (r, _, capital) = regles_mandat_capital(&v(30)).unwrap();
        assert_eq!((r.depot, capital), (60_000_000_000, 60_000_000_000));
        // moins au départ : entre une période de budget et le capital de la durée
        let mut w = v(30);
        w["depot_sompi"] = json!(6_000_000_000u64);
        let (r, d, capital) = regles_mandat_capital(&w).unwrap();
        assert_eq!((r.depot, d, capital), (6_000_000_000, Some(30), 60_000_000_000));
        assert_eq!((r.capacite, r.recharge_daa, r.budget), regles_mandat(&v(30)).map(|(r, _)| (r.capacite, r.recharge_daa, r.budget)).unwrap(), "mêmes règles du contrat, seul le montant de départ change");
        w["depot_sompi"] = json!(1_000_000_000u64);
        assert!(regles_mandat_capital(&w).is_err(), "moins d'une période de budget : refusé");
        w["depot_sompi"] = json!(60_000_000_001u64);
        assert!(regles_mandat_capital(&w).is_err(), "plus que le capital de la durée : refusé");
        w["depot_sompi"] = json!("beaucoup");
        assert!(regles_mandat_capital(&w).is_err());
        // la trésorerie suffit-elle ? (marge de frais comprise)
        assert!(capital_tient(60_000_000_000, 60_000_000_000 + MARGE_FRAIS));
        assert!(!capital_tient(60_000_000_000, 60_000_000_000));
        assert!(!capital_tient(60_000_000_000, 10_000_000_000), "1 000/jour × 30 j avec une petite trésorerie : refusé");
        // proposition qui tient : un nombre entier de jours de budget
        assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 10_000_000_000), Some(8_000_000_000));
        assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 100_000_000_000), Some(60_000_000_000), "jamais plus que le capital");
        assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 1_000_000_000), None, "même une période ne tient pas");
        // conseil : peu au départ (trois périodes), jamais plus que ce qui tient, jamais moins que le minimum
        assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 100_000_000_000), Some(6_000_000_000));
        assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 5_000_000_000), Some(4_000_000_000));
        assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 1_000_000_000), None);
        assert!(refus_capital(60_000_000_000, 10_000_000_000, Some(8_000_000_000)).contains("Ajouter"));
    }

    /// Mouvements d'un coffre : une reprise vers l'adresse de retour n'est jamais un achat de
    /// l'agent ; dépôts versés, ajouts et ouverture ont chacun leur nom.
    #[test]
    fn mouvements_classes_par_genre() {
        use crate::coffre::{AchatVu, Apport, EtatCoeur};
        let tx = |b: u8| hex::encode([b; 32]);
        let e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, version: crate::coffre::VERSION.into(), retour: Some("kaspatest:retour".into()), capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: tx(1), sompi: 500, daa: 0 }, Apport { txid: tx(1), sompi: 500, daa: 0 }, Apport { txid: tx(4), sompi: 300, daa: 40 }, Apport { txid: tx(5), sompi: 200, daa: 50 }],
            vues: vec![],
            // ancienne lecture : la reprise 3 avait été notée comme un achat
            achats: vec![AchatVu { txid: tx(2), sompi: 100, daa: 20 }, AchatVu { txid: tx(3), sompi: 250, daa: 30 }],
            retraits: vec![Apport { txid: tx(3), sompi: 250, daa: 30 }],
            versements: vec![tx(5)], ages_remis: vec![] };
        let m = mouvements(&e);
        let genre = |t: &str| m.iter().filter(|x| x["txid"] == t).map(|x| x["genre"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(genre(&tx(2)), ["achat"]);
        assert_eq!(genre(&tx(3)), ["reprise"], "la reprise n'apparaît plus comme un achat");
        assert_eq!(genre(&tx(1)), ["ouverture"], "les pièces de la création forment un seul mouvement");
        assert_eq!(m.iter().find(|x| x["txid"] == tx(1)).unwrap()["montant_sompi"], 1_000);
        assert_eq!(genre(&tx(4)), ["apport"]);
        assert_eq!(genre(&tx(5)), ["depot_verse"]);
        assert_eq!(m.iter().find(|x| x["genre"] == "reprise").unwrap()["destinataire"], "kaspatest:retour");
        assert_eq!(m.iter().filter(|x| x["genre"] == "achat").count(), 1);
        assert!(m.windows(2).all(|w| w[0]["instant_daa"].as_u64() >= w[1]["instant_daa"].as_u64()), "plus récents d'abord");
    }

    /// Fermer est définitif : la fiche dit quand et où tout est revenu, et le coffre ne se rouvre pas.
    #[test]
    fn coffre_ferme_definitivement() {
        let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
        let d = std::env::temp_dir().join(format!("console-ferme-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let defaut = d.join("etat-coffre.json").to_string_lossy().into_owned();
        let a = agents::nouveau(&defaut, "Recherche", None, None).unwrap();
        let ouvert = agents::nouveau(&defaut, "Support", None, None).unwrap();
        assert!(fermeture_json(&a, "kaspatest:tresorerie").is_none(), "jamais ouvert : pas fermé");
        // ancienne fermeture, avant le mémo : l'archive laissée par la fermeture suffit
        let archive = format!("{}.ferme-0123456789ab.json", a.etat.trim_end_matches(".json"));
        std::fs::write(&archive, "{}").unwrap();
        let f = fermeture_json(&a, "kaspatest:tresorerie").unwrap();
        assert!(f["le"].as_u64().unwrap() > 0);
        assert_eq!(f["retour"], "kaspatest:tresorerie");
        // fermeture faite par la console : date, adresse de retour, preuves
        noter_fermeture(&defaut, &a, &format!("{},{}", "ab".repeat(32), "pas-une-transaction"), "kaspatest:tresorerie", false);
        let a = agents::charger(&defaut).into_iter().find(|x| x.id == a.id).unwrap();
        let f = fermeture_json(&a, "kaspatest:tresorerie").unwrap();
        assert_eq!(f["transactions"], json!(["ab".repeat(32)]));
        assert!(f["preuves"][0].as_str().unwrap().contains(&"ab".repeat(32)));
        assert_eq!(f["historique"][0]["genre"], "fermeture");
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
        let (base, serveur, fil, _, _, ch) = demarrer_console_avec_cle("ferme", false);
        let (statut, r) = poster(&base, "/api/creer", json!({ "agent": a.id, "confirmation": "CREER" }));
        assert_eq!((statut, r["motif"].as_str()), (409, Some("ferme")), "un coffre fermé ne se rouvre pas : {r}");
        // l'aperçu des règles dit ce qui sera bloqué dès la création, sans réseau
        let (statut, r) = poster(&base, "/api/regles", json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": 7 }));
        assert_eq!(statut, 200, "{r}");
        assert_eq!((r["capital_duree_sompi"].as_u64(), r["depot_minimum_sompi"].as_u64(), r["capital_alloue_sompi"].as_u64()), (Some(14_000_000_000), Some(2_000_000_000), Some(14_000_000_000)));
        let (statut, r) = poster(&base, "/api/regles", json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": 7, "depot_sompi": 4_000_000_000u64 }));
        assert_eq!((statut, r["capital_alloue_sompi"].as_u64()), (200, Some(4_000_000_000)));
        let _ = ouvert;
        serveur.unblock();
        fil.join().unwrap();
        *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let _ = std::fs::remove_file(ch);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn page_sans_ressource_externe() {
        // aucune ressource tierce : la politique CSP de la console l'interdirait de toute façon
        for motif in ["<script src", "<link ", "http://", "https://fonts", "cdn."] {
            assert!(!PAGE.contains(motif), "ressource externe dans la page : {motif}");
        }
        // choix produit : l'unité du réseau n'apparaît jamais à l'écran (requêtes et devises)
        // seule exception : la liste des cryptos proposées au paiement (Kaspa y figure comme les autres)
        for ligne in PAGE.lines().filter(|l| l.contains("KAS")) {
            assert!(ligne.contains("const CRYPTOS"), "unité du réseau hors de la liste des cryptos : {ligne}");
        }
        assert_eq!(PAGE.matches("KAS").count(), 1);
    }
}

/// Données du tableau de bord, une fois (commande `tableau`, utile en CI et pour le support).
pub async fn tableau_json(owner: &Keypair, agent: &Keypair) -> Res<Value> {
    tableau(owner, agent, None).await
}
