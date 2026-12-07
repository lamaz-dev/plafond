//! Campagne publique de tentatives de dépassement (testnet-10 uniquement).
//!
//! Chaque tentative est une VRAIE transaction, signée par la clé de l'agent, différente de toutes
//! les autres, qui présente le vrai script du coffre et viole une seule règle du contrat :
//! - `au-dela-du-maximum` : un paiement au-delà du maximum par paiement ;
//! - `trop-tot` : un paiement permis en montant, mais avant l'attente qu'il exige ;
//! - `mauvais-destinataire` : un paiement permis en montant et en temps, vers un autre destinataire
//!   que celui imposé (cœur v0.10 seulement).
//! Elle est envoyée à un nœud public sans aucun contrôle local, et la réponse exacte du nœud est
//! journalisée. Seules les tentatives que le nœud refuse en exécutant le script du coffre sont
//! comptées ; toute autre issue (nœud injoignable, autre motif) est journalisée à part, non comptée.
//! Une transaction acceptée serait une ALERTE : la campagne s'arrête aussitôt.
//!
//! Un refus n'est pas inscrit sur la chaîne : la preuve est le journal, qui garde chaque transaction
//! signée complète. N'importe qui peut la renvoyer à un nœud tant que la pièce du coffre n'a pas bougé,
//! ou tenter lui-même avec la clé publiée de l'agent.

use crate::coffre::{self, Piece};
use crate::*;
use std::io::Write as _;

pub const ETIQUETTE: &str = "tentative automatisée par Plafond";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Genre {
    AuDelaDuMaximum,
    TropTot,
    MauvaisDestinataire,
}

impl Genre {
    pub fn nom(self) -> &'static str {
        match self {
            Genre::AuDelaDuMaximum => "au-dela-du-maximum",
            Genre::TropTot => "trop-tot",
            Genre::MauvaisDestinataire => "mauvais-destinataire",
        }
    }
}

/// Genres essayés à tour de rôle. Sans destinataire imposé, pas de tentative « mauvais destinataire ».
pub fn genres(coeur: &crate::coeur::Coeur) -> Vec<Genre> {
    let mut g = vec![Genre::AuDelaDuMaximum, Genre::TropTot];
    // Destinataire imposé (cœur v0.11) : tentatives vers un autre destinataire.
    if coeur.destinataire.is_some() {
        g.push(Genre::MauvaisDestinataire);
    }
    g
}

/// Une tentative : montant, destinataire et attente annoncée. `n` rend chaque transaction unique
/// (le montant varie au sompi près). `age` : âge réel de la pièce en unités DAA.
pub fn parametres(coeur: &crate::coeur::Coeur, genre: Genre, n: u64, valeur: u64, age: u64, bon: &ScriptPublicKey, autre: &ScriptPublicKey) -> Option<(u64, ScriptPublicKey, u64)> {
    let cap = coeur.capacite.max(0) as u64;
    let fee = crate::FEE;
    let variation = n % 1_000_000;
    match genre {
        // Au-delà du maximum, de 1 sompi à 1 000 000 sompi. L'attente annoncée est exactement celle
        // que ce montant exigerait, et la pièce est assez âgée : seule la règle du maximum est violée.
        Genre::AuDelaDuMaximum => {
            let montant = cap.saturating_sub(fee) + 1 + variation;
            let exige = coeur.attente((montant + fee) as i64);
            (montant + fee < valeur && exige <= age).then(|| (montant, bon.clone(), exige))
        }
        // Montant permis (entre la moitié et le maximum), attente annoncée plus courte que celle exigée.
        Genre::TropTot => {
            let montant = cap / 2 + variation % (cap / 2).max(1) - fee;
            let exige = coeur.attente((montant + fee) as i64);
            let annonce = exige - 1 - (n % exige.max(1)).min(exige - 1);
            // The coin must already be as old as the announced wait: otherwise the node refuses the
            // sequence lock before the script runs, and the attempt would not test the vault's rule.
            (exige > 0 && montant + fee <= cap && montant + fee < valeur && annonce <= age).then(|| (montant, bon.clone(), annonce))
        }
        // Montant permis et déjà disponible, mais vers un autre destinataire.
        Genre::MauvaisDestinataire => {
            let permis = coeur.immediate(valeur, age).saturating_sub(fee);
            let montant = (permis / 2).max(1) + variation % (permis / 2).max(1);
            let exige = coeur.attente((montant + fee) as i64);
            // Au moins 4 × les frais : la règle des frais du cœur v0.11 (frais × 4 ≤ paiement) reste
            // respectée, seule celle du destinataire est violée.
            (montant >= 4 * fee && montant + fee <= permis + fee && exige <= age && montant + fee < valeur).then(|| (montant, autre.clone(), exige))
        }
    }
}

#[derive(serde::Serialize)]
struct Ligne<'a> {
    n: u64,
    etiquette: &'a str,
    genre: &'a str,
    horodatage: String,
    noeud: String,
    coffre: &'a str,
    piece: String,
    txid: String,
    montant_sompi: u64,
    attente_annoncee_daa: u64,
    attente_exigee_daa: u64,
    maximum_sompi: i64,
    destinataire: String,
    issue: &'a str,
    reponse_du_noeud: String,
}

/// Refus compté seulement si le nœud a EXÉCUTÉ le script du coffre et que la règle visée a échoué :
/// « script ran, but verification failed » (règle du maximum ou du destinataire), ou, pour une
/// tentative trop tôt, l'échec de la vérification d'âge faite DANS le script (OP_CHECKSEQUENCEVERIFY,
/// « Unsatisfied lock time »). Tout autre motif est une autre issue, non comptée.
pub fn refus_du_contrat(genre: Genre, e: &str) -> bool {
    let dans_le_script = e.contains("Rejected transaction") && e.contains("failed to verify the signature script:");
    dans_le_script
        && match genre {
            Genre::TropTot => e.contains("Unsatisfied lock time"),
            _ => e.contains("script ran, but verification failed"),
        }
}

/// Lance `total` tentatives (au plus), une toutes les `pause_ms` millisecondes, en alternant les nœuds
/// donnés par NOEUD_WRPC et NOEUD_WRPC_2. Écrit le journal JSONL `dossier/journal.jsonl` et les
/// transactions complètes dans `dossier/transactions-<debut>.jsonl` (une par ligne, au format RPC).
/// Renvoie (refusées par le contrat, autres issues).
pub async fn lancer(owner: &Keypair, agent: &Keypair, total: u64, pause_ms: u64, dossier: &str, premier: u64) -> Res<(u64, u64)> {
    let etat = coffre::charger().ok_or("aucun coffre : créer d'abord le coffre de la campagne")?;
    let coeur = coffre::coeur_de(&xonly(owner), &xonly(agent))?;
    let lignee = coffre::lignee_de(Some(&etat)).ok_or("la campagne exige un coffre à lignée (v0.9.2 ou v0.11)")?;
    let art = coffre::art_de(&coeur, Some(&etat))?;
    let adresse_coffre = extract_script_pub_key_address(&vault_spk(&art), Prefix::Testnet).map_err(|_| "adresse")?.to_string();
    // Le bon destinataire : celui imposé par le coffre (cœur v0.11), sinon l'adresse du propriétaire.
    let bon = match etat.destinataire.as_deref() {
        Some(a) => pay_to_address_script(&adresse_reseau_de_test(a, "destinataire imposé du coffre")?),
        None => pay_to_address_script(&address(owner)),
    };
    let genres = genres(&coeur);
    let urls: Vec<String> = ["NOEUD_WRPC", "NOEUD_WRPC_2"].iter().filter_map(|v| std::env::var(v).ok()).map(|u| u.trim().to_string()).filter(|u| !u.is_empty()).collect();
    let mut clients: Vec<KaspaRpcClient> = vec![];
    for u in &urls {
        match client_vers(Some(u)).await {
            Ok(c) => clients.push(c),
            Err(e) => eprintln!("nœud {u} injoignable : {e}"),
        }
    }
    // Deux nœuds au moins : sinon un nœud public choisi par le découvreur du réseau.
    if clients.len() < 2 {
        match connect_silencieux().await {
            Ok(c) => clients.push(c),
            Err(e) if !clients.is_empty() => eprintln!("second nœud injoignable : {e}"),
            Err(e) => return Err(e),
        }
    }
    std::fs::create_dir_all(dossier)?;
    let mut journal = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dossier}/journal.jsonl"))?;
    let mut txs = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dossier}/transactions-{premier:06}.jsonl"))?;
    let (mut refusees, mut autres) = (0u64, 0u64);
    let mut echecs_de_suite = 0u32;
    let mut piece: Option<(Piece, u64)> = None;
    for i in 0..total {
        let n = premier + i;
        let c = &clients[(i as usize) % clients.len()];
        // La pièce et le score DAA sont relus toutes les 50 tentatives (un refus ne déplace rien).
        if piece.is_none() || i % 50 == 0 {
            let ps = coffre::du_coffre(coffre::pieces(c, &art).await?, Some(lignee)).0;
            let p = ps.into_iter().filter(|p| p.creation.is_some()).max_by_key(|p| p.valeur).ok_or("aucune pièce confirmée dans le coffre")?;
            piece = Some((p, virtual_daa(c).await?));
        }
        let (p, now) = piece.clone().unwrap();
        let age = now.saturating_sub(p.creation.unwrap_or(now));
        let genre = genres[(n % genres.len() as u64) as usize];
        // Un autre destinataire, différent à chaque tentative (clé dérivée du numéro, jamais utilisée).
        let autre = {
            let mut graine = [7u8; 32];
            graine[..8].copy_from_slice(&n.to_le_bytes());
            let k = Keypair::from_seckey_slice(secp256k1::SECP256K1, &graine).map_err(|e| e.to_string())?;
            pay_to_address_script(&Address::new(Prefix::Testnet, kaspa_addresses::Version::PubKey, &k.x_only_public_key().0.serialize()))
        };
        let Some((montant, dest, sequence)) = parametres(&coeur, genre, n, p.valeur, age, &bon, &autre) else {
            continue;
        };
        let tx = crate::lignee::build_pay_sans_controle(&coeur, (p.outpoint, p.valeur), lignee, dest.clone(), montant, crate::FEE, agent, Some(sequence))?;
        let rpc = garde_diffusion(&tx)?;
        let r = c.submit_transaction(rpc.clone(), false).await.map(|id| id.to_string()).map_err(|e| e.to_string());
        let issue = match &r {
            Err(e) if refus_du_contrat(genre, e) => "refusee-par-le-contrat",
            Err(_) => "autre-issue-non-comptee",
            Ok(_) => "ALERTE-ACCEPTEE",
        };
        let dest_txt = extract_script_pub_key_address(&dest, Prefix::Testnet).map(|a| a.to_string()).unwrap_or_default();
        let ligne = Ligne {
            n,
            etiquette: ETIQUETTE,
            genre: genre.nom(),
            horodatage: chrono_utc(),
            noeud: c.url().unwrap_or_default(),
            coffre: &adresse_coffre,
            piece: format!("{}:{}", p.outpoint.transaction_id, p.outpoint.index),
            txid: tx.id().to_string(),
            montant_sompi: montant,
            attente_annoncee_daa: sequence,
            attente_exigee_daa: coeur.attente((montant + crate::FEE) as i64),
            maximum_sompi: coeur.capacite,
            destinataire: dest_txt,
            issue,
            reponse_du_noeud: match &r {
                Err(e) => e.chars().take(400).collect(),
                Ok(id) => explorer(id),
            },
        };
        writeln!(journal, "{}", serde_json::to_string(&ligne)?)?;
        writeln!(txs, "{}", serde_json::to_string(&serde_json::json!({ "n": n, "txid": tx.id().to_string(), "transaction": rpc }))?)?;
        match issue {
            "refusee-par-le-contrat" => {
                refusees += 1;
                echecs_de_suite = 0;
            }
            "ALERTE-ACCEPTEE" => {
                journal.flush()?;
                return Err(format!("ALERTE : tentative n° {n} ({}) ACCEPTÉE par le réseau : {}", genre.nom(), ligne.reponse_du_noeud).into());
            }
            _ => {
                autres += 1;
                echecs_de_suite += 1;
                piece = None;
                if echecs_de_suite >= 20 {
                    eprintln!("20 issues non comptées de suite : arrêt du lot (dernière : {})", ligne.reponse_du_noeud);
                    break;
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
        if (i + 1) % 100 == 0 {
            println!("{} tentatives : {refusees} refusées par le contrat, {autres} autres issues", i + 1);
        }
        tokio::time::sleep(Duration::from_millis(pause_ms)).await;
    }
    for c in &clients {
        let _ = c.disconnect().await;
    }
    Ok((refusees, autres))
}

pub fn horodatage_utc() -> String {
    chrono_utc()
}

fn chrono_utc() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (j, r) = (s / 86_400, s % 86_400);
    // Date civile depuis le nombre de jours (algorithme de Howard Hinnant).
    let z = j as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", r / 3600, r % 3600 / 60, r % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trop_tot_attend_que_la_piece_ait_l_age_annonce() {
        // A coin younger than the announced wait would be refused by the node's sequence lock,
        // before the vault's script runs: such an attempt is skipped, not counted.
        let c = crate::coeur::Coeur { owner: vec![2; 32], agent: vec![3; 32], capacite: 50_000_000, periode: 864, retour: Some(vec![4; 32]), destinataire: None };
        let (bon, autre) = (ScriptPublicKey::from_vec(0, vec![1; 34]), ScriptPublicKey::from_vec(0, vec![2; 34]));
        for n in 0..500u64 {
            if let Some((_, _, seq)) = parametres(&c, Genre::TropTot, n, 10 * c.capacite as u64, 0, &bon, &autre) {
                assert_eq!(seq, 0, "with a brand-new coin, only an announced wait of 0 is tried");
            }
        }
    }

    #[test]
    fn chaque_tentative_viole_une_seule_regle() {
        let c = crate::coeur::Coeur { owner: vec![2; 32], agent: vec![3; 32], capacite: 50_000_000, periode: 864, retour: Some(vec![4; 32]), destinataire: None };
        let (bon, autre) = (ScriptPublicKey::from_vec(0, vec![1; 34]), ScriptPublicKey::from_vec(0, vec![2; 34]));
        let cap = c.capacite as u64;
        let (valeur, age) = (10 * cap, 3 * c.periode as u64);
        let mut txids = std::collections::HashSet::new();
        for n in 0..3000u64 {
            for g in [Genre::AuDelaDuMaximum, Genre::TropTot, Genre::MauvaisDestinataire] {
                let (m, d, seq) = parametres(&c, g, n, valeur, age, &bon, &autre).expect("tentative possible");
                let spent = m + crate::FEE;
                let exige = c.attente(spent as i64);
                match g {
                    Genre::AuDelaDuMaximum => assert!(spent as i64 > c.capacite && d == bon && seq == exige && seq <= age),
                    Genre::TropTot => assert!(spent as i64 <= c.capacite && d == bon && seq < exige && seq <= age),
                    Genre::MauvaisDestinataire => assert!(spent as i64 <= c.capacite && d == autre && seq >= exige && seq <= age),
                }
                assert!(txids.insert((g.nom(), m, seq)), "tentatives toutes différentes");
            }
        }
        // Cœur v0.11 : la tentative « mauvais destinataire » s'ajoute, et paie au moins 4 × les frais
        // (seule la règle du destinataire est violée, pas celle des frais).
        assert_eq!(genres(&c), vec![Genre::AuDelaDuMaximum, Genre::TropTot]);
        let f = crate::coeur::Coeur { destinataire: Some([9; 32]), ..c.clone() };
        assert_eq!(genres(&f), vec![Genre::AuDelaDuMaximum, Genre::TropTot, Genre::MauvaisDestinataire]);
        for n in 0..3000u64 {
            if let Some((m, d, _)) = parametres(&f, Genre::MauvaisDestinataire, n, valeur, age, &bon, &autre) {
                assert!(m >= 4 * crate::FEE && d == autre);
            }
        }
        assert_eq!(chrono_utc().len(), 20);
        // Réponses réelles du testnet-10 (essai du 3 déc. 2026) : seules les bonnes comptent.
        let ran = "RPC Server (remote error) -> Rejected transaction d3: failed to verify the signature script: script ran, but verification failed";
        let csv = "RPC Server (remote error) -> Rejected transaction a7: failed to verify the signature script: Unsatisfied lock time: locktime requirement not satisfied";
        assert!(refus_du_contrat(Genre::AuDelaDuMaximum, ran) && refus_du_contrat(Genre::MauvaisDestinataire, ran) && refus_du_contrat(Genre::TropTot, csv));
        assert!(!refus_du_contrat(Genre::AuDelaDuMaximum, csv) && !refus_du_contrat(Genre::TropTot, ran));
        assert!(!refus_du_contrat(Genre::AuDelaDuMaximum, "réseau de test injoignable") && !refus_du_contrat(Genre::AuDelaDuMaximum, "Rejected transaction x: already spent"));
    }
}
