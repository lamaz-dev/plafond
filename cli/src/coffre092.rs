//! Le coffre à LIGNÉE (cœur v0.9.2, sas v0.2.1) dans l'outil : création, adresse de dépôt, et les
//! trois gestes du propriétaire : AJOUTER, REPRENDRE, FERMER.
//!
//! Ce qui change par rapport au coffre v0.7 (src/coffre.rs, toujours géré) :
//!  - le coffre s'identifie par son adresse ET sa lignée (L1) : seules les pièces qui portent la
//!    lignée comptent dans le solde et le budget ; une pièce envoyée à l'adresse par un tiers est
//!    affichée à part ;
//!  - le nombre de pièces est fixé à la création, pour toujours : « Ajouter » regonfle une pièce
//!    existante, jamais une de plus ;
//!  - l'adresse de dépôt (le sas) n'est JAMAIS une simple chaîne fournie par quelqu'un (S7) : elle
//!    est recalculée à partir des réglages publics du coffre et de sa création, et signée par la clé
//!    du propriétaire ; `verifier_fiche` refait tout le calcul côté payeur ;
//!  - ordre des opérations (L5) : l'adresse de dépôt n'est publiée qu'une fois la création confirmée ;
//!  - « Fermer » éteint la lignée : toutes les pièces ET les dépôts en attente au sas partent à
//!    l'adresse de retour dans la même transaction. Il n'y a pas de réouverture : on crée un autre
//!    coffre, avec une autre adresse de dépôt.
//! Preuve et notes : spec/borne-de-perte-v0.9.md, spec/red-team/coeur-v0.9.2-2026-11-28.md.

use kaspa_consensus_core::hashing::covenant_id::covenant_id;
use secp256k1::{Message, XOnlyPublicKey, schnorr::Signature};

use crate::coeur::{Coeur, Publics};
use crate::coffre::{self, Apport, EtatCoeur, Genese, MARGE, Piece, VERSION_V011, VERSION_V092};
use crate::lignee::{self, Sas};
use crate::*;

/// Marge appliquée au minimum de relais mesuré (masse::frais_relais) pour les transactions signées.
fn frais_pour(tx: &Transaction) -> u64 {
    masse::frais_relais(tx) * 3 / 2
}

/// Plus petite pièce de lignée que l'outil accepte de laisser dans un coffre : en dessous, elle ne
/// pourrait plus payer (masse de stockage, KIP-9 : une pièce à lignée pèse deux unités).
pub fn plancher() -> u64 {
    masse::survival_floor(FEE)
}

/// Le nombre RÉEL de pièces du coffre : celui de sa création, que l'identifiant de lignée engage
/// (`sas_de` refuse si la lignée enregistrée ne se recalcule pas avec ces pièces). C'est ce nombre,
/// et non celui demandé dans les règles, qui multiplie la borne.
pub fn k_reel(coeur: &Coeur, e: &EtatCoeur) -> Res<usize> {
    sas_de(coeur, e)?;
    Ok(e.genese.as_ref().map(|g| g.valeurs.len()).unwrap_or(0))
}

/// Alerte si le coffre n'a pas le nombre de pièces que les règles annoncent (création sur-allouée,
/// fichier de règles modifié) : l'interface doit alors afficher le nombre réel et ses conséquences.
pub fn ecart_pieces(demande: i64, reel: usize, capacite: i64) -> Option<String> {
    (reel as i64 != demande.max(1)).then(|| {
        format!(
            "ATTENTION : ce coffre a {reel} pièce(s) sur le réseau, pas {} comme l'indiquent ses règles. Les chiffres ci-dessous utilisent le nombre réel : au pire {} KAS d'un coup.",
            demande.max(1),
            (capacite as i128 * reel as i128) as f64 / 1e8
        )
    })
}

/// FICHIER D'ÉTAT PERDU. Le coffre se reconstruit depuis sa fiche de dépôt (publique : le
/// propriétaire peut en garder des copies partout). La fiche est vérifiée comme le ferait un tiers,
/// et doit être celle de CES clés. `retour` : l'adresse de retour du coffre, si ce n'est pas
/// l'adresse du propriétaire ; elle doit correspondre à l'empreinte inscrite dans le coffre.
pub fn reconstruire(f: &Fiche, owner_pk: &[u8], agent_pk: &[u8], retour: Option<&str>) -> Res<EtatCoeur> {
    verifier_fiche(f)?;
    if f.coffre.owner != hex::encode(owner_pk) || f.coffre.agent != hex::encode(agent_pk) {
        return Err("cette fiche n'est pas celle d'un coffre de ces clés (propriétaire ou agent différent)".into());
    }
    let coeur = f.coffre.coeur()?;
    let retour_adr = match retour {
        Some(a) => coffre::valider_retour(a)?,
        None => Address::new(Prefix::Testnet, Version::PubKey, owner_pk),
    };
    if coeur.retour.as_deref() != Some(coffre::empreinte_retour(&retour_adr).as_slice()) {
        return Err("l'adresse de retour donnée n'est pas celle inscrite dans ce coffre : indiquez la bonne (le coffre ne peut renvoyer l'argent qu'à elle)".into());
    }
    Ok(EtatCoeur {
        version: VERSION_V092.into(),
        retour: retour.map(|_| retour_adr.to_string()),
        capacite: coeur.capacite,
        periode: coeur.periode,
        agent: f.coffre.agent.clone(),
        cree_daa: 0,
        // Les apports ne se retrouvent pas : la courbe affichée repart des valeurs de la création.
        apports: f.genese.valeurs.iter().map(|v| Apport { txid: f.genese.txid.clone(), sompi: *v, daa: 0 }).collect(),
        vues: vec![],
        achats: vec![],
        lignee: Some(f.lignee.clone()),
        genese: Some(f.genese.clone()),
        sas_max_frais: Some(f.max_frais_sompi),
        attestation: Some(f.attestation.clone()),
        retraits: vec![],
        versements: vec![], ages_remis: vec![],
        destinataire: f.coffre.destinataire.clone(),
    })
}

/// Explication affichée quand le propriétaire choisit plusieurs pièces (décision du 28 nov. 2026 :
/// une pièce par défaut).
pub fn avertissement_pieces(r: &Regles) -> String {
    let k = r.pieces.max(1);
    if k == 1 {
        return "Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.".into();
    }
    format!(
        "{k} pièces : {k} achats possibles d'affilée. La borne de perte est multipliée par {k} : au pire {} KAS d'un coup au lieu de {} (chaque pièce a son propre rythme). \
         Pour garder la même perte immédiate, divisez le plafond par achat par {k}. Ce nombre est définitif : pour le changer, il faut fermer le coffre et en créer un autre.",
        (r.capacite * k) as f64 / 1e8,
        r.capacite as f64 / 1e8
    )
}

fn hash32(hexa: &str) -> Res<Hash> {
    Ok(Hash::from_bytes(<[u8; 32]>::try_from(hex::decode(hexa)?.as_slice()).map_err(|_| "32 octets attendus")?))
}

/// Identifiant de lignée RECALCULÉ à partir de la création : le même calcul que le réseau (KIP-20).
/// Il engage la pièce dépensée, et l'indice, la valeur et le script de chaque pièce créée : toutes
/// au script du coffre, sorties 0..k.
pub fn lignee_recalculee(coeur: &Coeur, g: &Genese) -> Res<Hash> {
    lignee_de_script(&vault_spk(&coeur.artifact_lignee()?), g)
}

/// Red team v0.11, O1. Un coffre à destinataire imposé créé en cœur v0.10 (essai du 3 déc. 2026,
/// retiré) a le même fichier d'état qu'un coffre v0.11 (`VERSION_V092` et `destinataire`) : sans ce
/// contrôle, l'outil le relirait en v0.11, regarderait une autre adresse (vide) et le dirait vide.
/// Vrai si la lignée enregistrée est celle que la création enregistrée donne au script v0.10.
pub fn est_coffre_v010(coeur: &Coeur, e: &EtatCoeur) -> bool {
    let (Some(d), Some(x), Some(g)) = (coeur.destinataire, coffre::lignee_de(Some(e)), e.genese.as_ref()) else { return false };
    coeur.artifact_v010(Some(d)).ok().and_then(|art| lignee_de_script(&vault_spk(&art), g).ok()) == Some(x)
}

/// Lignée que la création `g` donne à des pièces de script `m`.
fn lignee_de_script(m: &ScriptPublicKey, g: &Genese) -> Res<Hash> {
    if g.valeurs.is_empty() || g.valeurs.len() > lignee::PIECES_MAX {
        return Err("création invalide : de 1 à 4 pièces".into());
    }
    let m = m.clone();
    let sorties: Vec<TransactionOutput> = g.valeurs.iter().map(|v| TransactionOutput::new(*v, m.clone())).collect();
    let entree = TransactionOutpoint::new(TransactionId::from_bytes(*hash32(&g.entree_txid)?.as_bytes().first_chunk::<32>().expect("32 octets")), g.entree_index);
    Ok(covenant_id(entree, sorties.iter().enumerate().map(|(i, o)| (i as u32, o))))
}

/// Le sas d'un coffre, recalculé : jamais lu dans un fichier ni reçu d'un tiers. Refuse si la lignée
/// enregistrée n'est pas celle que donne la création enregistrée.
pub fn sas_de(coeur: &Coeur, e: &EtatCoeur) -> Res<Sas> {
    let x = coffre::lignee_de(Some(e)).ok_or("ce coffre n'a pas de lignée (coffre v0.7) : pas d'adresse de dépôt")?;
    let g = e.genese.as_ref().ok_or("création du coffre inconnue : adresse de dépôt non vérifiable")?;
    if lignee_recalculee(coeur, g)? != x {
        return Err("la lignée enregistrée ne correspond pas à la création du coffre : fichier d'état modifié ?".into());
    }
    Sas::pour(coeur, x, e.sas_max_frais.unwrap_or(lignee::FRAIS_MAX_DEFAUT))
}

/// Adresse de dépôt (sas) du coffre courant (`avec_coffre`), recalculée depuis son état : c'est là que le
/// coffre principal verse pour alimenter un agent (architecture à deux étages).
pub fn adresse_depot_courante(owner_pk: &[u8], agent_pk: &[u8]) -> Res<(Address, u64)> {
    let e = coffre::charger().ok_or("aucun coffre pour cet agent : créez-le d'abord")?;
    let coeur = coffre::coeur_de(owner_pk, agent_pk)?;
    let sas = sas_de(&coeur, &e)?;
    Ok((adresse_de(&vault_spk(&sas.artifact()?))?, Sas::depot_minimal(&coeur, lignee::FRAIS_RECHARGE)))
}

fn adresse_de(spk: &ScriptPublicKey) -> Res<Address> {
    Ok(extract_script_pub_key_address(spk, Prefix::Testnet).map_err(|_| "adresse invalide")?)
}

/// Ce que le propriétaire signe : « pour le coffre à cette adresse et de cette lignée, l'adresse de
/// dépôt est celle-ci ». Étiquette de domaine : la signature ne peut servir à rien d'autre.
pub(crate) fn message_depot(coffre: &Address, lignee: &Hash, depot: &Address) -> Message {
    let h = blake2b_simd::Params::new()
        .hash_length(32)
        .personal(b"PlafondDepotV1")
        .to_state()
        .update(coffre.to_string().as_bytes())
        .update(b"|")
        .update(lignee.to_string().as_bytes())
        .update(b"|")
        .update(depot.to_string().as_bytes())
        .finalize();
    Message::from_digest(*h.as_bytes().first_chunk::<32>().expect("32 octets"))
}

pub fn attester(owner: &Keypair, coffre: &Address, lignee: &Hash, depot: &Address) -> String {
    hex::encode(owner.sign_schnorr(message_depot(coffre, lignee, depot)).as_ref())
}

pub fn attestation_valide(owner_pk: &[u8], coffre: &Address, lignee: &Hash, depot: &Address, signature: &str) -> bool {
    let (Ok(pk), Ok(sig)) = (XOnlyPublicKey::from_slice(owner_pk), hex::decode(signature).map_err(|_| ()).and_then(|s| Signature::from_slice(&s).map_err(|_| ()))) else {
        return false;
    };
    secp256k1::SECP256K1.verify_schnorr(&sig, &message_depot(coffre, lignee, depot), &pk).is_ok()
}

/// Fiche de dépôt : tout ce qu'un payeur (ou un service d'achat) doit recevoir pour envoyer de
/// l'argent au coffre SANS faire confiance à celui qui lui transmet la fiche. Rien de secret.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Fiche {
    pub version: String,
    pub coffre: Publics,
    pub genese: Genese,
    pub lignee: String,
    pub adresse_coffre: String,
    pub adresse_depot: String,
    pub max_frais_sompi: i64,
    /// S6 : en dessous, le dépôt n'est pas versé automatiquement (il attend le propriétaire).
    pub depot_minimal_sompi: u64,
    /// Signature de la clé du propriétaire (`coffre.owner`) sur (adresse du coffre, lignée, adresse de dépôt).
    pub attestation: String,
}

/// La fiche de dépôt du coffre en cours. Erreur tant que la création n'est pas confirmée (L5).
pub fn fiche(owner_pk: &[u8], agent_pk: &[u8]) -> Res<Fiche> {
    let e = coffre::charger().ok_or("aucun coffre")?;
    let coeur = coffre::coeur_de(owner_pk, agent_pk)?;
    let sas = sas_de(&coeur, &e)?;
    let attestation = e.attestation.clone().ok_or("adresse de dépôt pas encore publiée : la création du coffre doit d'abord être confirmée par le réseau")?;
    let f = Fiche {
        version: if e.destinataire.is_some() { VERSION_V011 } else { VERSION_V092 }.into(),
        coffre: Publics { destinataire: e.destinataire.clone(), ..coeur.publics() },
        genese: e.genese.clone().expect("vérifié par sas_de"),
        lignee: e.lignee.clone().expect("vérifié par sas_de"),
        adresse_coffre: adresse_de(&vault_spk(&coeur.artifact_lignee()?))?.to_string(),
        adresse_depot: adresse_de(&vault_spk(&sas.artifact()?))?.to_string(),
        max_frais_sompi: sas.max_frais,
        depot_minimal_sompi: Sas::depot_minimal(&coeur, lignee::FRAIS_RECHARGE),
        attestation,
    };
    verifier_fiche(&f)?;
    Ok(f)
}

/// CÔTÉ PAYEUR (S7). Refait tout le calcul à partir des réglages publics : script du coffre, lignée
/// (depuis la création), script du sas ; compare avec les adresses annoncées ; vérifie la signature
/// du propriétaire. Une adresse de dépôt qui ne sort pas de ce calcul est refusée, d'où qu'elle vienne.
/// Renvoie le sas vérifié. Ce contrôle est hors ligne ; `fiche_en_ligne` y ajoute la lecture du nœud.
pub fn verifier_fiche(f: &Fiche) -> Res<Sas> {
    // v0.9.2 : coffre libre ; v0.11 : destinataire imposé, inscrit dans la fiche. Jamais l'un sans l'autre.
    match (f.version.as_str(), f.coffre.destinataire.is_some()) {
        (VERSION_V092, false) | (VERSION_V011, true) => {}
        (VERSION_V092, true) | (VERSION_V011, false) => return Err("REFUSÉ : version du coffre et destinataire imposé incohérents".into()),
        _ => return Err(format!("version de coffre inconnue : {}", f.version).into()),
    }
    let coeur = f.coffre.coeur()?;
    let x = hash32(&f.lignee)?;
    if lignee_recalculee(&coeur, &f.genese)? != x {
        return Err("REFUSÉ : la lignée annoncée n'est pas celle de la création annoncée".into());
    }
    let coffre_adr = adresse_de(&vault_spk(&coeur.artifact_lignee()?))?;
    if coffre_adr.to_string() != f.adresse_coffre {
        return Err("REFUSÉ : l'adresse du coffre ne correspond pas à ses réglages".into());
    }
    let sas = Sas::pour(&coeur, x, f.max_frais_sompi)?;
    let depot_adr = adresse_de(&vault_spk(&sas.artifact()?))?;
    if depot_adr.to_string() != f.adresse_depot {
        return Err(format!("REFUSÉ : l'adresse de dépôt annoncée n'est pas celle de ce coffre (attendue : {depot_adr})").into());
    }
    if !attestation_valide(&coeur.owner, &coffre_adr, &x, &depot_adr, &f.attestation) {
        return Err("REFUSÉ : l'adresse de dépôt n'est pas signée par la clé du propriétaire du coffre".into());
    }
    if f.depot_minimal_sompi < Sas::depot_minimal(&coeur, 0) {
        return Err("REFUSÉ : dépôt minimal annoncé inférieur à ce que le contrat exige".into());
    }
    Ok(sas)
}

/// Contrôle en ligne d'une fiche : le coffre existe-t-il vraiment, avec cette lignée ?
pub async fn fiche_en_ligne(c: &KaspaRpcClient, f: &Fiche) -> Res<String> {
    verifier_fiche(f)?;
    let coeur = f.coffre.coeur()?;
    let x = hash32(&f.lignee)?;
    let (du_coffre, _) = coffre::du_coffre(coffre::pieces(c, &coeur.artifact_lignee()?).await?, Some(x));
    if du_coffre.is_empty() {
        return Err("REFUSÉ : aucune pièce de cette lignée à l'adresse du coffre (coffre fermé, ou jamais créé) : un dépôt ne serait pas versé".into());
    }
    Ok(format!("{} pièce(s) de la lignée à l'adresse du coffre, {} KAS", du_coffre.len(), du_coffre.iter().map(|p| p.valeur).sum::<u64>() as f64 / 1e8))
}

/// Dépôts présents au sas : (pièce, valeur, confirmé).
pub async fn depots(c: &KaspaRpcClient, sas: &Sas) -> Res<Vec<(TransactionOutpoint, u64, bool)>> {
    let spk = vault_spk(&sas.artifact()?);
    Ok(c.get_utxos_by_addresses(vec![adresse_de(&spk)?])
        .await?
        .into_iter()
        .filter(|u| u.utxo_entry.script_public_key == spk)
        .map(|u| (u.outpoint.into(), u.utxo_entry.amount, u.utxo_entry.block_daa_score != u64::MAX))
        .collect())
}

async fn attendre_piece(c: &KaspaRpcClient, art: &SilAbiArtifact, txid: &str, secondes: u64) -> Res<Option<Piece>> {
    for _ in 0..secondes * 2 {
        if let Some(p) = coffre::pieces(c, art).await?.into_iter().find(|p| p.creation.is_some() && p.outpoint.transaction_id.to_string() == txid) {
            return Ok(Some(p));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(None)
}

/// CRÉATION par genèse. Ordre des opérations (L5) : (1) la création est diffusée ; (2) on attend que
/// le réseau l'ait inscrite et que les pièces relues portent bien la lignée ; (3) alors seulement
/// l'adresse de dépôt est calculée, signée par le propriétaire et affichée.
pub async fn creer(owner: &Keypair, agent: &Keypair, retour: Option<&str>) -> Res<String> {
    let r = regles();
    let k = r.pieces.clamp(1, PIECES_MAX);
    let retour_adr = match retour {
        Some(a) => coffre::valider_retour(a)?,
        None => address(owner),
    };
    // Destinataire imposé (cœur v0.11) : l'agent ne pourra payer que cette adresse, à vie.
    let dest_adr = coffre::destinataire_demande().map(|a| coffre::valider_destinataire(&a)).transpose()?;
    if let Some(d) = &dest_adr {
        coffre::controler_destinataire(d, &retour_adr, &agent_pk(agent))?;
    }
    let destinataire = dest_adr.as_ref().map(|d| crate::sequestre::spk_hash(&pay_to_address_script(d)));
    let coeur = Coeur { owner: xonly(owner), agent: agent_pk(agent), capacite: r.capacite, periode: r.recharge_daa, retour: Some(coffre::empreinte_retour(&retour_adr)), destinataire };
    let art = coeur.artifact_lignee()?;
    let valeurs = coffre::decouper(r.depot, k);
    if valeurs.iter().any(|v| *v < plancher()) {
        return Err(format!("dépôt trop petit pour {k} pièce(s) : chaque pièce doit valoir au moins {} KAS", plancher() as f64 / 1e8).into());
    }
    let c = connect().await?;
    let daa = virtual_daa(&c).await?;
    // Repère pour relire la création plus tard, depuis n'importe quel nœud : la tête du réseau AVANT l'envoi.
    let repere = noeud::tete(&c).await.ok();
    let (entries, inputs, total) = coffre::financer(&c, owner, r.depot).await?;
    let fonds: Vec<(TransactionOutpoint, UtxoEntry)> = inputs.iter().map(|i| i.previous_outpoint).zip(entries.iter().cloned()).collect();
    let rendu = total - r.depot - FEE * fonds.len() as u64;
    let (tx, x) = lignee::build_genese(&coeur, &fonds, &valeurs, (rendu > 0).then(|| (rendu, pay_to_address_script(&address(owner)))), owner)?;
    let txid = c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string();
    let mut e = EtatCoeur {
        version: VERSION_V092.into(),
        retour: retour.map(|_| retour_adr.to_string()),
        capacite: coeur.capacite,
        periode: coeur.periode,
        agent: hex::encode(&coeur.agent),
        cree_daa: daa,
        apports: valeurs.iter().map(|sompi| Apport { txid: txid.clone(), sompi: *sompi, daa }).collect(),
        vues: vec![],
        achats: vec![],
        lignee: Some(x.to_string()),
        genese: Some(Genese { txid: txid.clone(), entree_txid: fonds[0].0.transaction_id.to_string(), entree_index: fonds[0].0.index, valeurs: valeurs.clone(), repere }),
        sas_max_frais: Some(lignee::FRAIS_MAX_DEFAUT),
        attestation: None,
        retraits: vec![], versements: vec![], ages_remis: vec![],
        destinataire: dest_adr.as_ref().map(|d| d.to_string()),
    };
    coffre::enregistrer(&e)?;
    println!("Coffre créé (cœur {}, à lignée) : {} TKAS en {k} pièce(s) à l'adresse {}", if dest_adr.is_some() { "v0.11" } else { "v0.9.2" }, r.depot as f64 / 1e8, coffre::adresse(&art)?);
    if let Some(d) = &dest_adr {
        println!("Destinataire imposé par le réseau (seul bénéficiaire possible de l'agent) : {d}");
    }
    println!("{}", avertissement_pieces(&r));
    println!("Lignée du coffre : {x}");
    println!("Adresse de retour (reprise, fermeture) : {retour_adr}");
    println!("Transaction : {}", explorer(&txid));
    // (2) et (3) : l'adresse de dépôt n'existe pour personne tant que la création n'est pas inscrite.
    match publier_depot(&c, owner, &coeur, &mut e).await {
        Ok(adr) => println!("Adresse de dépôt (sas), signée par le propriétaire : {adr}\n  dépôt minimal versé automatiquement : {} TKAS", Sas::depot_minimal(&coeur, lignee::FRAIS_RECHARGE) as f64 / 1e8),
        Err(err) => println!("Adresse de dépôt pas encore publiée ({err}) : relancer la commande `sas` dans quelques secondes."),
    }
    liberer(&c).await?;
    Ok(txid)
}

/// Étapes (2) et (3) de la création : vérifie sur le nœud que les pièces de la création portent la
/// lignée attendue, puis signe et enregistre l'adresse de dépôt. Sans effet si c'est déjà fait.
pub async fn publier_depot(c: &KaspaRpcClient, owner: &Keypair, coeur: &Coeur, e: &mut EtatCoeur) -> Res<String> {
    let sas = sas_de(coeur, e)?;
    let x = sas.id();
    let art = coeur.artifact_lignee()?;
    let depot_adr = adresse_de(&vault_spk(&sas.artifact()?))?;
    if e.attestation.is_some() {
        return Ok(depot_adr.to_string());
    }
    let g = e.genese.clone().expect("vérifié par sas_de");
    let Some(_) = attendre_piece(c, &art, &g.txid, 60).await? else {
        return Err("création pas encore confirmée par le réseau".into());
    };
    let inscrites: Vec<Piece> = coffre::pieces(c, &art).await?.into_iter().filter(|p| p.outpoint.transaction_id.to_string() == g.txid).collect();
    if inscrites.len() != g.valeurs.len() || inscrites.iter().any(|p| p.lignee != Some(x)) {
        return Err("les pièces inscrites ne portent pas la lignée attendue : adresse de dépôt NON publiée".into());
    }
    e.attestation = Some(attester(owner, &coffre::adresse(&art)?, &x, &depot_adr));
    coffre::enregistrer(e)?;
    Ok(depot_adr.to_string())
}

/// AJOUTER : l'apport regonfle une pièce existante de la lignée (la plus jeune). Jamais une pièce de
/// plus : le contrat l'interdit, même au propriétaire.
pub async fn ajouter(owner: &Keypair, agent: &Keypair, montant: u64) -> Res<String> {
    let mut e = coffre::charger().ok_or("aucun coffre")?;
    let x = coffre::lignee_de(Some(&e)).ok_or("coffre sans lignée")?;
    let coeur = coffre::coeur_de(&xonly(owner), &agent_pk(agent))?;
    let art = coeur.artifact_lignee()?;
    let c = connect().await?;
    let daa = virtual_daa(&c).await?;
    let (ps, _) = coffre::du_coffre(coffre::pieces(&c, &art).await?, Some(x));
    if ps.is_empty() {
        liberer(&c).await?;
        return Err("ce coffre est fermé (plus aucune pièce de sa lignée) : on ne peut plus y ajouter d'argent ; créez un nouveau coffre".into());
    }
    let Some(p) = ps.iter().filter_map(|p| p.creation.map(|cr| (coeur.immediate(p.valeur, daa.saturating_sub(cr)), p))).min_by_key(|(dispo, p)| (*dispo, p.valeur)).map(|(_, p)| p.clone()) else {
        liberer(&c).await?;
        return Err("le coffre attend la confirmation d'une opération : réessayer dans quelques secondes".into());
    };
    let (entrees_p, inputs_p, total_p) = coffre::financer(&c, owner, montant).await?;
    let m = vault_spk(&art);
    let mut entries = vec![UtxoEntry::new(p.valeur, m.clone(), 0, false, Some(x))];
    entries.extend(entrees_p);
    let mut inputs = vec![TransactionInput::new_with_compute_budget(p.outpoint, vec![], 0, lignee::CB_OWNER)];
    inputs.extend(inputs_p);
    let fee = FEE * inputs.len() as u64;
    let rendu = total_p.checked_sub(montant + fee).ok_or("solde du propriétaire insuffisant pour l'apport et les frais")?;
    let mut outputs = vec![lignee::sortie_liee(p.valeur + montant, m, x, 0)];
    if rendu > 0 {
        outputs.push(TransactionOutput::new(rendu, pay_to_address_script(&address(owner))));
    }
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, owner);
        tx.inputs[i].signature_script = if i == 0 { vault_sigscript(&art, "ownerControl", &[s.into()])? } else { ScriptBuilder::new().add_data(&s)?.drain() };
    }
    tx.finalize();
    let r = c.submit_transaction(garde_diffusion(&tx)?, false).await;
    liberer(&c).await?;
    let txid = r.map_err(|err| format!("ajout refusé ({err}) : un achat utilise peut-être cette pièce, réessayer"))?.to_string();
    e.apports.push(Apport { txid: txid.clone(), sompi: montant, daa });
    coffre::enregistrer(&e)?;
    println!("Coffre rechargé de {} TKAS (pièce existante regonflée, nombre de pièces inchangé) : {}", montant as f64 / 1e8, explorer(&txid));
    Ok(txid)
}

/// Ce que « Reprendre » peut faire maintenant : le plus gros montant reprenable sur une seule pièce
/// (il doit rester une pièce viable), et l'attente éventuelle (frais au rythme du contrat).
pub struct Reprise {
    pub maximum: u64,
    pub frais: u64,
    pub attente_secondes: u64,
}

/// Choix de la pièce et calcul des frais d'un retrait partiel de `montant`.
fn preparer_reprise(coeur: &Coeur, x: Hash, ps: &[Piece], retour: &ScriptPublicKey, montant: u64, now: u64, owner: &Keypair) -> Res<(Piece, u64, u64)> {
    let mut erreur: Box<dyn std::error::Error> = "aucune pièce confirmée dans le coffre".into();
    let mut choix: Option<(Piece, u64, u64)> = None;
    for p in ps.iter().filter(|p| p.creation.is_some()) {
        // Frais : le minimum de relais avec une marge, calculé sur la transaction réelle.
        let essai = |frais: u64| lignee::build_retrait_partiel(coeur, (p.outpoint, p.valeur), x, retour, montant, frais, owner, None);
        let frais = match essai(FEE.min(coeur.capacite as u64)) {
            Ok(tx) => frais_pour(&tx).min(coeur.capacite as u64),
            Err(e) => {
                erreur = e;
                continue;
            }
        };
        if p.valeur < montant + frais + plancher() {
            erreur = format!(
                "il doit rester au moins {} KAS dans la pièce : au plus {} KAS reprenables sur cette pièce ; pour tout reprendre, fermez le coffre",
                plancher() as f64 / 1e8,
                p.valeur.saturating_sub(frais + plancher()) as f64 / 1e8
            )
            .into();
            continue;
        }
        let tx = essai(frais)?;
        let entree = UtxoEntry::new(p.valeur, tx.outputs[0].script_public_key.clone(), 0, false, Some(x));
        if masse::masses(&tx, std::slice::from_ref(&entree)).is_none_or(|m| !m.standard()) {
            erreur = "retrait non diffusable : montant repris ou reste trop petit (masse de stockage)".into();
            continue;
        }
        let attente = (p.creation.unwrap_or(now) + coeur.attente(frais as i64) + MARGE).saturating_sub(now);
        if choix.as_ref().is_none_or(|(_, _, a)| attente < *a) {
            choix = Some((p.clone(), frais, attente));
        }
    }
    choix.ok_or(erreur)
}

/// REPRENDRE : retrait partiel vers l'adresse de retour. Les frais sont comptés au rythme du
/// contrat : si la pièce est trop jeune, on attend (au plus `attente_max` secondes) ou l'on dit
/// dans combien de temps ce sera possible. « Fermer » reste immédiat.
pub async fn reprendre(owner: &Keypair, agent: &Keypair, montant: u64, attente_max: u64) -> Res<String> {
    let mut e = coffre::charger().ok_or("aucun coffre")?;
    let x = coffre::lignee_de(Some(&e)).ok_or("reprise partielle : seulement pour un coffre à lignée (v0.9.2) ; un coffre v0.7 se gèle en entier")?;
    let coeur = coffre::coeur_de(&xonly(owner), &agent_pk(agent))?;
    let art = coeur.artifact_lignee()?;
    let retour = pay_to_address_script(&coffre::adresse_retour(Some(&e), &xonly(owner))?);
    if montant == 0 {
        return Err("montant à reprendre manquant".into());
    }
    let c = connect().await?;
    let debut = std::time::Instant::now();
    let (piece, frais) = loop {
        let now = virtual_daa(&c).await?;
        let (ps, _) = coffre::du_coffre(coffre::pieces(&c, &art).await?, Some(x));
        let (p, frais, attente) = match preparer_reprise(&coeur, x, &ps, &retour, montant, now, owner) {
            Ok(r) => r,
            Err(err) => {
                liberer(&c).await?;
                return Err(err);
            }
        };
        if attente == 0 {
            break (p, frais);
        }
        if debut.elapsed().as_secs() + attente / 10 > attente_max {
            liberer(&c).await?;
            return Err(format!(
                "reprise possible dans {} s : les frais d'une reprise sont comptés au rythme du coffre (une clé volée ne peut pas brûler l'argent en frais). Pour reprendre tout de suite, fermez le coffre.",
                attente / 10 + 1
            )
            .into());
        }
        tokio::time::sleep(Duration::from_secs((attente / 10 + 1).min(30))).await;
    };
    let tx = lignee::build_retrait_partiel(&coeur, (piece.outpoint, piece.valeur), x, &retour, montant, frais, owner, None)?;
    let r = c.submit_transaction(garde_diffusion(&tx)?, false).await;
    let daa = virtual_daa(&c).await.unwrap_or(0);
    liberer(&c).await?;
    let txid = r.map_err(|err| format!("reprise refusée par le réseau ({err}) : un achat utilise peut-être cette pièce, réessayer"))?.to_string();
    e.retraits.push(Apport { txid: txid.clone(), sompi: montant, daa });
    coffre::enregistrer(&e)?;
    println!("{} TKAS repris vers l'adresse de retour (frais {} TKAS) : {}", montant as f64 / 1e8, frais as f64 / 1e8, explorer(&txid));
    Ok(txid)
}

/// Ce que « Reprendre » permettrait maintenant (pour l'affichage).
pub fn reprise_possible(coeur: &Coeur, ps: &[Piece], now: u64) -> Option<Reprise> {
    let p = ps.iter().filter(|p| p.creation.is_some()).max_by_key(|p| p.valeur)?;
    let frais = (3 * masse::SOMPI_PAR_GRAMME * 2_000).min(coeur.capacite.max(0) as u64); // ordre de grandeur, recalculé à l'envoi
    Some(Reprise {
        maximum: p.valeur.saturating_sub(frais + plancher()),
        frais,
        attente_secondes: (p.creation.unwrap_or(now) + coeur.attente(frais as i64) + MARGE).saturating_sub(now) / 10,
    })
}

/// VERSEMENT SANS CLÉ des dépôts en attente au sas : n'importe qui peut le faire, l'outil le fait
/// pour le propriétaire. Un dépôt à la fois (chaque versement recrée la pièce). Un dépôt sous le
/// minimum (S6) est laissé : il attend le propriétaire. Renvoie les transactions diffusées.
pub async fn verser_depots(owner_pk: &[u8], agent_pk: &[u8]) -> Res<Vec<String>> {
    let mut e = coffre::charger().ok_or("aucun coffre")?;
    let coeur = coffre::coeur_de(owner_pk, agent_pk)?;
    let sas = sas_de(&coeur, &e)?;
    let (x, art) = (sas.id(), coeur.artifact_lignee()?);
    let c = connect_silencieux().await?;
    let mut faits = vec![];
    let r: Res<()> = async {
        for _ in 0..8 {
            let now = virtual_daa(&c).await?;
            let attente: Vec<(TransactionOutpoint, u64, bool)> = depots(&c, &sas).await?.into_iter().filter(|d| d.2).collect();
            let Some(d) = attente.iter().find(|d| d.1 >= Sas::depot_minimal(&coeur, lignee::FRAIS_RECHARGE)) else { break };
            let (ps, _) = coffre::du_coffre(coffre::pieces(&c, &art).await?, Some(x));
            // La pièce la plus jeune : c'est elle qui perd le moins en repartant d'un âge nul.
            let Some(p) = ps.iter().filter_map(|p| p.creation.map(|cr| (coeur.immediate(p.valeur, now.saturating_sub(cr)), p))).min_by_key(|(dispo, p)| (*dispo, p.valeur)).map(|(_, p)| p.clone()) else { break };
            let brouillon = lignee::build_recharger(&coeur, &sas, (p.outpoint, p.valeur), (d.0, d.1), lignee::FRAIS_RECHARGE)?;
            let frais = lignee::FRAIS_RECHARGE.max(masse::frais_relais(&brouillon) * 6 / 5).min(sas.max_frais.max(0) as u64);
            let tx = lignee::build_recharger(&coeur, &sas, (p.outpoint, p.valeur), (d.0, d.1), frais)?;
            let txid = c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string();
            e.apports.push(Apport { txid: txid.clone(), sompi: d.1 - frais, daa: now });
            e.versements.push(txid.clone()); // affichage seulement : « dépôt versé », pas « ajout »
            coffre::enregistrer(&e)?;
            faits.push(txid.clone());
            if attendre_piece(&c, &art, &txid, 30).await?.is_none() {
                break;
            }
        }
        Ok(())
    }
    .await;
    liberer(&c).await?;
    r?;
    Ok(faits)
}

/// Chemin de l'archive d'un coffre fermé : garde de quoi renvoyer un dépôt arrivé après la fermeture.
pub fn chemin_archive(etat: &str, lignee: &str) -> String {
    format!("{}.ferme-{}.json", etat.trim_end_matches(".json"), &lignee[..lignee.len().min(12)])
}

/// Une passe de fermeture : UNE transaction qui envoie à l'adresse de retour toutes les pièces de
/// l'adresse du coffre (de la lignée ou non) et tous les dépôts confirmés du sas. `tentative`
/// augmente les frais pour passer devant un paiement de l'agent en attente.
fn tx_fermeture(coeur: &Coeur, sas: &Sas, ps: &[Piece], ds: &[(TransactionOutpoint, u64, bool)], retour: &ScriptPublicKey, owner: &Keypair, tentative: u64) -> Res<Option<Transaction>> {
    let mut frais = (FEE.min(coeur.capacite.max(0) as u64), lignee::FRAIS_RECHARGE.min(sas.max_frais.max(0) as u64));
    let mut tx = None;
    for _ in 0..3 {
        // Une pièce trop petite pour payer sa part (poussière d'un tiers) est laissée : elle est inerte.
        let pieces: Vec<(TransactionOutpoint, u64, Option<Hash>)> = ps.iter().filter(|p| p.creation.is_some() && p.valeur >= 3 * frais.0).take(24).map(|p| (p.outpoint, p.valeur, p.lignee)).collect();
        let depots: Vec<(TransactionOutpoint, u64)> = ds.iter().filter(|d| d.2 && d.1 >= 3 * frais.1).take(24).map(|d| (d.0, d.1)).collect();
        if pieces.is_empty() && depots.is_empty() {
            return Ok(None);
        }
        let essai = lignee::build_fermeture(coeur, sas, &pieces, &depots, retour, frais.0, frais.1, owner)?;
        let n = (pieces.len() + depots.len()) as u64;
        let par_entree = (masse::frais_relais(&essai) * (2 + tentative) / 2).div_ceil(n);
        let besoin = (par_entree.min(coeur.capacite.max(0) as u64), par_entree.min(sas.max_frais.max(0) as u64));
        let suffisant = besoin.0 <= frais.0 && besoin.1 <= frais.1;
        tx = Some(essai);
        if suffisant {
            break;
        }
        frais = (besoin.0.max(frais.0), besoin.1.max(frais.1));
    }
    Ok(tx)
}

/// FERMER : le coffre est fermé définitivement. Les pièces de l'adresse du coffre et les dépôts en
/// attente au sas partent ensemble à l'adresse de retour ; la lignée s'éteint (aucun versement ne
/// sera plus jamais possible). Immédiat : aucun délai n'est exigé. Un paiement de l'agent en
/// attente est remplacé ; s'il passe quand même, son reste est rapatrié à la passe suivante.
pub async fn fermer(owner: &Keypair, agent: &Keypair) -> Res<String> {
    let e = coffre::charger().ok_or("aucun coffre")?;
    let coeur = coffre::coeur_de(&xonly(owner), &agent_pk(agent))?;
    let sas = sas_de(&coeur, &e)?;
    let (x, art) = (sas.id(), coeur.artifact_lignee()?);
    let retour_adr = coffre::adresse_retour(Some(&e), &xonly(owner))?;
    let retour = pay_to_address_script(&retour_adr);
    let c = connect().await?;
    let mut ids: Vec<String> = vec![];
    let (mut tentative, mut vide_depuis, mut stable) = (0u64, None::<u64>, false);
    let debut = std::time::Instant::now();
    while debut.elapsed().as_secs() < 600 {
        let ps = coffre::pieces(&c, &art).await?;
        let ds = depots(&c, &sas).await?;
        let now = virtual_daa(&c).await?;
        let en_vol = ps.iter().any(|p| p.creation.is_none() && p.lignee == Some(x)) || ds.iter().any(|d| !d.2);
        // L1 : fermer balaie LE coffre, c'est-à-dire les pièces de sa lignée (et ses dépôts en
        // attente). Les autres pièces de l'adresse ne sont pas le coffre : celles d'une autre lignée
        // (l'argent d'un tiers) ne sont pas touchées ; celles sans lignée sont signalées à la fin et
        // se rapatrient à part (`rapatrier_sans_lignee`).
        let (ps, _) = coffre::du_coffre(ps, Some(x));
        match tx_fermeture(&coeur, &sas, &ps, &ds, &retour, owner, tentative)? {
            None if en_vol => {
                vide_depuis = None;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            None => {
                // Plus rien à rapatrier : on attend que cela reste vrai (blocs concurrents, R58).
                let depuis = *vide_depuis.get_or_insert(now);
                if now.saturating_sub(depuis) >= coffre::GEL_STABLE || (ids.is_empty() && tentative == 0) {
                    stable = true;
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Some(tx) => {
                vide_depuis = None;
                if tentative >= 8 {
                    break;
                }
                tentative += 1;
                let id = tx.id().to_string();
                let envoi = match c.submit_transaction(garde_diffusion(&tx)?, false).await {
                    Ok(_) => Ok(()),
                    Err(err) => {
                        println!("tentative {tentative} : {err} ; remplacement de l'opération en attente");
                        c.submit_transaction_replacement(garde_diffusion(&tx)?).await.map(|_| ()).map_err(|e| e.to_string())
                    }
                };
                if let Err(err) = envoi {
                    println!("tentative {tentative} refusée : {err}");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
                for _ in 0..30 {
                    if c.get_utxos_by_addresses(vec![retour_adr.clone()]).await?.iter().any(|u| u.outpoint.transaction_id.to_string() == id) {
                        let rendu: u64 = tx.outputs.iter().map(|o| o.value).sum();
                        println!("{} pièce(s) et dépôt(s) renvoyés à {retour_adr} : {} TKAS, {}", tx.inputs.len(), rendu as f64 / 1e8, explorer(&id));
                        ids.push(id.clone());
                        break;
                    }
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }
    let (reste, etrangeres) = coffre::du_coffre(coffre::pieces(&c, &art).await?, Some(x));
    liberer(&c).await?;
    let bilan = bilan_etrangeres(&etrangeres);
    if !reste.is_empty() {
        return Err(format!("fermeture incomplète : {} pièce(s) de la lignée encore dans le coffre, relancer", reste.len()).into());
    }
    if !stable {
        return Err("fermeture envoyée mais pas encore confirmée de façon stable : relancer pour vérifier".into());
    }
    // Le coffre est fermé pour toujours. On garde de quoi renvoyer un dépôt arrivé trop tard.
    let chemin = state_path();
    let _ = fs::write(chemin_archive(&chemin, &x.to_string()), serde_json::to_string_pretty(&e)?);
    let _ = fs::remove_file(&chemin);
    if ids.is_empty() {
        return Err("coffre déjà vide".into());
    }
    println!("Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).");
    if let Some(b) = bilan {
        println!("{b}");
    }
    Ok(ids.join(","))
}

/// Ce qui reste à l'adresse d'un coffre et qui n'est PAS le coffre, en une phrase (ou rien).
pub fn bilan_etrangeres(etrangeres: &[Piece]) -> Option<String> {
    let sans: Vec<&Piece> = etrangeres.iter().filter(|p| p.lignee.is_none()).collect();
    let mut autres: Vec<Hash> = etrangeres.iter().filter_map(|p| p.lignee).collect();
    autres.sort();
    autres.dedup();
    if etrangeres.is_empty() {
        return None;
    }
    let mut t = String::from("À la même adresse, hors du coffre :");
    if !sans.is_empty() {
        t.push_str(&format!(
            " {} pièce(s) sans lignée ({} KAS), envoyée(s) par un tiers : l'agent ne peut pas y toucher ; vous pouvez les rapatrier à part vers l'adresse de retour (commande `rapatrier-sans-lignee`).",
            sans.len(),
            sans.iter().map(|p| p.valeur).sum::<u64>() as f64 / 1e8
        ));
    }
    if !autres.is_empty() {
        t.push_str(&format!(
            " {} pièce(s) de {} autre(s) lignée(s) ({} KAS) : c'est l'argent de celui qui les a créées, la fermeture n'y touche pas.",
            etrangeres.len() - sans.len(),
            autres.len(),
            etrangeres.iter().filter(|p| p.lignee.is_some()).map(|p| p.valeur).sum::<u64>() as f64 / 1e8
        ));
    }
    Some(t)
}

/// État d'un coffre ouvert (fichier d'état) ou fermé (`archive` laissée par la fermeture).
fn etat_ou_archive(archive: Option<&str>) -> Res<EtatCoeur> {
    match archive {
        Some(a) => Ok(serde_json::from_str(&fs::read_to_string(a)?)?),
        None => coffre::charger().ok_or_else(|| "aucun coffre".into()),
    }
}

fn coeur_de_l_etat(e: &EtatCoeur, owner: &Keypair) -> Res<(Coeur, Address)> {
    let retour_adr = coffre::adresse_retour(Some(e), &xonly(owner))?;
    Ok((Coeur { owner: xonly(owner), agent: hex::decode(&e.agent)?, capacite: e.capacite, periode: e.periode, retour: Some(coffre::empreinte_retour(&retour_adr)), destinataire: coffre::destinataire_de(e)? }, retour_adr))
}

/// Rapatrie vers l'adresse de retour les pièces SANS lignée de l'adresse du coffre (ouvert ou
/// fermé). Jamais celles d'une autre lignée, jamais celles du coffre.
pub async fn rapatrier_sans_lignee(owner: &Keypair, archive: Option<&str>) -> Res<String> {
    let e = etat_ou_archive(archive)?;
    let (coeur, retour_adr) = coeur_de_l_etat(&e, owner)?;
    let art = coeur.artifact_lignee()?;
    let c = connect().await?;
    let r: Res<String> = async {
        let frais = FEE.min(coeur.capacite.max(0) as u64);
        let sans: Vec<(TransactionOutpoint, u64, Option<Hash>)> =
            coffre::pieces(&c, &art).await?.into_iter().filter(|p| p.lignee.is_none() && p.creation.is_some() && p.valeur >= 3 * frais).take(24).map(|p| (p.outpoint, p.valeur, None)).collect();
        if sans.is_empty() {
            return Err("aucune pièce sans lignée à rapatrier à cette adresse (ou trop petites pour payer leurs frais)".into());
        }
        let tx = lignee::build_gel(&coeur, &sans, &pay_to_address_script(&retour_adr), frais, owner)?;
        Ok(c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string())
    }
    .await;
    liberer(&c).await?;
    let txid = r?;
    println!("Pièce(s) sans lignée rapatriée(s) vers {retour_adr} : {}", explorer(&txid));
    Ok(txid)
}

/// SAS ORPHELIN : ce qui se trouve encore à l'adresse de dépôt (et à l'adresse) d'un coffre FERMÉ.
/// Renvoie (dépôts confirmés au sas, leur valeur, pièces sans lignée à l'adresse du coffre, leur valeur).
pub async fn orphelins(c: &KaspaRpcClient, owner: &Keypair, archive: &str) -> Res<(usize, u64, usize, u64)> {
    let e = etat_ou_archive(Some(archive))?;
    let (coeur, _) = coeur_de_l_etat(&e, owner)?;
    let sas = sas_de(&coeur, &e)?;
    let ds: Vec<(TransactionOutpoint, u64, bool)> = depots(c, &sas).await?.into_iter().filter(|d| d.2).collect();
    let sans: Vec<Piece> = coffre::pieces(c, &coeur.artifact_lignee()?).await?.into_iter().filter(|p| p.lignee.is_none() && p.creation.is_some()).collect();
    Ok((ds.len(), ds.iter().map(|d| d.1).sum(), sans.len(), sans.iter().map(|p| p.valeur).sum()))
}

/// Dépôts arrivés au sas d'un coffre FERMÉ : le propriétaire les renvoie à l'adresse de retour.
/// `archive` : le fichier laissé par la fermeture.
pub async fn retour_tardif(owner: &Keypair, archive: &str) -> Res<String> {
    let e: EtatCoeur = serde_json::from_str(&fs::read_to_string(archive)?)?;
    let agent = hex::decode(&e.agent)?;
    let retour_adr = coffre::adresse_retour(Some(&e), &xonly(owner))?;
    let coeur = Coeur { owner: xonly(owner), agent, capacite: e.capacite, periode: e.periode, retour: Some(coffre::empreinte_retour(&retour_adr)), destinataire: coffre::destinataire_de(&e)? };
    let sas = sas_de(&coeur, &e)?;
    let c = connect().await?;
    let ds = depots(&c, &sas).await?;
    let r: Res<String> = async {
        let Some(tx) = tx_fermeture(&coeur, &sas, &[], &ds, &pay_to_address_script(&retour_adr), owner, 0)? else {
            return Err("aucun dépôt confirmé à renvoyer à cette adresse de dépôt".into());
        };
        Ok(c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string())
    }
    .await;
    liberer(&c).await?;
    let txid = r?;
    println!("Dépôt(s) tardif(s) renvoyé(s) à {retour_adr} : {}", explorer(&txid));
    Ok(txid)
}

/// PETITS DÉPÔTS (vérification 3, spec/red-team/systeme-2026-11-28.md) : un dépôt trop petit pour
/// payer ses frais (que la fermeture et le retour ordinaire laissent sur place) est renvoyé ENTIER
/// à l'adresse de retour ; les frais sont payés par une pièce de la trésorerie du propriétaire.
/// Un dépôt par transaction. Coffre ouvert (sans `archive`) ou fermé (avec son archive).
pub async fn retour_petits(owner: &Keypair, archive: Option<&str>) -> Res<Vec<String>> {
    let e = etat_ou_archive(archive)?;
    let (coeur, retour_adr) = coeur_de_l_etat(&e, owner)?;
    let sas = sas_de(&coeur, &e)?;
    let retour = pay_to_address_script(&retour_adr);
    let c = connect().await?;
    let r: Res<Vec<String>> = async {
        let petits = petits_de(&depots(&c, &sas).await?, seuil_petits(&sas));
        if petits.is_empty() {
            return Err("aucun petit dépôt confirmé à cette adresse de dépôt (les autres partent avec la fermeture ou le retour ordinaire)".into());
        }
        let mut ids = vec![];
        for d in petits {
            // Une pièce de la trésorerie paie les frais ; le reste lui revient.
            let (entries, inputs, _) = coffre::financer(&c, owner, 10 * FEE).await?;
            let i = (0..entries.len()).max_by_key(|i| entries[*i].amount).ok_or("trésorerie vide")?;
            let appoint = (inputs[i].previous_outpoint, entries[i].clone());
            let essai = lignee::build_retour_assiste(&sas, d, &retour, appoint.clone(), FEE, owner)?;
            let frais = masse::frais_relais(&essai) * 3 / 2;
            let tx = lignee::build_retour_assiste(&sas, d, &retour, appoint, frais, owner)?;
            ids.push(c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string());
            println!("Petit dépôt de {} sompi renvoyé entier à {retour_adr} (frais payés par la trésorerie : {frais} sompi) : {}", d.1, explorer(ids.last().unwrap()));
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
        Ok(ids)
    }
    .await;
    liberer(&c).await?;
    r
}

/// Sous ce montant, un dépôt du sas ne peut ni être versé ni renvoyé seul (ni par la fermeture) :
/// seul `retour_petits` le renvoie, frais payés par la trésorerie. Environ 0,0105 KAS par défaut.
pub fn seuil_petits(sas: &Sas) -> u64 {
    3 * lignee::FRAIS_RECHARGE.min(sas.max_frais.max(0) as u64)
}

/// Les petits dépôts CONFIRMÉS (sous `seuil`) que `retour_petits` renverra, au plus 8 à la fois.
pub fn petits_de(ds: &[(TransactionOutpoint, u64, bool)], seuil: u64) -> Vec<(TransactionOutpoint, u64)> {
    ds.iter().filter(|d| d.2 && d.1 < seuil).map(|d| (d.0, d.1)).take(8).collect()
}

/// Ce que la console affiche des petits dépôts d'un sas (coffre ouvert ou fermé).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PetitsDepots {
    pub nombre: usize,
    pub sompi: u64,
    /// Frais estimés pour UN renvoi, payés par la trésorerie (le dépôt revient entier).
    pub frais_estimes: u64,
    pub seuil: u64,
}

/// Petits dépôts d'un sas, à partir de la liste de ses dépôts (`depots`). Les frais sont estimés
/// comme le fait `retour_petits` (masse d'une transaction de même forme × 1,5) ; la transaction
/// d'estimation, signée par une clé jetable, n'est jamais diffusée.
pub fn petits_du_sas(e: &EtatCoeur, owner: &Keypair, ds: &[(TransactionOutpoint, u64, bool)]) -> Res<PetitsDepots> {
    let (coeur, retour_adr) = coeur_de_l_etat(e, owner)?;
    let sas = sas_de(&coeur, e)?;
    let seuil = seuil_petits(&sas);
    let petits = petits_de(ds, seuil);
    let frais_estimes = match petits.first() {
        None => 0,
        Some(d) => {
            // Clé jetable connue de tous : la transaction d'estimation n'est valable nulle part.
            let jetable = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[7u8; 32])?;
            let appoint = (TransactionOutpoint::new(Default::default(), 0), kaspa_consensus_core::tx::UtxoEntry::new(10 * FEE, pay_to_address_script(&address(&jetable)), 0, false, None));
            masse::frais_relais(&lignee::build_retour_assiste(&sas, *d, &pay_to_address_script(&retour_adr), appoint, FEE, &jetable)?) * 3 / 2
        }
    };
    Ok(PetitsDepots { nombre: petits.len(), sompi: petits.iter().map(|d| d.1).sum(), frais_estimes, seuil })
}

/// Petits dépôts au sas d'un coffre ouvert (`archive` absente) ou fermé (son archive).
pub async fn petits_depots(c: &KaspaRpcClient, owner: &Keypair, archive: Option<&str>) -> Res<PetitsDepots> {
    let e = etat_ou_archive(archive)?;
    let (coeur, _) = coeur_de_l_etat(&e, owner)?;
    let ds = depots(c, &sas_de(&coeur, &e)?).await?;
    petits_du_sas(&e, owner, &ds)
}

/// Contrôle AVANT `retour_petits` (pour la console) : y a-t-il un petit dépôt à renvoyer, et la
/// trésorerie (pièces confirmées, `tresorerie`) peut-elle payer les frais d'un renvoi ? Reprend
/// l'exigence de `coffre::financer(10 × FEE)` et celle de `build_retour_assiste` (pièce > frais).
pub fn controle_retour_petits(petits: &PetitsDepots, tresorerie: &[u64]) -> Result<(), String> {
    if petits.nombre == 0 {
        return Err(format!(
            "aucun petit dépôt confirmé à renvoyer (sous {} KAS) : les autres dépôts sont versés dans le coffre, ou renvoyés par la fermeture",
            petits.seuil as f64 / 1e8
        ));
    }
    let montant = 10 * FEE;
    let (mut total, mut n) = (0u64, 0u64);
    for v in tresorerie.iter().take(20) {
        total += v;
        n += 1;
        if total >= montant + FEE * (n + 1) {
            break;
        }
    }
    let plus_grosse = tresorerie.iter().take(20).copied().max().unwrap_or(0);
    if total < montant + FEE * n.max(1) || plus_grosse <= petits.frais_estimes {
        return Err(format!(
            "trésorerie insuffisante pour payer les frais du renvoi : il faut au moins {} KAS disponibles (confirmés) dans votre trésorerie ; les frais réellement payés sont d'environ {} KAS",
            (montant + 2 * FEE) as f64 / 1e8,
            petits.frais_estimes as f64 / 1e8
        ));
    }
    Ok(())
}

/// Pour les bancs d'essai (ici et dans la passerelle) : une fiche de dépôt construite comme le fait
/// l'outil, signée par la clé `signataire`.
#[cfg(test)]
pub(crate) fn fiche_d_essai(c: &Coeur, g: Genese, signataire: &Keypair) -> Fiche {
    let x = lignee_recalculee(c, &g).unwrap();
    let sas = Sas::pour(c, x, lignee::FRAIS_MAX_DEFAUT).unwrap();
    let (coffre_adr, depot_adr) = (adresse_de(&vault_spk(&c.artifact_lignee().unwrap())).unwrap(), adresse_de(&vault_spk(&sas.artifact().unwrap())).unwrap());
    Fiche {
        version: VERSION_V092.into(),
        coffre: c.publics(),
        genese: g,
        lignee: x.to_string(),
        adresse_coffre: coffre_adr.to_string(),
        adresse_depot: depot_adr.to_string(),
        max_frais_sompi: sas.max_frais,
        depot_minimal_sompi: Sas::depot_minimal(c, lignee::FRAIS_RECHARGE),
        attestation: attester(signataire, &coffre_adr, &x, &depot_adr),
    }
}

/// Fiche d'essai d'un coffre à destinataire imposé (cœur v0.10) : `dest` est l'adresse lisible,
/// `c.destinataire` doit en être l'empreinte.
#[cfg(test)]
pub(crate) fn fiche_d_essai_v010(c: &Coeur, g: Genese, signataire: &Keypair, dest: &Address) -> Fiche {
    let f = fiche_d_essai(c, g, signataire);
    Fiche { version: VERSION_V011.into(), coffre: Publics { destinataire: Some(dest.to_string()), ..f.coffre }, ..f }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cœur v0.10 : la fiche porte l'adresse du destinataire ; le payeur (ou l'assureur) recompile le
    /// coffre avec elle. Un autre destinataire, ou une version qui ne colle pas, est refusé.
    /// Régression (essai testnet du 3 déc.) : la création d'un coffre à destinataire imposé doit
    /// envoyer ses pièces au script v0.10, et la lignée recalculée doit être celle de la création.
    #[test]
    fn creation_a_destinataire_impose_au_bon_script() {
        let dest = address(&k(9));
        let c = Coeur { destinataire: Some(crate::sequestre::spk_hash(&pay_to_address_script(&dest))), ..coeur(2) };
        let op = TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), 1);
        let fonds = [(op, UtxoEntry::new(1_000_000_000, pay_to_address_script(&address(&k(1))), 5, false, None))];
        let (tx, x) = lignee::build_genese(&c, &fonds, &[300_000_000], None, &k(1)).unwrap();
        assert_eq!(tx.outputs[0].script_public_key, vault_spk(&c.artifact_v011(c.destinataire).unwrap()), "pièce au script v0.11");
        assert_ne!(tx.outputs[0].script_public_key, vault_spk(&coeur(2).artifact_v092().unwrap()));
        let g = Genese { txid: tx.id().to_string(), entree_txid: op.transaction_id.to_string(), entree_index: 1, valeurs: vec![300_000_000], repere: None };
        assert_eq!(lignee_recalculee(&c, &g).unwrap(), x);
        assert!(Sas::pour(&c, x, lignee::FRAIS_MAX_DEFAUT).is_ok());
    }

    #[test]
    fn fiche_a_destinataire_impose() {
        let dest = address(&k(9));
        let c = Coeur { destinataire: Some(crate::sequestre::spk_hash(&pay_to_address_script(&dest))), ..coeur(2) };
        let f = fiche_d_essai_v010(&c, genese(4), &k(1), &dest);
        assert!(verifier_fiche(&f).is_ok(), "fiche v0.10 cohérente : acceptée");
        assert_ne!(f.adresse_coffre, fiche_de(&coeur(2), genese(4), 1).adresse_coffre, "le destinataire change l'adresse du coffre");
        // Le propriétaire (ou un intermédiaire) ment sur le destinataire : l'adresse ne colle plus.
        let autre = Fiche { coffre: Publics { destinataire: Some(address(&k(8)).to_string()), ..f.coffre.clone() }, ..f.clone() };
        assert!(verifier_fiche(&autre).is_err(), "autre destinataire annoncé : refusé");
        // Destinataire effacé de la fiche (pour faire croire à un coffre libre, ou l'inverse) : refusé.
        assert!(verifier_fiche(&Fiche { coffre: Publics { destinataire: None, ..f.coffre.clone() }, ..f.clone() }).is_err());
        assert!(verifier_fiche(&Fiche { version: VERSION_V092.into(), ..f.clone() }).is_err(), "version v0.9.2 avec destinataire : refusé");
        assert!(verifier_fiche(&Fiche { version: VERSION_V011.into(), ..fiche_de(&coeur(2), genese(4), 1) }).is_err(), "version v0.10 sans destinataire : refusé");
        // Adresse hors réseau de test : refusée.
        let mainnet = Address::new(Prefix::Mainnet, Version::PubKey, &xonly(&k(9)));
        assert!(verifier_fiche(&Fiche { coffre: Publics { destinataire: Some(mainnet.to_string()), ..f.coffre.clone() }, ..f }).is_err());
    }

    /// Red team v0.10, T5. L'adresse du destinataire est affichée telle quelle à qui lit la fiche
    /// ou l'attestation, et la signature du propriétaire ne la couvre pas (elle couvre l'adresse du
    /// coffre, qui n'en dépend que par l'empreinte). Seule sa forme exacte est donc acceptée : pas
    /// d'espace ni de saut de ligne autour, que l'affichage reproduirait.
    #[test]
    fn fiche_destinataire_sous_sa_forme_exacte() {
        let dest = address(&k(9));
        let c = Coeur { destinataire: Some(crate::sequestre::spk_hash(&pay_to_address_script(&dest))), ..coeur(2) };
        let f = fiche_d_essai_v010(&c, genese(4), &k(1), &dest);
        assert!(verifier_fiche(&f).is_ok());
        for autour in [format!(" {dest}"), format!("{dest} "), format!("\n{dest}"), format!("{dest}\n  CONFORME"), format!("\u{a0}{dest}"), dest.to_string().to_uppercase()] {
            let g = Fiche { coffre: Publics { destinataire: Some(autour.clone()), ..f.coffre.clone() }, ..f.clone() };
            assert!(verifier_fiche(&g).is_err(), "destinataire « {autour:?} » accepté dans une fiche");
        }
    }

    /// Red team v0.10 (information). Une fiche dont le destinataire imposé EST l'adresse de retour
    /// est cohérente pour le réseau : l'outil refuse d'en créer (`creer`), mais ne peut pas
    /// empêcher un tiers d'en présenter une. Elle est vérifiée comme les autres : l'attestation dit
    /// vrai (l'agent ne peut payer que cette adresse), et la borne est la même. Figé ici.
    #[test]
    fn fiche_destinataire_egal_a_l_adresse_de_retour() {
        let retour = address(&k(11));
        let c = Coeur { destinataire: Some(crate::sequestre::spk_hash(&pay_to_address_script(&retour))), ..coeur(2) };
        assert_eq!(c.retour.as_deref(), c.destinataire.as_ref().map(|d| d.as_slice()));
        assert!(verifier_fiche(&fiche_d_essai_v010(&c, genese(4), &k(1), &retour)).is_ok());
    }

    /// Red team v0.10, T2. Le sas contient l'empreinte du script du coffre : un sas calculé pour le
    /// coffre libre des mêmes clés n'est pas celui du coffre à destinataire imposé (et inversement).
    /// L'outil le voit avant de construire un versement que le réseau refuserait.
    #[test]
    fn sas_lie_au_coffre_avec_son_destinataire() {
        let dest = address(&k(9));
        let (libre, impose) = (coeur(2), Coeur { destinataire: Some(crate::sequestre::spk_hash(&pay_to_address_script(&dest))), ..coeur(2) });
        let x = kaspa_consensus_core::Hash::from_bytes([5; 32]);
        let (sl, si) = (Sas::pour(&libre, x, lignee::FRAIS_MAX_DEFAUT).unwrap(), Sas::pour(&impose, x, lignee::FRAIS_MAX_DEFAUT).unwrap());
        assert_ne!(sl, si);
        assert!(sl.verifier(&libre).is_ok() && si.verifier(&impose).is_ok());
        assert!(sl.verifier(&impose).is_err() && si.verifier(&libre).is_err(), "sas d'un autre coffre accepté");
        let op = |i: u32| TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), i);
        assert!(lignee::build_recharger(&impose, &si, (op(0), 300_000_000), (op(1), 1_000_000_000), lignee::FRAIS_RECHARGE).is_ok());
        assert!(lignee::build_recharger(&impose, &sl, (op(0), 300_000_000), (op(1), 1_000_000_000), lignee::FRAIS_RECHARGE).is_err(), "versement construit avec le sas d'un autre coffre");
    }

    fn k(b: u8) -> Keypair {
        Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap()
    }
    fn coeur(agent: u8) -> Coeur {
        Coeur { owner: xonly(&k(1)), agent: xonly(&k(agent)), capacite: 50_000_000, periode: 36_000, retour: Some(coffre::empreinte_retour(&address(&k(11)))), destinataire: None }
    }
    fn genese(n: u8) -> Genese {
        Genese { txid: hex::encode([n; 32]), entree_txid: hex::encode([n + 1; 32]), entree_index: 0, valeurs: vec![300_000_000], repere: None }
    }
    fn fiche_de(c: &Coeur, g: Genese, cle: u8) -> Fiche {
        fiche_d_essai(c, g, &k(cle))
    }

    /// La lignée recalculée par l'outil est celle que le réseau calcule pour la transaction de
    /// création construite par `build_genese`.
    #[test]
    fn lignee_recalculee_egale_celle_de_la_creation() {
        let c = coeur(2);
        let op = TransactionOutpoint::new(TransactionId::from_bytes([9; 32]), 3);
        let fonds = [(op, UtxoEntry::new(1_000_000_000, pay_to_address_script(&address(&k(1))), 5, false, None))];
        let valeurs = [300_000_000u64, 200_000_000];
        let (tx, x) = lignee::build_genese(&c, &fonds, &valeurs, None, &k(1)).unwrap();
        let g = Genese { txid: tx.id().to_string(), entree_txid: op.transaction_id.to_string(), entree_index: 3, valeurs: valeurs.to_vec(), repere: None };
        assert_eq!(lignee_recalculee(&c, &g).unwrap(), x);
        // Une valeur, un indice ou une pièce dépensée différents donnent une autre lignée.
        assert_ne!(lignee_recalculee(&c, &Genese { valeurs: vec![300_000_000, 200_000_001], ..g.clone() }).unwrap(), x);
        assert_ne!(lignee_recalculee(&c, &Genese { entree_index: 4, ..g.clone() }).unwrap(), x);
        assert_ne!(lignee_recalculee(&coeur(3), &g).unwrap(), x, "autre agent : autre script, autre lignée");
        assert!(lignee_recalculee(&c, &Genese { valeurs: vec![], ..g.clone() }).is_err() && lignee_recalculee(&c, &Genese { valeurs: vec![1; 5], ..g }).is_err());
    }

    /// S7 : l'adresse de dépôt ne vient jamais de l'agent seul. Le payeur refait le calcul et vérifie
    /// la signature du propriétaire ; chaque falsification est refusée.
    #[test]
    fn fiche_de_depot_verifiee_cote_payeur() {
        let c = coeur(2);
        let f = fiche_de(&c, genese(1), 1);
        let sas = verifier_fiche(&f).expect("fiche honnête acceptée");
        assert_eq!(adresse_de(&vault_spk(&sas.artifact().unwrap())).unwrap().to_string(), f.adresse_depot);
        // 1. L'agent remplace l'adresse de dépôt par la sienne.
        let pirate = address(&k(2)).to_string();
        assert!(verifier_fiche(&Fiche { adresse_depot: pirate, ..f.clone() }).is_err(), "adresse de dépôt remplacée");
        // 2. Variante de la note Red Team : l'agent crée SA lignée à l'adresse du coffre et présente
        //    le sas de cette lignée. Tout se recalcule, sauf la signature du propriétaire.
        let fausse = fiche_de(&c, genese(7), 2);
        assert_ne!(fausse.adresse_depot, f.adresse_depot);
        assert_eq!(fausse.adresse_coffre, f.adresse_coffre, "même adresse de coffre : c'est bien le piège L1");
        assert!(verifier_fiche(&fausse).unwrap_err().to_string().contains("signée"), "sas d'une autre lignée, signé par l'agent");
        // 3. Il recopie la vraie signature sur sa fausse fiche.
        assert!(verifier_fiche(&Fiche { attestation: f.attestation.clone(), ..fausse.clone() }).is_err(), "signature recopiée");
        // 4. Il annonce une autre lignée, d'autres réglages, un autre plafond de frais, un dépôt minimal trop bas.
        assert!(verifier_fiche(&Fiche { lignee: fausse.lignee.clone(), ..f.clone() }).is_err(), "lignée remplacée");
        assert!(verifier_fiche(&Fiche { coffre: coeur(3).publics(), ..f.clone() }).is_err(), "réglages d'un autre coffre");
        assert!(verifier_fiche(&Fiche { max_frais_sompi: 2_000_000, ..f.clone() }).is_err(), "plafond de frais changé : autre sas");
        assert!(verifier_fiche(&Fiche { depot_minimal_sompi: 1, ..f.clone() }).is_err(), "dépôt minimal mensonger");
        assert!(verifier_fiche(&Fiche { version: "coeur-v0.7".into(), ..f.clone() }).is_err());
        // 5. Il se donne pour propriétaire : c'est alors un AUTRE coffre (autre adresse), pas celui du payeur.
        let sien = Coeur { owner: xonly(&k(2)), ..c.clone() };
        let f2 = fiche_de(&sien, genese(1), 2);
        assert!(verifier_fiche(&f2).is_ok() && f2.adresse_coffre != f.adresse_coffre, "un autre propriétaire, c'est un autre coffre : le payeur compare la clé du propriétaire à celle qu'il connaît");
        // La signature ne vaut que pour ce triplet.
        let (ca, x, da) = (Address::try_from(f.adresse_coffre.as_str()).unwrap(), hash32(&f.lignee).unwrap(), Address::try_from(f.adresse_depot.as_str()).unwrap());
        assert!(attestation_valide(&c.owner, &ca, &x, &da, &f.attestation));
        assert!(!attestation_valide(&c.owner, &da, &x, &ca, &f.attestation) && !attestation_valide(&c.agent, &ca, &x, &da, &f.attestation));
        assert!(!attestation_valide(&c.owner, &ca, &x, &da, "00") && !attestation_valide(&c.owner, &ca, &x, &da, "zz"));
    }

    /// Le sas d'un coffre est recalculé depuis sa création ; un fichier d'état modifié est refusé.
    #[test]
    fn sas_recalcule_depuis_l_etat() {
        let c = coeur(2);
        let g = genese(1);
        let x = lignee_recalculee(&c, &g).unwrap();
        let e = EtatCoeur { lignee: Some(x.to_string()), genese: Some(g), sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: hex::encode(&c.agent), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire: None };
        assert_eq!(sas_de(&c, &e).unwrap().id(), x);
        assert_eq!(coffre::lignee_de(Some(&e)), Some(x));
        assert!(sas_de(&c, &EtatCoeur { lignee: Some(hex::encode([5u8; 32])), ..e.clone() }).is_err(), "lignée du fichier ≠ lignée de la création");
        assert!(sas_de(&c, &EtatCoeur { genese: None, ..e.clone() }).is_err());
        assert!(sas_de(&c, &EtatCoeur { version: coffre::VERSION.into(), ..e.clone() }).is_err(), "coffre v0.7 : pas de sas");
        assert_eq!(coffre::lignee_de(Some(&EtatCoeur { version: coffre::VERSION.into(), ..e })), None);
    }

    /// Red team v0.10, T11. Le destinataire imposé fait partie du script, donc de la lignée (elle
    /// engage le script des pièces créées). Un fichier d'état dont on RETIRE le destinataire (pour
    /// faire croire à un coffre libre), dont on le CHANGE, ou auquel on en AJOUTE un, ne donne plus
    /// la lignée de la création : l'outil le voit et ne publie ni fiche ni adresse de dépôt.
    #[test]
    fn etat_au_destinataire_retire_change_ou_ajoute_refuse() {
        let dest = address(&k(9));
        let h = |a: &Address| Some(crate::sequestre::spk_hash(&pay_to_address_script(a)));
        let (libre, impose) = (coeur(2), Coeur { destinataire: h(&dest), ..coeur(2) });
        let g = genese(1);
        let etat = |c: &Coeur, d: Option<&Address>| EtatCoeur { lignee: Some(lignee_recalculee(c, &g).unwrap().to_string()), genese: Some(g.clone()), sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: Some(address(&k(11)).to_string()), capacite: c.capacite, periode: c.periode, agent: hex::encode(&c.agent), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire: d.map(|a| a.to_string()) };
        let lu = |e: &EtatCoeur| coffre::coeur_selon(Some(e), &xonly(&k(1)), &xonly(&k(2))).and_then(|c| sas_de(&c, e));
        let (e_libre, e_impose) = (etat(&libre, None), etat(&impose, Some(&dest)));
        assert_ne!(e_libre.lignee, e_impose.lignee, "le destinataire change la lignée");
        assert!(lu(&e_libre).is_ok() && lu(&e_impose).is_ok(), "témoins");
        assert!(lu(&EtatCoeur { destinataire: None, ..e_impose.clone() }).is_err(), "destinataire retiré du fichier d'état");
        assert!(lu(&EtatCoeur { destinataire: Some(address(&k(8)).to_string()), ..e_impose.clone() }).is_err(), "destinataire changé dans le fichier d'état");
        assert!(lu(&EtatCoeur { destinataire: Some(dest.to_string()), ..e_libre.clone() }).is_err(), "destinataire ajouté à un coffre libre");
    }

    /// B (mission du 28 nov.) : TROIS lignées à la même adresse (X légitime, Y et Z d'un tiers) et
    /// des pièces sans lignée. Solde, budget, risque, fermeture et vérification ne comptent que X.
    #[test]
    fn trois_lignees_a_la_meme_adresse_seule_x_compte() {
        let c = coeur(2);
        let (x, y, z) = (Hash::from_bytes([1; 32]), Hash::from_bytes([2; 32]), Hash::from_bytes([3; 32]));
        let p = |i: u32, v: u64, l: Option<Hash>| Piece { lignee: l, outpoint: TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), i), valeur: v, creation: Some(1_000) };
        let toutes = vec![p(0, 300_000_000, Some(x)), p(1, 900_000_000, Some(y)), p(2, 700_000_000, Some(z)), p(3, 500_000_000, None), p(4, 100_000_000, Some(x)), p(5, 20_000_000, None), p(6, 800_000_000, Some(y))];
        let (dedans, dehors) = coffre::du_coffre(toutes.clone(), Some(x));
        let v = coffre::Vue { lignee: Some(x), hors_lignee: dehors.clone(), coeur: c.clone(), adresse: String::new(), pieces: dedans.clone(), now: 1_000 + 2 * c.periode as u64, etat: None };
        // Soldes et risque : X seulement (4 TKAS sur les 33,2 présents à l'adresse).
        assert_eq!(v.solde(), 400_000_000);
        assert_eq!(v.immediate(), 2 * c.capacite as u64, "deux pièces de X, chacune au plafond ; pas sept");
        assert_eq!(v.fenetre(0), 2 * c.capacite as u64);
        assert_eq!(v.hors_lignee.iter().map(|q| q.valeur).sum::<u64>(), 2_920_000_000);
        // Délai avant paiement : calculé sur X seulement (une grosse pièce de Y ne rend pas le paiement possible).
        assert_eq!(coffre::delai(&c, &dedans, 1_000, 350_000_000), None, "aucune pièce de X ne couvre 3,5 TKAS, même si Y en a 9");
        // Fermeture : la transaction ne dépense que les pièces de X ; Y, Z et les pièces sans lignée restent.
        let sas = Sas::pour(&c, x, lignee::FRAIS_MAX_DEFAUT).unwrap();
        let rt = pay_to_address_script(&address(&k(11)));
        let tx = tx_fermeture(&c, &sas, &coffre::du_coffre(toutes.clone(), Some(x)).0, &[], &rt, &k(1), 0).unwrap().unwrap();
        let depensees: Vec<u32> = tx.inputs.iter().map(|i| i.previous_outpoint.index).collect();
        assert_eq!(depensees, vec![0, 4], "seules les pièces de la lignée X sont fermées");
        // Ce qui reste est dit, en distinguant « sans lignée » (rapatriable) et « autres lignées » (pas touchées).
        let bilan = bilan_etrangeres(&dehors).unwrap();
        assert!(bilan.contains("2 pièce(s) sans lignée (5.2 KAS)") && bilan.contains("3 pièce(s) de 2 autre(s) lignée(s) (24 KAS)") && bilan.contains("n'y touche pas"), "{bilan}");
        assert_eq!(bilan_etrangeres(&[]), None);
        // Versement d'un dépôt : il ne vise qu'une pièce de X (le contrat refuserait de toute façon).
        assert!(dedans.iter().all(|q| q.lignee == Some(x)));
    }

    /// L1 : seules les pièces de la lignée sont le coffre.
    #[test]
    fn filtrage_par_lignee() {
        let (x, y) = (Hash::from_bytes([1; 32]), Hash::from_bytes([2; 32]));
        let p = |i: u32, l: Option<Hash>| Piece { lignee: l, outpoint: TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), i), valeur: 100_000_000, creation: Some(1) };
        let toutes = vec![p(0, Some(x)), p(1, None), p(2, Some(y)), p(3, Some(x))];
        let (dedans, dehors) = coffre::du_coffre(toutes.clone(), Some(x));
        assert_eq!((dedans.len(), dehors.len()), (2, 2));
        assert!(dedans.iter().all(|q| q.lignee == Some(x)) && dehors.iter().all(|q| q.lignee != Some(x)));
        // Coffre v0.7 (sans lignée) : comme avant, toutes les pièces de l'adresse.
        assert_eq!(coffre::du_coffre(toutes, None).0.len(), 4);
    }

    /// Reprise : le plus petit délai, un reste viable, des frais au-dessus du minimum de relais.
    #[test]
    fn reprise_preparee() {
        let c = coeur(2);
        let x = Hash::from_bytes([1; 32]);
        let rt = pay_to_address_script(&address(&k(11)));
        let p = |i: u32, v: u64, cr: u64| Piece { lignee: Some(x), outpoint: TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), i), valeur: v, creation: Some(cr) };
        let now = 100_000;
        // Deux pièces : la vieille est prête tout de suite, la jeune doit attendre.
        let ps = vec![p(0, 500_000_000, now - 5), p(1, 500_000_000, now - 50_000)];
        let (choisie, frais, attente) = preparer_reprise(&c, x, &ps, &rt, 100_000_000, now, &k(1)).unwrap();
        assert_eq!((choisie.outpoint.index, attente), (1, 0));
        let tx = lignee::build_retrait_partiel(&c, (choisie.outpoint, choisie.valeur), x, &rt, 100_000_000, frais, &k(1), None).unwrap();
        assert!(frais >= masse::frais_relais(&tx) && frais <= c.capacite as u64, "frais {frais} pour un minimum de {}", masse::frais_relais(&tx));
        assert_eq!(tx.inputs[0].sequence, c.attente(frais as i64));
        // La jeune seule : il faut attendre, et l'outil dit combien.
        let (_, f2, a2) = preparer_reprise(&c, x, &ps[..1], &rt, 100_000_000, now, &k(1)).unwrap();
        assert_eq!(a2, c.attente(f2 as i64) + MARGE - 5);
        // Tout reprendre, ou ne laisser qu'une miette : refusé, avec le maximum possible.
        let e = preparer_reprise(&c, x, &ps, &rt, 500_000_000 - plancher(), now, &k(1)).unwrap_err().to_string();
        assert!(e.contains("fermez le coffre"), "{e}");
        assert!(preparer_reprise(&c, x, &[], &rt, 1, now, &k(1)).is_err());
    }

    /// Fichier d'état perdu : la fiche de dépôt suffit à reconstruire le coffre, et rien d'autre
    /// qu'une fiche authentique de CES clés n'est accepté.
    #[test]
    fn reconstruction_depuis_la_fiche() {
        let c = coeur(2);
        let f = fiche_de(&c, genese(1), 1);
        let retour = address(&k(11)).to_string();
        let e = reconstruire(&f, &c.owner, &c.agent, Some(&retour)).unwrap();
        // L'état reconstruit redonne le même sas, la même fiche, et le bon nombre de pièces.
        assert_eq!(adresse_de(&vault_spk(&sas_de(&c, &e).unwrap().artifact().unwrap())).unwrap().to_string(), f.adresse_depot);
        assert_eq!((k_reel(&c, &e).unwrap(), e.attestation.as_deref(), e.retour.as_deref()), (1, Some(f.attestation.as_str()), Some(retour.as_str())));
        // Mauvaise adresse de retour, adresse de retour oubliée, fiche d'un autre agent, d'un autre
        // propriétaire, fiche signée par l'agent (sa propre lignée), fiche modifiée.
        assert!(reconstruire(&f, &c.owner, &c.agent, Some(&address(&k(12)).to_string())).unwrap_err().to_string().contains("adresse de retour"));
        assert!(reconstruire(&f, &c.owner, &c.agent, None).is_err());
        assert!(reconstruire(&f, &c.owner, &xonly(&k(3)), Some(&retour)).is_err());
        assert!(reconstruire(&f, &xonly(&k(9)), &c.agent, Some(&retour)).is_err());
        assert!(reconstruire(&fiche_de(&c, genese(7), 2), &c.owner, &c.agent, Some(&retour)).is_err(), "lignée de l'agent à la même adresse");
        assert!(reconstruire(&Fiche { lignee: hex::encode([5u8; 32]), ..f.clone() }, &c.owner, &c.agent, Some(&retour)).is_err());
    }

    /// Création sur-allouée : l'outil affiche le nombre RÉEL de pièces, pas celui des règles.
    #[test]
    fn nombre_reel_de_pieces_et_alerte() {
        let c = coeur(2);
        let g = Genese { valeurs: vec![300_000_000; 3], ..genese(1) };
        let x = lignee_recalculee(&c, &g).unwrap();
        let e = EtatCoeur { lignee: Some(x.to_string()), genese: Some(g.clone()), sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: hex::encode(&c.agent), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire: None };
        assert_eq!(k_reel(&c, &e).unwrap(), 3);
        let alerte = ecart_pieces(1, 3, c.capacite).expect("règles : 1 pièce ; réseau : 3");
        assert!(alerte.contains("3 pièce(s)") && alerte.contains("1.5 KAS"), "{alerte}");
        assert_eq!(ecart_pieces(3, 3, c.capacite), None);
        assert!(ecart_pieces(0, 1, c.capacite).is_none(), "règles sans nombre : une pièce");
        // Un fichier d'état qui annoncerait une pièce pour une lignée qui en a trois est refusé :
        // la lignée ne se recalcule pas.
        assert!(k_reel(&c, &EtatCoeur { genese: Some(Genese { valeurs: vec![300_000_000], ..g }), ..e }).is_err());
    }

    #[test]
    fn avertissement_selon_le_nombre_de_pieces() {
        let une = Regles::calculer(400_000_000, 36_000, 50_000_000).unwrap();
        assert_eq!(une.pieces, 1, "une pièce par défaut");
        assert!(avertissement_pieces(&une).starts_with("Une pièce"));
        let trois = Regles::calculer_k(400_000_000, 36_000, 50_000_000, Some(3)).unwrap();
        let texte = avertissement_pieces(&trois);
        assert!(texte.contains("multipliée par 3") && texte.contains("1.5 KAS") && texte.contains("définitif"), "{texte}");
    }

    /// Petits dépôts (console, carte « Adresse de dépôt ») : seuil, sélection, frais estimés, et
    /// contrôle avant le renvoi assisté (refus sans petit dépôt, refus si la trésorerie ne peut pas
    /// payer les frais).
    #[test]
    fn petits_depots_selection_et_controle() {
        let c = coeur(2);
        let g = genese(1);
        let x = lignee_recalculee(&c, &g).unwrap();
        let e = EtatCoeur { lignee: Some(x.to_string()), genese: Some(g), sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: Some(address(&k(11)).to_string()), capacite: c.capacite, periode: c.periode, agent: hex::encode(&c.agent), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire: None };
        let sas = sas_de(&c, &e).unwrap();
        assert_eq!(seuil_petits(&sas), 1_050_000, "environ 0,0105 KAS avec le plafond de frais par défaut");
        let op = |n: u8| TransactionOutpoint::new(kaspa_consensus_core::tx::TransactionId::from_bytes([n; 32]), 0);
        // confirmé et petit / non confirmé / au-dessus du seuil / un seul sompi
        let ds = vec![(op(1), 500_000, true), (op(2), 400_000, false), (op(3), 1_050_000, true), (op(4), 1, true)];
        assert_eq!(petits_de(&ds, seuil_petits(&sas)), vec![(op(1), 500_000), (op(4), 1)]);
        let p = petits_du_sas(&e, &k(1), &ds).unwrap();
        assert_eq!((p.nombre, p.sompi, p.seuil), (2, 500_001, 1_050_000));
        assert!(p.frais_estimes > 0 && p.frais_estimes < 10 * FEE, "frais estimés : {}", p.frais_estimes);
        // Mauvais propriétaire : l'adresse de dépôt ne se recalcule pas, rien n'est affiché à tort.
        assert!(petits_du_sas(&e, &k(9), &ds).is_err());
        // Aucun petit dépôt : refus, même avec une trésorerie pleine.
        let rien = petits_du_sas(&e, &k(1), &ds[2..3]).unwrap();
        assert_eq!((rien.nombre, rien.frais_estimes), (0, 0));
        let refus = controle_retour_petits(&rien, &[100_000_000_000]).unwrap_err();
        assert!(refus.contains("aucun petit dépôt"), "{refus}");
        // Trésorerie vide, ou trop petite pour l'exigence de `financer` : refus, avec le montant à prévoir.
        for treso in [vec![], vec![FEE], vec![10 * FEE], vec![FEE; 9]] {
            let refus = controle_retour_petits(&p, &treso).unwrap_err();
            assert!(refus.contains("trésorerie insuffisante"), "{treso:?} : {refus}");
        }
        // Assez dans la trésorerie : accepté (une pièce, ou plusieurs petites).
        assert!(controle_retour_petits(&p, &[12 * FEE]).is_ok());
        assert!(controle_retour_petits(&p, &[3 * FEE; 6]).is_ok());
        // Plus grosse pièce incapable de payer les frais à elle seule : refus.
        let cher = PetitsDepots { frais_estimes: 4 * FEE, ..p.clone() };
        assert!(controle_retour_petits(&cher, &[3 * FEE; 6]).is_err());
    }
}
