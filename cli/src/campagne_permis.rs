//! Campagne publique de paiements autorisés (testnet-10 uniquement), pendant de la campagne de
//! tentatives de dépassement (`campagne.rs`).
//!
//! Chaque paiement est une VRAIE transaction, signée par la clé de l'agent, qui respecte toutes les
//! règles du contrat : un petit montant (bien sous le maximum par paiement), après l'attente que ce
//! montant exige, vers l'adresse de test du vendeur. Elle est envoyée à un nœud public ; le paiement
//! n'est compté que lorsqu'il est INSCRIT sur la chaîne (la nouvelle pièce du coffre, dans la lignée,
//! est relue confirmée sur le nœud). Contrairement à un refus, un paiement accepté reste sur la chaîne :
//! n'importe qui peut le vérifier avec un nœud, à partir de l'identifiant de transaction du journal.
//!
//! Le rythme est celui que le budget du coffre permet : c'est ce que la campagne montre. Un paiement
//! autorisé refusé par le script du coffre serait une ALERTE (le contrat bloquerait un paiement
//! légitime) : la campagne s'arrête aussitôt.

use crate::coffre::{self, Piece};
use crate::*;
use std::io::Write as _;

pub const ETIQUETTE: &str = "paiement autorisé automatisé par Plafond";

/// Frais par paiement : au-dessus du minimum du testnet (100 sompi par unité de masse transitoire,
/// au plus 3 644 pour ce paiement), comptés dans le budget comme le contrat l'exige.
pub const FRAIS: u64 = 500_000;

/// Montant de base : au-dessus du plancher de masse de stockage (KIP-9, ≈ 0,02 KAS), bien sous le
/// maximum par paiement. Le numéro ajoute 0 à 9 999 sompi : chaque transaction est différente.
pub const MONTANT_BASE: u64 = 2_100_000;

pub fn montant(n: u64) -> u64 {
    MONTANT_BASE + n % 10_000
}

/// Un paiement autorisé : le montant tient dans le maximum par paiement (frais compris), et l'attente
/// annoncée est exactement celle que le contrat exige. `None` si la pièce ne le permet pas encore.
pub fn parametres(coeur: &crate::coeur::Coeur, n: u64, valeur: u64, age: u64) -> Option<(u64, u64)> {
    let m = montant(n);
    let spent = m + FRAIS;
    let exige = coeur.attente(spent as i64);
    (spent as i64 <= coeur.capacite && spent < valeur && exige <= age).then_some((m, exige))
}

#[derive(serde::Serialize)]
struct Ligne<'a> {
    n: u64,
    etiquette: &'a str,
    horodatage: String,
    noeud: String,
    coffre: &'a str,
    piece: String,
    txid: String,
    montant_sompi: u64,
    frais_sompi: u64,
    attente_annoncee_daa: u64,
    attente_exigee_daa: u64,
    maximum_sompi: i64,
    destinataire: &'a str,
    issue: &'a str,
    reponse_du_noeud: String,
}

/// Lance `total` paiements autorisés (au plus) depuis le coffre décrit par le fichier d'état (ETAT).
/// Journal : `dossier/journal.jsonl` ; transactions complètes : `dossier/transactions-<debut>.jsonl`.
/// Renvoie (paiements inscrits sur la chaîne, autres issues).
pub async fn lancer(owner: &Keypair, agent: &Keypair, vendeur: &Address, total: u64, dossier: &str, premier: u64) -> Res<(u64, u64)> {
    let etat = coffre::charger().ok_or("aucun coffre : ouvrir d'abord le coffre de la campagne")?;
    let coeur = coffre::coeur_de(&xonly(owner), &xonly(agent));
    let lignee = coffre::lignee_de(Some(&etat)).ok_or("la campagne exige un coffre à lignée (v0.9.2)")?;
    let art = coffre::art_de(&coeur, Some(&etat))?;
    let adresse_coffre = extract_script_pub_key_address(&vault_spk(&art), Prefix::Testnet).map_err(|_| "adresse")?.to_string();
    let dest = pay_to_address_script(vendeur);
    let dest_txt = vendeur.to_string();
    let c = match std::env::var("NOEUD_WRPC").ok().filter(|u| !u.trim().is_empty()) {
        Some(u) => client_vers(Some(u.trim())).await?,
        None => connect_silencieux().await?,
    };
    std::fs::create_dir_all(dossier)?;
    let mut journal = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dossier}/journal.jsonl"))?;
    let mut txs = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dossier}/transactions-{premier:06}.jsonl"))?;
    let (mut inscrits, mut autres) = (0u64, 0u64);
    let mut echecs_de_suite = 0u32;
    let mut i = 0u64;
    while i < total {
        let n = premier + i;
        // La pièce du coffre, confirmée et dans la lignée ; puis attendre l'âge que le paiement exige.
        let (p, age) = piece_prete(&c, &coeur, &art, lignee, n).await?;
        let Some((m, sequence)) = parametres(&coeur, n, p.valeur, age) else {
            return Err(format!("coffre trop vide pour un paiement de {} TKAS (pièce : {} TKAS)", (montant(n) + FRAIS) as f64 / 1e8, p.valeur as f64 / 1e8).into());
        };
        let tx = crate::lignee::build_pay_sans_controle(&coeur, (p.outpoint, p.valeur), lignee, dest.clone(), m, FRAIS, agent, Some(sequence))?;
        let rpc = garde_diffusion(&tx)?;
        let txid = tx.id().to_string();
        let r = c.submit_transaction(rpc.clone(), false).await.map(|id| id.to_string()).map_err(|e| e.to_string());
        // Accepté par le nœud : compté seulement une fois la nouvelle pièce du coffre relue confirmée.
        let issue = match &r {
            Ok(_) => match inscription(&c, &art, lignee, &txid).await? {
                true => "inscrit-sur-la-chaine",
                false => "accepte-non-inscrit-non-compte",
            },
            Err(e) if e.contains("script ran, but verification failed") || e.contains("Unsatisfied lock time") => "ALERTE-REFUSEE",
            Err(_) => "autre-issue-non-comptee",
        };
        let ligne = Ligne {
            n,
            etiquette: ETIQUETTE,
            horodatage: chrono_utc(),
            noeud: c.url().unwrap_or_default(),
            coffre: &adresse_coffre,
            piece: format!("{}:{}", p.outpoint.transaction_id, p.outpoint.index),
            txid: txid.clone(),
            montant_sompi: m,
            frais_sompi: FRAIS,
            attente_annoncee_daa: sequence,
            attente_exigee_daa: coeur.attente((m + FRAIS) as i64),
            maximum_sompi: coeur.capacite,
            destinataire: &dest_txt,
            issue,
            reponse_du_noeud: match &r {
                Err(e) => e.chars().take(400).collect(),
                Ok(id) => format!("accepted: {id}"),
            },
        };
        writeln!(journal, "{}", serde_json::to_string(&ligne)?)?;
        writeln!(txs, "{}", serde_json::to_string(&serde_json::json!({ "n": n, "txid": txid, "transaction": rpc }))?)?;
        journal.flush()?;
        match issue {
            "inscrit-sur-la-chaine" => {
                inscrits += 1;
                echecs_de_suite = 0;
                i += 1;
            }
            "ALERTE-REFUSEE" => {
                return Err(format!("ALERTE : paiement autorisé n° {n} REFUSÉ par le script du coffre : {}", ligne.reponse_du_noeud).into());
            }
            _ => {
                autres += 1;
                echecs_de_suite += 1;
                i += 1;
                if echecs_de_suite >= 20 {
                    eprintln!("20 issues non comptées de suite : arrêt du lot (dernière : {})", ligne.reponse_du_noeud);
                    break;
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
        if (i + 1) % 100 == 0 {
            println!("{} paiements : {inscrits} inscrits sur la chaîne, {autres} autres issues", i);
        }
    }
    let _ = c.disconnect().await;
    Ok((inscrits, autres))
}

/// Attend une pièce confirmée de la lignée assez âgée pour le paiement n° `n` ; renvoie la pièce et son âge.
async fn piece_prete(c: &KaspaRpcClient, coeur: &crate::coeur::Coeur, art: &SilAbiArtifact, lignee: Hash, n: u64) -> Res<(Piece, u64)> {
    let exige = coeur.attente((montant(n) + FRAIS) as i64);
    for _ in 0..600 {
        let ps = coffre::du_coffre(coffre::pieces(c, art).await?, Some(lignee)).0;
        if let Some(p) = ps.into_iter().filter(|p| p.creation.is_some()).max_by_key(|p| p.valeur) {
            let now = virtual_daa(c).await?;
            let age = now.saturating_sub(p.creation.unwrap_or(now));
            if age >= exige {
                return Ok((p, age));
            }
            tokio::time::sleep(Duration::from_millis(((exige - age) * 100).clamp(200, 30_000))).await;
        } else {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    Err("aucune pièce confirmée du coffre après 5 minutes".into())
}

/// Vrai quand la pièce créée par `txid` (sortie 1, le reste du coffre, dans la lignée) est confirmée.
async fn inscription(c: &KaspaRpcClient, art: &SilAbiArtifact, lignee: Hash, txid: &str) -> Res<bool> {
    for _ in 0..120 {
        let ps = coffre::du_coffre(coffre::pieces(c, art).await?, Some(lignee)).0;
        if ps.iter().any(|p| p.outpoint.transaction_id.to_string() == txid && p.creation.is_some()) {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(false)
}

fn chrono_utc() -> String {
    crate::campagne::horodatage_utc()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coeur::Coeur;

    fn coeur() -> Coeur {
        // Réglages du coffre de la campagne : 0,5 TKAS par paiement, 100 TKAS par heure.
        let r = crate::Regles::calculer(10_000_000_000, 36_000, 50_000_000).unwrap();
        Coeur { owner: vec![1; 32], agent: vec![2; 32], capacite: r.capacite, periode: r.recharge_daa, retour: Some(vec![3; 32]) }
    }

    #[test]
    fn chaque_paiement_respecte_toutes_les_regles() {
        let c = coeur();
        for n in [1u64, 2, 9_999, 10_000, 123_456] {
            let (m, seq) = parametres(&c, n, 37_000_000_000, 10_000).expect("paiement possible");
            let spent = (m + FRAIS) as i64;
            assert!(spent <= c.capacite, "au plus le maximum par paiement");
            assert_eq!(seq, c.attente(spent), "attente annoncée = attente exigée");
            assert!(m >= MONTANT_BASE);
        }
        // Montants différents d'un numéro à l'autre : chaque transaction est unique.
        assert_ne!(montant(1), montant(2));
    }

    #[test]
    fn pas_de_paiement_avant_l_attente_exigee() {
        let c = coeur();
        let exige = c.attente((montant(5) + FRAIS) as i64);
        assert!(exige > 0);
        assert!(parametres(&c, 5, 37_000_000_000, exige - 1).is_none());
        assert!(parametres(&c, 5, 37_000_000_000, exige).is_some());
    }

    #[test]
    fn pas_de_paiement_si_la_piece_ne_suffit_pas() {
        let c = coeur();
        assert!(parametres(&c, 5, montant(5) + FRAIS, 10_000).is_none());
    }
}
