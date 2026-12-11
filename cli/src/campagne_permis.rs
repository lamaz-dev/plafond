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

/// Frais par paiement (0,015 KAS, comme l'agent de démonstration), comptés dans le budget comme le contrat l'exige : largement
/// au-dessus du minimum de relais, pour être inscrit vite même quand le testnet est chargé.
pub const FRAIS: u64 = 1_500_000;

/// Montant de base (0,25 KAS) : bien sous le maximum par paiement, et assez gros pour que la masse de
/// stockage (KIP-9) reste faible (un paiement de 0,02 KAS pèse près de 500 000 g et attend en file).
/// Le numéro ajoute 0 à 9 999 sompi : chaque transaction est différente.
pub const MONTANT_BASE: u64 = 25_000_000;

/// Sous ce solde, le coffre est rechargé avec ce que le vendeur de test a reçu (via l'adresse de dépôt).
pub const SEUIL_RECHARGE: u64 = 4_000_000_000;

/// Smallest amount the test vendor sends back at once. Payments arrive as 0.25 TKAS coins and at most
/// 40 of them are spent per return (compute mass), so the minimum must stay well under 40 x 0.25 TKAS.
pub const RETOUR_MINIMUM: u64 = 500_000_000;

/// Under this vault balance the batch stops cleanly: the vault's change output would become so small
/// that the network refuses the payment for its storage mass (KIP-9).
pub const SOLDE_PLANCHER: u64 = 200_000_000;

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
pub async fn lancer(owner: &Keypair, agent: &Keypair, vendeur_cle: &Keypair, total: u64, dossier: &str, premier: u64) -> Res<(u64, u64)> {
    let vendeur = &address(vendeur_cle);
    let etat = coffre::charger().ok_or("aucun coffre : ouvrir d'abord le coffre de la campagne")?;
    let coeur = coffre::coeur_de(&xonly(owner), &xonly(agent))?;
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
        let (mut p, mut age) = piece_prete(&c, &coeur, &art, lignee, n).await?;
        // Les montants payés reviennent au coffre : le vendeur de test les renvoie à l'adresse de dépôt.
        if p.valeur < SEUIL_RECHARGE {
            match recycler(&c, owner, agent, vendeur_cle).await {
                Ok(0) => {}
                Ok(v) => {
                    println!("recharge : {} TKAS renvoyés au coffre par le vendeur de test", v as f64 / 1e8);
                    (p, age) = piece_prete(&c, &coeur, &art, lignee, n).await?;
                }
                Err(e) => eprintln!("recharge impossible pour l'instant : {e}"),
            }
        }
        if p.valeur < SOLDE_PLANCHER {
            println!("coffre à {} TKAS, sous le plancher de {} TKAS : arrêt propre du lot", p.valeur as f64 / 1e8, SOLDE_PLANCHER as f64 / 1e8);
            break;
        }
        let Some((m, sequence)) = parametres(&coeur, n, p.valeur, age) else {
            return Err(format!("coffre trop vide pour un paiement de {} TKAS (pièce : {} TKAS)", (montant(n) + FRAIS) as f64 / 1e8, p.valeur as f64 / 1e8).into());
        };
        let tx = crate::lignee::build_pay_sans_controle(&coeur, (p.outpoint, p.valeur), lignee, dest.clone(), m, FRAIS, agent, Some(sequence))?;
        let rpc = garde_diffusion(&tx)?;
        let txid = tx.id().to_string();
        let mut r = c.submit_transaction(rpc.clone(), false).await.map(|id| id.to_string()).map_err(|e| e.to_string());
        // Pièce déjà dépensée par un de NOS paiements resté en file (frais trop bas) : remplacement
        // (RBF) par ce paiement, mêmes règles, frais plus élevés par unité de masse.
        if matches!(&r, Err(e) if e.contains("already spent by transaction") && e.contains("in the mempool")) {
            r = c.submit_transaction_replacement(rpc.clone()).await.map(|x| x.transaction_id.to_string()).map_err(|e| e.to_string());
        }
        // Accepté par le nœud : compté seulement une fois la nouvelle pièce du coffre relue confirmée.
        let issue = match &r {
            Ok(_) => match inscription(&c, &art, lignee, &txid).await? {
                true => "inscrit-sur-la-chaine",
                false => "accepte-non-inscrit-non-compte",
            },
            Err(e) if e.contains("script ran, but verification failed") || e.contains("Unsatisfied lock time") => "ALERTE-REFUSEE",
            Err(e) if e.contains("is not greater than the fee rate of the replaced transaction") => "remplacement-refuse-non-compte",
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
            "accepte-non-inscrit-non-compte" | "remplacement-refuse-non-compte" => {
                // Le paiement attend en file (réseau de test lent) : on n'en signe pas d'autre sur la
                // même pièce. Le lot s'arrête ; le suivant reprendra une fois la pièce inscrite.
                autres += 1;
                eprintln!("paiement n° {n} : un paiement précédent attend encore en file ({issue}) : arrêt du lot");
                break;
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
    // Jusqu'à 10 minutes : un paiement accepté peut attendre en file quand le testnet est chargé.
    for _ in 0..1200 {
        let ps = coffre::du_coffre(coffre::pieces(c, art).await?, Some(lignee)).0;
        if ps.iter().any(|p| p.outpoint.transaction_id.to_string() == txid && p.creation.is_some()) {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(false)
}

/// Renvoie au coffre ce que le vendeur de test a reçu : une transaction ordinaire vers l'adresse de
/// dépôt (sas) du coffre, puis le versement sans clé dans le coffre. Renvoie le montant renvoyé.
async fn recycler(c: &KaspaRpcClient, owner: &Keypair, agent: &Keypair, vendeur: &Keypair) -> Res<u64> {
    // Normal path: back through the vault's deposit address. If that address was never published
    // (the creation was confirmed too late for it), the test vendor returns the amounts to the
    // owner, who adds them back to the vault (owner recharge, same lineage).
    let fiche = crate::coffre092::fiche(&xonly(owner), &agent_pk(agent)).and_then(|f| crate::coffre092::verifier_fiche(&f).map(|_| f));
    let par_proprietaire = fiche.is_err();
    let dest = match &fiche {
        Ok(f) => pay_to_address_script(&Address::try_from(f.adresse_depot.as_str())?),
        Err(_) => pay_to_address_script(&address(owner)),
    };
    let mut utxos: Vec<_> = c.get_utxos_by_addresses(vec![address(vendeur)]).await?.into_iter().filter(|u| u.utxo_entry.block_daa_score != u64::MAX).collect();
    utxos.sort_by_key(|u| std::cmp::Reverse(u.utxo_entry.amount));
    utxos.truncate(40);
    let total: u64 = utxos.iter().map(|u| u.utxo_entry.amount).sum();
    // Minimum relay fee is 100 sompi per gram of compute mass (about 1,650 g per signed input).
    let frais = 2_000_000 + 200_000 * utxos.len() as u64;
    if total < RETOUR_MINIMUM + frais {
        return Ok(0);
    }
    let entries: Vec<UtxoEntry> = utxos.iter().map(|u| u.utxo_entry.clone().into()).collect();
    let inputs = utxos.iter().map(|u| TransactionInput::new_with_compute_budget(u.outpoint.clone().into(), vec![], 0, CB_P2PK)).collect();
    let mut tx = Transaction::new(1, inputs, vec![TransactionOutput::new(total - frais, dest)], 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, vendeur);
        tx.inputs[i].signature_script = ScriptBuilder::new().add_data(&s)?.drain();
    }
    tx.finalize();
    let txid = c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string();
    if par_proprietaire {
        let owner_adr = address(owner);
        for _ in 0..300 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let vu = c.get_utxos_by_addresses(vec![owner_adr.clone()]).await?.into_iter().any(|u| u.outpoint.transaction_id.to_string() == txid && u.utxo_entry.block_daa_score != u64::MAX);
            if vu {
                crate::coffre092::ajouter(owner, agent, total - frais).await?;
                return Ok(total - frais);
            }
        }
        return Err("retour du vendeur de test au propriétaire envoyé mais pas encore confirmé".into());
    }
    // Le dépôt doit être confirmé avant d'être versé.
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        if !crate::coffre092::verser_depots(&xonly(owner), &agent_pk(agent)).await?.is_empty() {
            return Ok(total - frais);
        }
    }
    Err("dépôt du vendeur de test envoyé mais pas encore versé dans le coffre".into())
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
        Coeur { owner: vec![1; 32], agent: vec![2; 32], capacite: r.capacite, periode: r.recharge_daa, retour: Some(vec![3; 32]), destinataire: None }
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

    #[test]
    fn le_vendeur_peut_renvoyer_avec_quarante_paiements() {
        // 40 payment coins (the most spent per return) must reach the return minimum plus its fees.
        let frais_max = 2_000_000 + 200_000 * 40;
        assert!(40 * MONTANT_BASE >= RETOUR_MINIMUM + frais_max);
        assert!(SOLDE_PLANCHER < SEUIL_RECHARGE && SOLDE_PLANCHER > MONTANT_BASE + 10_000 + FRAIS);
    }
}
