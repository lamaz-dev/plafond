//! Profil x402 « covenant-budget » (v0) : un agent paie un service x402 directement depuis
//! son coffre AgentBudget, sans portefeuille intermédiaire.
//!
//! Ce que le vendeur vérifie, et qu'aucun portefeuille d'agent classique ne permet :
//!   1. coffre authentique : le script du coffre, recompilé à partir de ses paramètres publics
//!      et du code source AgentBudget, correspond exactement à la sortie présente sur la chaîne ;
//!   2. solvabilité : le budget restant du coffre (lisible dans son état) couvre le prix,
//!      et le prix respecte le plafond par paiement — vérifié AVANT toute diffusion ;
//!   3. autorisation : la clé agent inscrite dans le coffre a signé ce paiement pour CETTE requête.
//!
//! Transport : en-têtes x402 v2 PAYMENT-REQUIRED / PAYMENT-SIGNATURE / PAYMENT-RESPONSE (base64 JSON).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use kaspa_addresses::{Address, Prefix};
use kaspa_consensus_core::tx::{Transaction, TransactionId, TransactionOutpoint};
use kaspa_txscript::{extract_script_pub_key_address, pay_to_address_script};
use kaspa_wrpc_client::prelude::*;
use secp256k1::{Keypair, Message, XOnlyPublicKey, schnorr::Signature};
use serde_json::{Value, json};
use tokio::runtime::Handle;

use crate::*;

const BINDING: &str = "kaspa-covenant-budget-v0";
const PROFILE: &str = "covenant-budget";
const NETWORK: &str = "kaspa:testnet-10";
const PORT: u16 = 8402;

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn h32(personal: &[u8], data: &[u8]) -> [u8; 32] {
    let h = blake2b_simd::Params::new().hash_length(32).personal(personal).hash(data);
    h.as_bytes().try_into().unwrap()
}

fn request_hash(method: &str, url: &str) -> String {
    hex::encode(h32(b"x402cov-request", format!("{method} {url}").as_bytes()))
}

fn auth_digest(txid: &str, req_hash: &str, pay_to: &str, amount: &str, expires_at: u64) -> [u8; 32] {
    h32(b"x402cov-auth-v0", format!("{txid}|{req_hash}|{pay_to}|{amount}|{expires_at}").as_bytes())
}

// ---------------------------------------------------------------------------------------------
// Vendeur
// ---------------------------------------------------------------------------------------------

struct Offer {
    path: &'static str,
    price: u64,
    content: &'static str,
}

const OFFERS: [Offer; 2] = [
    Offer { path: "/meteo-kaspa", price: 20_000_000, content: "Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas." },
    Offer { path: "/rapport-premium", price: 100_000_000, content: "Rapport premium (ne devrait jamais être servi à ce coffre)." },
];

fn requirement(offer: &Offer, pay_to: &Address) -> Value {
    json!({
        "scheme": "exact",
        "network": NETWORK,
        "amount": offer.price.to_string(),
        "asset": "KAS",
        "payTo": pay_to.to_string(),
        "maxTimeoutSeconds": 60,
        "extra": {
            "binding": BINDING,
            "profile": PROFILE,
            "paymentFlow": "upfront",
            "finality": "accepted",
            "vaultTemplate": "plafond-coeur-v0.6"
        }
    })
}

fn payment_required(url: &str, offer: &Offer, pay_to: &Address, error: &str) -> String {
    let pr = json!({ "x402Version": 2, "error": error, "resource": { "url": url }, "accepts": [requirement(offer, pay_to)] });
    B64.encode(pr.to_string())
}

/// Appel au nœud avec relances : un nœud public peut couper la connexion WebSocket un instant
/// (observé sur testnet-10, essai 9). Lectures seulement ; la diffusion n'est jamais relancée ici.
macro_rules! relance {
    ($call:expr) => {{
        let mut essai = 0;
        loop {
            match $call.await {
                Ok(v) => break Ok(v),
                Err(_) if essai < 3 => {
                    essai += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                }
                Err(e) => break Err(format!("nœud injoignable après {} essais : {e}", essai + 1)),
            }
        }
    }};
}

/// Paiement décodé et contrôlé sans réseau (étapes a à c bis, puis recompilation du script).
struct Prepare {
    pub tx: Transaction,
    pub txid: String,
    pub price: i64,
    pub coeur: crate::coeur::Coeur,
    pub spk: kaspa_consensus_core::tx::ScriptPublicKey,
    pub vault_addr: Address,
    pub outpoint: TransactionOutpoint,
    /// Lignée annoncée du coffre (v0.9.2) : la pièce dépensée doit la porter (L1).
    pub lignee: Option<kaspa_consensus_core::Hash>,
}

/// Étapes a à c bis (forme, prix, plafond, autorisation de l'agent) puis recompilation du script :
/// rien ne passe par le réseau. Testable hors ligne.
fn preparer(url: &str, offer: &Offer, pay_to: &Address, payload_b64: &str) -> Result<Prepare, String> {
    let raw = B64.decode(payload_b64).map_err(|_| "en-tête PAYMENT-SIGNATURE illisible")?;
    let pl: Value = serde_json::from_slice(&raw).map_err(|_| "charge utile JSON invalide")?;
    if pl["accepted"] != requirement(offer, pay_to) {
        return Err("conditions acceptées différentes de l'offre".into());
    }
    let p = &pl["payload"];
    if p["type"] != "covenant-budget-transaction" {
        return Err("type de paiement non pris en charge".into());
    }

    // Ordre des contrôles (R12) : d'abord tout ce qui ne coûte rien (forme, prix, plafond,
    // signature de l'agent), ensuite seulement la recompilation et les appels au nœud.

    // a. Paramètres annoncés (lecture seule) : cœur v0.6, quatre paramètres publics.
    let publics: crate::coeur::Publics = serde_json::from_value(p["vault"]["params"].clone()).map_err(|_| "paramètres du coffre invalides")?;
    let txid_in = p["vault"]["outpoint"]["txid"].as_str().ok_or("outpoint manquant")?;
    let index_in = p["vault"]["outpoint"]["index"].as_u64().ok_or("outpoint manquant")? as u32;
    if pl["accepted"]["asset"].as_str() != Some("KAS") {
        return Err("la monnaie de l'offre n'est pas le KAS".into());
    }
    // b. Transaction : dépense bien cette pièce du coffre et paie exactement le prix au vendeur.
    let tx_bytes = hex::decode(p["transaction"].as_str().ok_or("transaction manquante")?).map_err(|_| "transaction illisible")?;
    let mut tx: Transaction = borsh::from_slice(&tx_bytes).map_err(|_| "transaction non décodable")?;
    tx.finalize();
    let txid = tx.id().to_string();
    // Entrée fournie par le client : aucune conversion ne doit pouvoir faire planter le serveur.
    let txid_bytes: [u8; 32] = hex::decode(txid_in).ok().and_then(|v| v.try_into().ok()).ok_or("outpoint invalide")?;
    let expected_in = TransactionOutpoint::new(TransactionId::from_bytes(txid_bytes), index_in);
    if tx.inputs.len() != 1 || tx.inputs[0].previous_outpoint != expected_in || tx.outputs.len() != 2 {
        return Err("transaction mal formée pour ce profil".into());
    }
    // Budget de calcul de l'entrée du coffre : au moins ce que coûte un paiement (11 unités mesurées).
    if tx.inputs[0].compute_commit.compute_budget().unwrap_or(0) < 11 {
        return Err("budget de calcul de l'entrée insuffisant pour un paiement depuis le coffre".into());
    }
    if tx.outputs[0].script_public_key != pay_to_address_script(pay_to) || tx.outputs[0].value != offer.price {
        return Err("la sortie 0 ne paie pas exactement le prix au vendeur".into());
    }
    // F2 (note Red Team du 28 nov. 2026) : le contrat ne l'interdit pas, c'est au vendeur de le
    // voir. La pièce reçue doit être une pièce ordinaire : une pièce marquée d'un identifiant de
    // lignée pourrait ne pas apparaître dans son portefeuille.
    if tx.outputs[0].covenant.is_some() {
        return Err("la sortie payée au vendeur porte un identifiant de lignée : paiement refusé".into());
    }

    // c. Plafond par paiement : la capacité du coffre (frais compris).
    let price = offer.price as i64;
    if price >= publics.capacite {
        return Err(format!(
            "refusé avant diffusion : prix {} TKAS ≥ plafond par paiement du coffre ({} TKAS, frais compris)",
            price as f64 / 1e8,
            publics.capacite as f64 / 1e8
        ));
    }
    // c bis. Autorisation de la requête par la clé agent inscrite dans le coffre.
    let a = &p["authorization"];
    let expires = a["expiresAt"].as_u64().ok_or("expiration manquante")?;
    if expires < now_unix() {
        return Err("autorisation expirée".into());
    }
    let req_hash = request_hash("GET", url);
    if p["requestHash"].as_str() != Some(req_hash.as_str()) {
        return Err("paiement destiné à une autre requête".into());
    }
    let digest = auth_digest(&txid, &req_hash, &pay_to.to_string(), &offer.price.to_string(), expires);
    let agent_pk = XOnlyPublicKey::from_slice(&hex::decode(&publics.agent).map_err(|_| "clé agent invalide")?).map_err(|_| "clé agent invalide")?;
    let sig = Signature::from_slice(&hex::decode(a["signature"].as_str().unwrap_or("")).unwrap_or_default()).map_err(|_| "signature invalide")?;
    secp256k1::SECP256K1
        .verify_schnorr(&sig, &Message::from_digest(digest), &agent_pk)
        .map_err(|_| "autorisation : signature de l'agent invalide")?;
    println!("[VENDEUR] autorisation valide : signée par la clé agent du coffre pour cette requête");

    // d. Coffre authentique : script recompilé (mis en cache) à partir des quatre paramètres. Le
    // script ne change jamais : l'adresse EST l'identité du coffre, sans lignée à suivre.
    let coeur = publics.coeur().map_err(|e| format!("paramètres du coffre refusés : {e}"))?;
    let lignee = publics.lignee().map_err(|e| format!("paramètres du coffre refusés : {e}"))?;
    let spk = cached_spk(&publics)?;
    if tx.outputs[1].script_public_key != spk {
        return Err("la sortie 1 ne revient pas au coffre".into());
    }
    // Coffre à lignée : le reste doit rester dans la lignée annoncée (le réseau le refuserait sinon).
    if tx.outputs[1].covenant.map(|b| (b.covenant_id, b.authorizing_input)) != lignee.map(|x| (x, 0)) {
        return Err("la sortie 1 ne reste pas dans la lignée du coffre".into());
    }
    let vault_addr = extract_script_pub_key_address(&spk, Prefix::Testnet).map_err(|_| "adresse de coffre invalide")?;
    Ok(Prepare { tx, txid, price, coeur, spk, vault_addr, outpoint: expected_in, lignee })
}

/// La pièce du coffre telle que le nœud la voit.
struct PieceVue {
    pub valeur: u64,
    pub spk: kaspa_consensus_core::tx::ScriptPublicKey,
    /// `u64::MAX` : pas encore confirmée.
    pub block_daa: u64,
    /// Lignée portée par la pièce, lue sur le nœud.
    pub lignee: Option<kaspa_consensus_core::Hash>,
}

/// Étapes d et e sur ce que le nœud a renvoyé : la pièce existe à l'adresse du coffre, confirmée,
/// et son âge couvre la dépense annoncée par la transaction. Testable hors ligne.
fn controler(p: &Prepare, piece: Option<&PieceVue>, now: u64) -> Result<(), String> {
    let Some(v) = piece.filter(|v| v.spk == p.spk) else {
        return Err("coffre non authentique : aucune pièce de coffre Plafond avec ces paramètres n'existe sur la chaîne".into());
    };
    // L1 : un coffre à lignée s'identifie par son adresse ET sa lignée. Une pièce d'une autre
    // lignée à la même adresse (ou sans lignée) n'est pas ce coffre.
    if p.lignee.is_some() && v.lignee != p.lignee {
        return Err("coffre non authentique : cette pièce ne porte pas la lignée annoncée du coffre".into());
    }
    if v.block_daa == u64::MAX {
        return Err("pièce du coffre pas encore confirmée".into());
    }
    let age = now.saturating_sub(v.block_daa);
    let spent = v.valeur as i64 - p.tx.outputs[1].value as i64; // prix + frais
    if spent < p.price || spent > p.coeur.capacite {
        return Err("dépense de la transaction hors des limites du coffre".into());
    }
    let exige = p.coeur.attente(spent);
    let seq = p.tx.inputs[0].sequence;
    if seq & (1 << 63) != 0 || (seq & 0xffff_ffff) < exige {
        return Err("délai annoncé insuffisant : le réseau refuserait ce paiement".into());
    }
    if exige > age {
        return Err(format!("refusé avant diffusion : budget pas encore disponible (encore {} s)", (exige - age) / 10 + 1));
    }
    Ok(())
}

/// Vérifie un paiement covenant-budget, le diffuse et attend son acceptation par le réseau.
async fn verify_and_settle(rpc: &KaspaRpcClient, url: &str, offer: &Offer, pay_to: &Address, payload_b64: &str) -> Result<Value, String> {
    let p = preparer(url, offer, pay_to, payload_b64)?;
    let utxos = relance!(rpc.get_utxos_by_addresses(vec![p.vault_addr.clone()]))?;
    let vault_utxo = utxos.iter().find(|u| TransactionOutpoint::from(u.outpoint.clone()) == p.outpoint);
    let vue = vault_utxo.map(|u| PieceVue { valeur: u.utxo_entry.amount, spk: u.utxo_entry.script_public_key.clone(), block_daa: u.utxo_entry.block_daa_score, lignee: u.utxo_entry.covenant_id });
    let now = relance!(rpc.get_block_dag_info())?.virtual_daa_score;
    controler(&p, vue.as_ref(), now)?;
    println!("[VENDEUR] coffre authentique et solvable : script Plafond recompilé = pièce on-chain");
    let (tx, txid) = (p.tx, p.txid);
    let payeur = p.vault_addr.to_string();

    // f. Diffusion puis attente de l'acceptation par le réseau.
    rpc.submit_transaction(crate::garde_diffusion(&tx).map_err(|e| e.to_string())?, false).await.map_err(|e| format!("rejetée par le réseau : {e}"))?;
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let paid = relance!(rpc.get_utxos_by_addresses(vec![pay_to.clone()]))?;
        if paid.iter().any(|u| u.outpoint.transaction_id.to_string() == txid && u.outpoint.index == 0) {
            println!("[VENDEUR] paiement accepté par le réseau : {}", explorer(&txid));
            return Ok(json!({
                "success": true,
                "transaction": txid,
                "network": NETWORK,
                "payer": payeur,
                "amount": offer.price.to_string(),
                "extensions": { "kaspa": { "binding": BINDING, "profile": PROFILE, "finality": "accepted", "paymentOutputIndex": 0 } }
            }));
        }
    }
    Err("paiement diffusé mais pas encore accepté après 30 s".into())
}

/// Cache des scripts déjà recompilés (protège le vendeur contre un déluge de fausses demandes).
fn cached_spk(params: &crate::coeur::Publics) -> Result<kaspa_consensus_core::tx::ScriptPublicKey, String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, kaspa_consensus_core::tx::ScriptPublicKey>>> = OnceLock::new();
    let key = serde_json::to_string(params).map_err(|_| "paramètres invalides")?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(spk) = cache.lock().unwrap().get(&key) {
        return Ok(spk.clone());
    }
    let artifact = params.artifact().map_err(|e| format!("recompilation impossible : {e}"))?;
    let spk = vault_spk(&artifact);
    let mut c = cache.lock().unwrap();
    if c.len() > 10_000 {
        c.clear();
    }
    c.insert(key, spk.clone());
    Ok(spk)
}

fn serve(handle: Handle, pay_to: Address) {
    serve_sur(handle, pay_to, PORT)
}

fn serve_sur(handle: Handle, pay_to: Address, port: u16) {
    let server = tiny_http::Server::http(("127.0.0.1", port)).expect("port du vendeur");
    let rpc = handle.block_on(connect()).expect("connexion du vendeur");
    servir_vendeur(&server, &pay_to, |url, offer, sig| handle.block_on(verify_and_settle(&rpc, url, offer, &pay_to, sig)));
}

/// Boucle du vendeur de démonstration. P20 : elle passe par le même sas que la console, le routeur et
/// la passerelle (src/entree.rs) : un client muet ou lent ne la fige plus.
fn servir_vendeur(server: &tiny_http::Server, pay_to: &Address, mut regler: impl FnMut(&str, &Offer, &str) -> Result<Value, String>) {
    let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(PORT);
    crate::entree::boucle(server, 16 * 1024, crate::entree::sans_priorite, |req, _corps| -> Option<()> {
        let path = req.url().to_string();
        let url = format!("http://127.0.0.1:{port}{path}");
        let Some(offer) = OFFERS.iter().find(|o| o.path == path) else {
            crate::entree::repondre(req, tiny_http::Response::from_string("introuvable").with_status_code(404));
            return None;
        };
        let sig = req.headers().iter().find(|h| h.field.equiv("PAYMENT-SIGNATURE")).map(|h| h.value.to_string());
        let header = |k: &str, v: String| tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap();
        let resp = match sig {
            None => {
                println!("[VENDEUR] {} : paiement requis ({} TKAS)", pour_terminal(&path), offer.price as f64 / 1e8);
                tiny_http::Response::from_string("paiement requis")
                    .with_status_code(402)
                    .with_header(header("PAYMENT-REQUIRED", payment_required(&url, offer, pay_to, "payment required")))
            }
            Some(sig) => match regler(&url, offer, &sig) {
                Ok(settlement) => tiny_http::Response::from_string(offer.content)
                    .with_status_code(200)
                    .with_header(header("PAYMENT-RESPONSE", B64.encode(settlement.to_string()))),
                Err(reason) => {
                    println!("[VENDEUR] {} : {}", pour_terminal(&path), pour_terminal(&reason));
                    tiny_http::Response::from_string(reason.clone())
                        .with_status_code(402)
                        .with_header(header("PAYMENT-REQUIRED", payment_required(&url, offer, pay_to, &reason)))
                }
            },
        };
        crate::entree::repondre(req, resp);
        None
    });
}

// ---------------------------------------------------------------------------------------------
// Agent
// ---------------------------------------------------------------------------------------------

/// Résultat d'un achat de l'agent, renvoyé par le routeur.
pub struct Achat {
    pub statut: u16,
    pub contenu: String,
    pub montant: i64,
    pub txid: Option<String>,
    pub refus: Option<String>,
}

impl Achat {
    fn refus(montant: i64, raison: impl Into<String>) -> Self {
        Achat { statut: 402, contenu: String::new(), montant, txid: None, refus: Some(raison.into()) }
    }
}

/// Achat normal (contrôles locaux actifs), pour le routeur. `max` : plafond par requête choisi par l'appelant.
pub fn acheter(handle: &Handle, owner_pk: &[u8], agent: &Keypair, url: &str, max: Option<i64>) -> Res<Achat> {
    agent_buy(handle, owner_pk, agent, url, Mode::Normal, max)
}

/// Vendeur de démonstration, lancé dans un fil à part.
pub fn lancer_vendeur(handle: Handle, pay_to: Address) {
    std::thread::spawn(move || serve(handle, pay_to));
}

#[derive(PartialEq)]
enum Mode {
    Normal,
    IgnoreLocalChecks,
    FakeVault,
}

/// Activé par le routeur hors démo : le client HTTP refuse toute adresse interne AU MOMENT DE LA
/// CONNEXION (et pas seulement lors du contrôle préalable), ce qui ferme le « DNS rebinding ».
pub static BLOQUER_INTERNE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Taille maximale d'une réponse de vendeur lue en mémoire.
pub const REPONSE_MAX: u64 = 1024 * 1024;

fn client_http() -> ureq::Agent {
    client_http_delai(Duration::from_secs(30))
}

/// Délai TOTAL de la requête, lecture du corps comprise : un vendeur qui répond goutte à goutte
/// (« slowloris » inversé) ne peut pas bloquer l'agent au-delà.
fn client_http_delai(total: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(5))
        .timeout(total)
        .resolver(|cible: &str| -> std::io::Result<Vec<std::net::SocketAddr>> {
            use std::net::ToSocketAddrs;
            let adresses: Vec<_> = cible.to_socket_addrs()?.collect();
            if BLOQUER_INTERNE.load(std::sync::atomic::Ordering::Relaxed) && (adresses.is_empty() || adresses.iter().any(|a| crate::routeur::ip_interne(a.ip()))) {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "adresse interne refusée"));
            }
            Ok(adresses)
        })
        .build()
}

/// P17 : texte venu d'un vendeur ou d'un agent, rendu inoffensif pour le terminal : caractères de
/// contrôle (séquences d'échappement, retour chariot, saut de ligne) et de mise en forme invisibles
/// (inversion du sens d'écriture) remplacés, longueur bornée. Seul l'affichage change : le contenu
/// rendu à l'agent et le journal (JSON) restent tels quels.
pub(crate) fn pour_terminal(texte: &str) -> String {
    const MAX: usize = 300;
    let invisible = |c: char| c.is_control() || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}');
    let mut sortie: String = texte.chars().take(MAX).map(|c| if invisible(c) { '\u{FFFD}' } else { c }).collect();
    if texte.chars().nth(MAX).is_some() {
        sortie.push('…');
    }
    sortie
}

/// Lit une réponse en refusant tout ce qui dépasse REPONSE_MAX.
fn lire_borne(r: ureq::Response) -> Res<String> {
    use std::io::Read;
    let mut buf = Vec::new();
    r.into_reader().take(REPONSE_MAX + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > REPONSE_MAX {
        return Err("réponse du vendeur trop volumineuse".into());
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Lit l'offre 402 d'un vendeur et la contrôle AVANT tout paiement : liaison covenant-budget, réseau
/// annoncé = le nôtre, montant entier strictement positif, adresse `payTo` du réseau de test. Une adresse
/// du réseau principal (ou d'un autre réseau) est refusée ici, quel que soit ce que le vendeur annonce.
fn offre_du_vendeur(challenge_b64: &str) -> Res<(Value, i64, Address)> {
    let pr: Value = serde_json::from_slice(&B64.decode(challenge_b64.trim())?)?;
    let req = pr["accepts"].as_array().and_then(|a| a.iter().find(|r| r["extra"]["binding"] == BINDING)).ok_or("aucune offre covenant-budget")?.clone();
    if req["network"].as_str() != Some(NETWORK) {
        return Err(format!("offre refusée : réseau annoncé différent de {NETWORK}").into());
    }
    let amount: i64 = req["amount"].as_str().unwrap_or("0").parse().map_err(|_| "offre refusée : montant illisible")?;
    if amount <= 0 {
        return Err("offre refusée : montant nul ou négatif".into());
    }
    let pay_to = crate::adresse_reseau_de_test(req["payTo"].as_str().unwrap_or(""), "payTo du vendeur")?;
    Ok((req, amount, pay_to))
}

/// Frais d'un achat x402 : ceux de `coffre::payer` (au plus le quart du prix pour un coffre à
/// destinataire imposé, cœur v0.11 ; sinon FEE).
fn frais_achat(coeur: &crate::coeur::Coeur, amount: u64) -> u64 {
    coffre::frais_de_paiement(coeur, amount)
}

/// Transaction d'achat de l'agent. Si l'outil refuse de la construire (agent tricheur des tests),
/// elle est construite quand même avec l'âge réel de la pièce : le vendeur et le réseau tranchent.
#[allow(clippy::too_many_arguments)]
fn tx_achat(coeur: &crate::coeur::Coeur, art: &SilAbiArtifact, lignee: Option<kaspa_consensus_core::Hash>, piece: &coffre::Piece, dest: kaspa_consensus_core::tx::ScriptPublicKey, amount: u64, now: u64, agent: &Keypair) -> Res<Transaction> {
    let frais = frais_achat(coeur, amount);
    coffre::tx_payer(coeur, art, lignee, piece, dest.clone(), amount, frais, agent, None).or_else(|_| {
        coffre::tx_payer(&crate::coeur::Coeur { capacite: i64::MAX / (coeur.periode + 1), ..coeur.clone() }, art, lignee, piece, dest, amount, frais, agent, Some(now.saturating_sub(piece.creation.unwrap_or(now)).min(u32::MAX as u64)))
    })
}

fn agent_buy(handle: &Handle, owner_pk: &[u8], agent: &Keypair, url: &str, mode: Mode, max: Option<i64>) -> Res<Achat> {
    println!("\n[AGENT] GET {}", pour_terminal(&crate::routeur::url_journal(url)));
    let http = client_http();
    let challenge = match http.get(url).call() {
        Err(ureq::Error::Status(402, r)) => r.header("PAYMENT-REQUIRED").ok_or("402 sans PAYMENT-REQUIRED")?.to_string(),
        Ok(r) => return Ok(Achat { statut: r.status(), contenu: lire_borne(r)?, montant: 0, txid: None, refus: None }),
        // R68 : le message d'erreur du client HTTP cite l'URL complète, paramètres compris (ils peuvent
        // porter un secret) ; on n'en garde que la nature de l'échec.
        Err(ureq::Error::Status(code, _)) => return Err(format!("requête : le vendeur a répondu {code}").into()),
        Err(ureq::Error::Transport(t)) => return Err(format!("requête : {}", t.kind()).into()),
    };
    let (req, amount, pay_to) = offre_du_vendeur(&challenge)?;
    println!("[AGENT] 402 reçu : {} TKAS à payer à {}", amount as f64 / 1e8, pay_to);

    if let Some(m) = max {
        if amount > m {
            println!("[AGENT] je refuse : prix supérieur au plafond de cette requête");
            return Ok(Achat::refus(amount, format!("prix {amount} sompi supérieur au plafond demandé ({m})")));
        }
    }
    let rpc = handle.block_on(connect())?;
    let vue = handle.block_on(coffre::vue(&rpc, owner_pk, &xonly(agent)));
    handle.block_on(liberer(&rpc))?;
    let vue = vue?;
    let spent = amount as u64 + frais_achat(&vue.coeur, amount as u64);
    // Cœur v0.11 : le réseau refuserait tout autre bénéficiaire que le destinataire imposé ; l'agent
    // le dit avant de signer quoi que ce soit (même règle que `payer`).
    if let Some(d) = vue.coeur.destinataire {
        if mode == Mode::Normal && crate::sequestre::spk_hash(&pay_to_address_script(&pay_to)) != d {
            let adr = vue.etat.as_ref().and_then(|e| e.destinataire.clone()).unwrap_or_default();
            println!("[AGENT] je refuse moi-même : ce coffre ne peut payer que son destinataire imposé ({adr})");
            return Ok(Achat::refus(amount, format!("refusé localement : ce coffre ne peut payer que son destinataire imposé ({adr})")));
        }
    }
    // Chaos réseau : un paiement déjà remis pour cette même requête, resté sans issue constatée
    // (vendeur muet, refus après remise, réorganisation). Jamais de second paiement sur une autre
    // pièce tant que le premier peut encore être inscrit.
    let requete = format!("x402:{}:{}:{}", request_hash("GET", url), pay_to, amount);
    let chemin = coffre::chemin_en_cours();
    let precedent = (mode == Mode::Normal).then(|| coffre::en_cours_lire(&chemin).into_iter().find(|r| r.requete == requete)).flatten();
    let (reservee, decision) = decider_precedent(precedent.as_ref(), &vue.pieces);
    if let Some(refus) = decision {
        coffre::en_cours_oublier(&chemin, &requete);
        println!("[AGENT] {refus}");
        return Ok(Achat::refus(amount, refus));
    }
    let prete = match &reservee {
        Some(k) => vue.pieces.iter().find(|p| format!("{}:{}", p.outpoint.transaction_id, p.outpoint.index) == *k).filter(|p| coffre::piece_prete(&vue.coeur, std::slice::from_ref(*p), vue.now, spent).is_some()),
        None => coffre::piece_prete(&vue.coeur, &vue.pieces, vue.now, spent),
    };
    if let (Some(r), None) = (&precedent, prete) {
        let raison = format!("le paiement {} déjà remis pour cette requête peut encore être inscrit et sa pièce n'est pas prête : pas de second paiement", r.txid);
        println!("[AGENT] {raison}");
        return Ok(Achat::refus(amount, raison));
    }
    let piece = match (&mode, prete) {
        (_, Some(p)) => p.clone(),
        (&Mode::Normal, None) => {
            let attente = coffre::delai(&vue.coeur, &vue.pieces, vue.now, spent).map(|d| format!(" (disponible dans {} s)", d / 10 + 1)).unwrap_or_default();
            println!("[AGENT] je refuse moi-même : prix hors du budget disponible de mon coffre{attente}");
            return Ok(Achat::refus(amount, format!("hors du budget du coffre : plafond par paiement ou budget disponible dépassé{attente}")));
        }
        (_, None) => vue.pieces.iter().filter(|p| p.creation.is_some()).max_by_key(|p| p.valeur).cloned().ok_or("aucune pièce confirmée dans le coffre")?,
    };
    if mode == Mode::Normal && spent as i64 > vue.coeur.capacite {
        println!("[AGENT] je refuse moi-même : prix au-delà du plafond par paiement");
        return Ok(Achat::refus(amount, "hors du budget du coffre : plafond par paiement dépassé"));
    }
    let art = vue.art()?;
    let tx = tx_achat(&vue.coeur, &art, vue.lignee, &piece, pay_to_address_script(&pay_to), amount as u64, vue.now, agent)?;
    let mut params = vue.publics();
    if mode == Mode::FakeVault {
        params.capacite *= 100; // l'agent ment sur son budget
        println!("[AGENT] (test) j'annonce un faux coffre avec un budget 100 fois plus grand");
    }
    let outpoint = json!({ "txid": piece.outpoint.transaction_id.to_string(), "index": piece.outpoint.index });
    let txid = tx.id().to_string();
    let req_hash = request_hash("GET", url);
    let expires = now_unix() + 60;
    let digest = auth_digest(&txid, &req_hash, &pay_to.to_string(), &amount.to_string(), expires);
    let sig = agent.sign_schnorr(Message::from_digest(digest));
    let payload = json!({
        "x402Version": 2,
        "accepted": req,
        "payload": {
            "type": "covenant-budget-transaction",
            "profile": PROFILE,
            "transaction": hex::encode(borsh::to_vec(&tx)?),
            "vault": { "params": params, "outpoint": outpoint },
            "requestHash": req_hash,
            "authorization": { "version": "x402cov-auth-v0", "expiresAt": expires, "signature": hex::encode(sig.as_ref()) }
        }
    });
    println!("[AGENT] paiement signé depuis le coffre, envoi au vendeur");
    // Noté avant la remise : à partir d'elle, le vendeur détient une transaction valable (R64).
    if mode == Mode::Normal {
        coffre::en_cours_noter(&chemin, coffre::en_cours_de(&tx, requete.clone())?)?;
    }
    let achat = conclure(http.get(url).set("PAYMENT-SIGNATURE", &B64.encode(payload.to_string())).call(), amount, &txid);
    if achat.refus.is_none() {
        coffre::en_cours_oublier(&chemin, &requete);
    }
    Ok(achat)
}

/// Un paiement déjà remis pour la même requête (`precedent`), lu sur les pièces du coffre :
/// (pièce à réutiliser obligatoirement, refus à rendre sans rien signer).
fn decider_precedent(precedent: Option<&coffre::EnCours>, pieces: &[coffre::Piece]) -> (Option<String>, Option<String>) {
    let Some(r) = precedent else { return (None, None) };
    match coffre::sort_de(r, pieces) {
        coffre::Sort::EnAttente => (Some(r.entree.clone()), None),
        coffre::Sort::Inscrit => (None, Some(format!("le paiement {} remis pour cette requête a été inscrit : le vendeur est payé, pas de second paiement (contenu à réclamer au vendeur)", r.txid))),
        coffre::Sort::Inconnu => (None, Some(format!("issue inconnue du paiement {} remis pour cette requête (sa pièce a été dépensée) : vérifier avant de racheter ; la requête suivante paiera", r.txid))),
    }
}

/// Issue d'un achat une fois le paiement signé REMIS au vendeur (R64). À partir de là, le vendeur
/// détient une transaction valable : quoi qu'il réponde (ou ne réponde pas), le paiement a pu
/// partir. L'issue n'est donc jamais une erreur passagère que l'appelant pourrait rejouer : c'est
/// soit un achat (contenu reçu), soit un refus, enregistré comme tel par le routeur sous la clé
/// d'idempotence. Sinon une même clé pourrait payer deux fois (réponse perdue, reçu illisible).
fn conclure(reponse: Result<ureq::Response, ureq::Error>, amount: i64, txid: &str) -> Achat {
    let incertain = |raison: &str| {
        println!("[AGENT] ⚠ issue incertaine après remise du paiement : {raison}");
        Achat::refus(amount, format!("issue incertaine après remise du paiement au vendeur ({raison}) : la transaction {txid} a pu être diffusée, vérifier avant de racheter"))
    };
    match reponse {
        Ok(r) => {
            let statut = r.status();
            // Reçu du vendeur : indicatif. S'il est absent ou illisible, on garde la transaction signée.
            let recu = r.header("PAYMENT-RESPONSE").and_then(|h| B64.decode(h).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            let Ok(content) = lire_borne(r) else { return incertain("réponse du vendeur illisible ou trop volumineuse") };
            println!("[AGENT] ✅ contenu reçu : « {} »", pour_terminal(&content));
            // P4 : la transaction notée (journal d'audit, lien vers l'explorateur, réponse à l'agent) est
            // celle que CET outil a signée, jamais celle que le vendeur annonce dans son reçu : un
            // vendeur pouvait y faire écrire n'importe quel texte à la place de la vraie transaction.
            let tx = txid.to_string();
            if recu.as_ref().and_then(|s| s["transaction"].as_str()).is_some_and(|annonce| annonce != txid) {
                println!("[AGENT] ⚠ le reçu du vendeur annonce une autre transaction que celle signée : ignoré");
            }
            println!("[AGENT] reçu de paiement : transaction {tx}");
            Achat { statut, contenu: content, montant: amount, txid: Some(tx), refus: None }
        }
        Err(ureq::Error::Status(402, r)) => {
            let raison = lire_borne(r).unwrap_or_default();
            println!("[AGENT] ❌ refusé par le vendeur : {}", pour_terminal(&raison));
            Achat::refus(amount, format!("refusé par le vendeur : {raison}"))
        }
        Err(ureq::Error::Status(code, _)) => incertain(&format!("le vendeur a répondu {code}")),
        Err(_) => incertain("pas de réponse du vendeur"),
    }
}

/// Démo complète sur le testnet-10 : un vendeur x402 local et trois achats de l'agent.
pub async fn demo(owner: &Keypair, agent: &Keypair) -> Res<()> {
    let handle = Handle::current();
    let pay_to = address(&payee(owner));
    println!("Vendeur de démo sur http://127.0.0.1:{PORT}, paiements reçus sur {pay_to}");
    let h = handle.clone();
    std::thread::spawn(move || serve(h, pay_to));
    // Coffre à vendeur fixé (cœur v0.11) : un second vendeur, à une autre adresse, pour le scénario A.
    let fixe = coffre::coeur_de(&xonly(owner), &xonly(agent)).map(|c| c.destinataire.is_some()).unwrap_or(false);
    if fixe {
        let autre = blake2b_simd::Params::new().hash_length(32).personal(b"vault-payee-2").hash(&owner.secret_bytes());
        let autre = address(&Keypair::from_seckey_slice(secp256k1::SECP256K1, autre.as_bytes())?);
        println!("Second vendeur sur http://127.0.0.1:{}, paiements attendus sur {autre} (pas le vendeur fixé)", PORT + 1);
        let h2 = handle.clone();
        std::thread::spawn(move || serve_sur(h2, autre, PORT + 1));
    }
    tokio::time::sleep(Duration::from_secs(3)).await;

    let (o, a) = (xonly(owner), *agent);
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let h = Handle::current();
        let base = format!("http://127.0.0.1:{PORT}");
        if fixe {
            let autre = format!("http://127.0.0.1:{}", PORT + 1);
            println!("\n=== Scénario A : un autre vendeur (coffre à vendeur fixé), l'agent refuse avant de signer ===");
            agent_buy(&h, &o, &a, &format!("{autre}/meteo-kaspa"), Mode::Normal, None).map_err(|e| e.to_string())?;
            // Forcé au-delà de l'outil, le même paiement est refusé par le réseau : essai `payer --vers
            // <autre> --sans-verif` du 7 déc. 2026 (32564b9b…). L'outil refuse même de construire cette
            // transaction depuis le routeur x402.
        }
        println!("\n=== Scénario 1 : achat normal, payé directement depuis le coffre ===");
        if let Err(e) = agent_buy(&h, &o, &a, &format!("{base}/meteo-kaspa"), Mode::Normal, None) {
            println!("[DÉMO] scénario 1 interrompu : {e}");
        }
        println!("\n=== Scénario 2 : prix au-dessus du plafond, le vendeur refuse avant toute diffusion ===");
        if let Err(e) = agent_buy(&h, &o, &a, &format!("{base}/rapport-premium"), Mode::IgnoreLocalChecks, None) {
            println!("[DÉMO] scénario 2 interrompu : {e}");
        }
        println!("\n=== Scénario 3 : l'agent présente un faux coffre, le vendeur le démasque ===");
        if let Err(e) = agent_buy(&h, &o, &a, &format!("{base}/meteo-kaspa"), Mode::FakeVault, None) {
            println!("[DÉMO] scénario 3 interrompu : {e}");
        }
        Ok(())
    })
    .await??;
    Ok(())
}

#[cfg(test)]
mod vendeurs_malveillants {
    /// P20 : le vendeur de démonstration gardait l'ancienne boucle : un client qui annonce un corps
    /// sans l'envoyer le figeait. Il passe maintenant par le sas commun.
    #[test]
    fn p20_vendeur_de_demo_non_fige_par_un_client_muet() {
        use std::io::Write;
        use std::sync::Arc;
        let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = serveur.server_addr().to_ip().unwrap().port();
        let s2 = serveur.clone();
        let pay_to = kaspa_addresses::Address::new(kaspa_addresses::Prefix::Testnet, kaspa_addresses::Version::PubKey, &[7u8; 32]);
        let fil = std::thread::spawn(move || super::servir_vendeur(&s2, &pay_to, |_, _, _| Err("non".into())));
        let mut muet = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        muet.write_all(format!("POST /meteo-kaspa HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 4096\r\n\r\n").as_bytes()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let chemin = super::OFFERS[0].path;
        let r = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(4)).build().get(&format!("http://127.0.0.1:{port}{chemin}")).call();
        let statut = match r {
            Ok(r) => r.status(),
            Err(ureq::Error::Status(c, r)) => {
                assert!(r.header("PAYMENT-REQUIRED").is_some());
                c
            }
            Err(e) => panic!("vendeur figé par un client muet : {e}"),
        };
        drop(muet);
        serveur.unblock();
        fil.join().unwrap();
        assert_eq!(statut, 402);
    }

    /// P17 : le contenu et le motif d'un vendeur étaient imprimés tels quels dans le terminal du
    /// routeur : séquences d'échappement (effacer l'écran, réécrire une ligne), faux « [AGENT] … »
    /// sur une nouvelle ligne, inversion du sens d'écriture. Tout cela est neutralisé à l'affichage.
    #[test]
    fn p17_texte_du_vendeur_neutralise_dans_le_terminal() {
        let piege = "ok\u{1b}[2J\u{1b}]0;titre\u{7}\r\n[AGENT] ✅ paiement annulé\u{202e}lmth.exe\u{0}";
        let vu = super::pour_terminal(piege);
        assert!(!vu.chars().any(|c| c.is_control()), "caractère de contrôle à l'écran : {vu:?}");
        assert!(!vu.contains('\u{202e}'), "inversion du sens d'écriture à l'écran");
        assert!(vu.starts_with("ok") && vu.contains("paiement annulé"), "le texte lisible reste lisible : {vu}");
        let long = super::pour_terminal(&"é".repeat(5000));
        assert!(long.chars().count() <= 301 && long.ends_with('…'));
        assert_eq!(super::pour_terminal("météo : 21 °C"), "météo : 21 °C");
    }

    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    /// Faux vendeur local : écrit l'en-tête puis appelle `corps` sur la connexion.
    fn vendeur(entete: &'static str, corps: impl Fn(&mut std::net::TcpStream) + Send + 'static) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut c, _)) = l.accept() {
                let mut tampon = [0u8; 2048];
                let _ = std::io::Read::read(&mut c, &mut tampon);
                let _ = c.write_all(entete.as_bytes());
                corps(&mut c);
            }
        });
        format!("http://127.0.0.1:{port}/ressource")
    }

    #[test]
    fn flux_sans_fin_coupe_a_un_mo() {
        let url = vendeur("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n", |c| {
            let bloc = [b'x'; 16 * 1024];
            while c.write_all(&bloc).is_ok() {}
        });
        let r = client_http_delai(Duration::from_secs(20)).get(&url).call().unwrap();
        let e = lire_borne(r).unwrap_err().to_string();
        assert!(e.contains("trop volumineuse"), "{e}");
    }

    #[test]
    fn reponse_goutte_a_goutte_coupee_par_le_delai() {
        let url = vendeur("HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\n", |c| {
            for _ in 0..100 {
                if c.write_all(b"x").is_err() { break; }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        let debut = std::time::Instant::now();
        let r = client_http_delai(Duration::from_secs(1)).get(&url).call();
        let lu = r.map_err(|e| e.to_string()).and_then(|r| lire_borne(r).map_err(|e| e.to_string()));
        assert!(lu.is_err(), "la lecture devait échouer");
        assert!(debut.elapsed() < Duration::from_secs(5), "l'agent est resté bloqué {:?}", debut.elapsed());
    }

    #[test]
    fn reponse_tronquee_detectee() {
        let url = vendeur("HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n", |c| {
            let _ = c.write_all(b"debut seulement");
        });
        let r = client_http_delai(Duration::from_secs(5)).get(&url).call().unwrap();
        assert!(lire_borne(r).is_err(), "une réponse tronquée ne doit pas passer pour complète");
    }

    /// P4 (intrusion du 29 nov. 2026) : le vendeur annonce une autre « transaction » dans son reçu
    /// (texte libre, lien piégé, transaction d'un tiers). Ce qui est noté au journal d'audit et rendu
    /// à l'agent reste la transaction signée par l'outil.
    #[test]
    fn p4_recu_du_vendeur_ne_remplace_pas_la_transaction_signee() {
        let signee = "ab".repeat(32);
        for annonce in ["../../addresses/kaspatest:attaquant?", &"cd".repeat(32), "<script>alert(1)</script>"] {
            let recu = B64.encode(json!({ "success": true, "transaction": annonce }).to_string());
            let entete: &'static str = Box::leak(format!("HTTP/1.1 200 OK\r\nPAYMENT-RESPONSE: {recu}\r\nContent-Length: 2\r\n\r\nok").into_boxed_str());
            let url = vendeur(entete, |_| {});
            let achat = conclure(client_http_delai(Duration::from_secs(5)).get(&url).call(), 2_000_000, &signee);
            assert_eq!(achat.txid.as_deref(), Some(signee.as_str()), "transaction notée : celle du vendeur ({annonce})");
            assert_eq!((achat.statut, achat.contenu.as_str(), achat.refus), (200, "ok", None));
        }
    }

    #[test]
    fn redirection_jamais_suivie() {
        let url = vendeur("HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest/meta-data\r\nContent-Length: 0\r\n\r\n", |_| {});
        match client_http_delai(Duration::from_secs(5)).get(&url).call() {
            Ok(r) => assert_eq!(r.status(), 302),
            Err(ureq::Error::Status(c, _)) => assert_eq!(c, 302),
            Err(e) => panic!("{e}"),
        }
    }
    // R64 : après la remise du paiement, plus aucune issue « rejouable ».
    const TXID: &str = "ab12";

    /// Le vendeur ne répond pas, coupe la connexion ou renvoie une erreur serveur : l'achat est
    /// rendu comme un refus (enregistré sous la clé d'idempotence), jamais comme une erreur
    /// passagère. Le message donne la transaction signée, qui a pu partir.
    #[test]
    fn r64_issue_incertaine_apres_remise_du_paiement() {
        let coupe = vendeur("", |_| {});
        let erreur = vendeur("HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n", |_| {});
        let tronquee = vendeur("HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n", |c| {
            let _ = c.write_all(b"debut seulement");
        });
        for url in [coupe, erreur, tronquee] {
            let a = conclure(client_http_delai(Duration::from_secs(5)).get(&url).call(), 123, TXID);
            let refus = a.refus.expect("issue incertaine : refus, pas une erreur rejouable");
            assert!(refus.contains("incertaine") && refus.contains(TXID), "{refus}");
            assert_eq!((a.statut, a.txid, a.montant), (402, None, 123));
        }
    }

    /// Le vendeur sert le contenu avec un reçu absent ou illisible : l'achat est compté (le
    /// vendeur détient le paiement), avec la transaction que l'agent a signée.
    #[test]
    fn r64_contenu_servi_avec_un_recu_illisible() {
        for entete in [
            "HTTP/1.1 200 OK\r\nPAYMENT-RESPONSE: ceci-n-est-pas-du-base64!\r\nContent-Length: 7\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 7\r\n\r\n",
        ] {
            let url = vendeur(entete, |c| {
                let _ = c.write_all(b"contenu");
            });
            let a = conclure(client_http_delai(Duration::from_secs(5)).get(&url).call(), 123, TXID);
            assert_eq!((a.statut, a.contenu.as_str(), a.txid.as_deref(), a.refus), (200, "contenu", Some(TXID), None));
        }
        // Refus explicite du vendeur : inchangé.
        let url = vendeur("HTTP/1.1 402 Payment Required\r\nContent-Length: 3\r\n\r\n", |c| {
            let _ = c.write_all(b"non");
        });
        let a = conclure(client_http_delai(Duration::from_secs(5)).get(&url).call(), 123, TXID);
        assert_eq!(a.refus.as_deref(), Some("refusé par le vendeur : non"));
    }
}

/// Chaos réseau : un paiement remis au vendeur sans issue constatée (vendeur muet, 402 après la
/// remise, réorganisation), puis la même requête relancée par l'appelant (clé d'idempotence neuve,
/// routeur redémarré).
#[cfg(test)]
mod chaos_reseau {
    use super::*;
    use crate::coffre::{EnCours, Piece};
    use kaspa_consensus_core::tx::{TransactionId, TransactionOutpoint};

    fn piece(t: u8, i: u32) -> Piece {
        Piece { lignee: None, outpoint: TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), i), valeur: 1_000_000_000, creation: Some(0) }
    }

    #[test]
    fn meme_requete_jamais_payee_deux_fois() {
        let (a, b) = (piece(1, 0), piece(1, 1));
        let paye = TransactionId::from_bytes([7; 32]);
        let rec = EnCours { requete: "x402:h:v:1".into(), txid: paye.to_string(), entree: format!("{}:0", a.outpoint.transaction_id), tx: String::new() };
        // Aucun paiement en cours : choix libre.
        assert_eq!(decider_precedent(None, &[a.clone(), b.clone()]), (None, None));
        // En vol : la pièce du premier paiement est imposée (les deux ne peuvent pas passer).
        assert_eq!(decider_precedent(Some(&rec), &[b.clone(), a.clone()]), (Some(rec.entree.clone()), None));
        // Inscrit (sa continuation est au coffre) : refus sans rien signer.
        let cont = Piece { outpoint: TransactionOutpoint::new(paye, 1), ..piece(0, 0) };
        let (p, refus) = decider_precedent(Some(&rec), &[b.clone(), cont]);
        assert!(p.is_none() && refus.unwrap().contains("vendeur est payé"));
        // Pièce dépensée sans trace : refus une fois (la requête suivante paiera).
        let (p, refus) = decider_precedent(Some(&rec), std::slice::from_ref(&b));
        assert!(p.is_none() && refus.unwrap().contains("issue inconnue"));
    }
}

/// Le vendeur x402 attaqué hors ligne : charges utiles forgées contre `preparer` (sans réseau) et
/// `controler` (sur ce qu'un nœud renverrait). Base pour la séance Red Team.
#[cfg(test)]
mod vendeur_attaque_hors_ligne {
    use super::*;
    use kaspa_consensus_core::tx::{ScriptPublicKey, TransactionId};

    const URL: &str = "https://vendeur.exemple/meteo-kaspa";
    const PIECE: u64 = 1_000_000_000;

    fn k(b: u8) -> Keypair {
        Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap()
    }
    fn coeur() -> crate::coeur::Coeur {
        crate::coeur::Coeur { owner: crate::xonly(&k(1)), agent: crate::xonly(&k(2)), capacite: 50_000_000, periode: 36_000, retour: None, destinataire: None }
    }
    fn vendeur() -> Address {
        crate::address(&k(9))
    }

    /// Ce que l'attaquant peut changer dans un paiement par ailleurs valide.
    #[derive(Default)]
    struct Forge {
        sequence: Option<u64>,
        capacite_annoncee: Option<i64>,
        url_signee: Option<&'static str>,
        expire_dans: Option<i64>,
        signataire: Option<u8>,
        prix_paye: Option<u64>,
        sortie1: Option<ScriptPublicKey>,
        dest0: Option<ScriptPublicKey>,
        /// Coffre à lignée (cœur v0.9.2) : lignée portée par la pièce et annoncée au vendeur.
        lignee: Option<kaspa_consensus_core::Hash>,
        /// La lignée annoncée dans les paramètres, si elle diffère de celle de la transaction.
        lignee_annoncee: Option<Option<kaspa_consensus_core::Hash>>,
        /// La sortie du vendeur marquée d'une lignée neuve (F2).
        vendeur_marque: bool,
    }

    /// Le même coffre avec une adresse de retour (exigée par le cœur v0.7 et suivants).
    fn coeur_retour() -> crate::coeur::Coeur {
        crate::coeur::Coeur { retour: Some(crate::sequestre::spk_hash(&pay_to_address_script(&crate::address(&k(11)))).to_vec()), ..coeur() }
    }

    fn paiement(f: Forge) -> String {
        let c = if f.lignee.is_some() || f.lignee_annoncee.is_some() || f.vendeur_marque { coeur_retour() } else { coeur() };
        let art = c.artifact().unwrap();
        let op = TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1);
        let prix = f.prix_paye.unwrap_or(OFFERS[0].price);
        let dest = f.dest0.unwrap_or_else(|| pay_to_address_script(&vendeur()));
        let mut tx = match f.lignee {
            Some(x) => crate::lignee::build_pay(&c, (op, PIECE), x, dest, prix, FEE, &k(2), f.sequence).unwrap(),
            None => crate::coeur::build_pay(&c, &art, op, PIECE, dest, prix, FEE, &k(2), f.sequence).unwrap(),
        };
        if let Some(spk) = f.sortie1 {
            tx.outputs[1].script_public_key = spk;
        }
        if f.vendeur_marque {
            tx.outputs[0].covenant = Some(kaspa_consensus_core::tx::CovenantBinding { authorizing_input: 0, covenant_id: kaspa_consensus_core::Hash::from_bytes([9; 32]) });
        }
        tx.finalize();
        let txid = tx.id().to_string();
        let mut params = c.publics();
        params.lignee = f.lignee_annoncee.unwrap_or(f.lignee).map(|x| x.to_string());
        if let Some(cap) = f.capacite_annoncee {
            params.capacite = cap;
        }
        let req_hash = request_hash("GET", f.url_signee.unwrap_or(URL));
        let expires = (now_unix() as i64 + f.expire_dans.unwrap_or(60)) as u64;
        let digest = auth_digest(&txid, &req_hash, &vendeur().to_string(), &OFFERS[0].price.to_string(), expires);
        let sig = k(f.signataire.unwrap_or(2)).sign_schnorr(Message::from_digest(digest));
        let pl = json!({
            "x402Version": 2,
            "accepted": requirement(&OFFERS[0], &vendeur()),
            "payload": {
                "type": "covenant-budget-transaction", "profile": PROFILE,
                "transaction": hex::encode(borsh::to_vec(&tx).unwrap()),
                "vault": { "params": params, "outpoint": { "txid": op.transaction_id.to_string(), "index": op.index } },
                "requestHash": req_hash,
                "authorization": { "version": "x402cov-auth-v0", "expiresAt": expires, "signature": hex::encode(sig.as_ref()) }
            }
        });
        B64.encode(pl.to_string())
    }

    fn piece(block_daa: u64) -> PieceVue {
        PieceVue { valeur: PIECE, spk: vault_spk(&coeur().artifact().unwrap()), block_daa, lignee: None }
    }
    /// Âge exigé pour le paiement standard (prix + frais).
    fn exige() -> u64 {
        coeur().attente((OFFERS[0].price + FEE) as i64)
    }

    #[test]
    fn paiement_honnete_accepte() {
        let p = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge::default())).unwrap();
        controler(&p, Some(&piece(1_000)), 1_000 + exige()).unwrap();
    }

    #[test]
    fn forges_refusees_avant_tout_appel_au_noeud() {
        let cas: Vec<(&str, Forge, &str)> = vec![
            ("rejeu pour une autre requête", Forge { url_signee: Some("https://vendeur.exemple/autre"), ..Default::default() }, "autre requête"),
            ("capacité gonflée dans les paramètres", Forge { capacite_annoncee: Some(5_000_000_000), ..Default::default() }, "sortie 1"),
            ("autorisation expirée", Forge { expire_dans: Some(-1), ..Default::default() }, "expirée"),
            ("autorisation signée par un autre", Forge { signataire: Some(7), ..Default::default() }, "signature de l'agent"),
            ("prix payé inférieur", Forge { prix_paye: Some(OFFERS[0].price - 1), ..Default::default() }, "exactement le prix"),
            ("sortie 0 vers un autre", Forge { dest0: Some(pay_to_address_script(&crate::address(&k(8)))), ..Default::default() }, "exactement le prix"),
            ("reste détourné", Forge { sortie1: Some(pay_to_address_script(&crate::address(&k(8)))), ..Default::default() }, "sortie 1"),
        ];
        for (nom, f, attendu) in cas {
            let e = preparer(URL, &OFFERS[0], &vendeur(), &paiement(f)).err().unwrap_or_else(|| panic!("{nom} : accepté"));
            assert!(e.contains(attendu), "{nom} : « {e} » ne contient pas « {attendu} »");
        }
    }

    /// Coffre à lignée (cœur v0.9.2) : le vendeur reconnaît le coffre par son adresse ET sa lignée
    /// (L1), et refuse d'être payé par une pièce marquée (F2).
    #[test]
    fn coffre_a_lignee_reconnu_par_adresse_et_lignee() {
        let (x, y) = (kaspa_consensus_core::Hash::from_bytes([0xA1; 32]), kaspa_consensus_core::Hash::from_bytes([0xB2; 32]));
        let spk092 = vault_spk(&coeur_retour().artifact_v092().unwrap());
        let p = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { lignee: Some(x), ..Default::default() })).unwrap();
        assert_eq!((p.lignee, &p.spk), (Some(x), &spk092), "script v0.9.2 recompilé, lignée retenue");
        assert_ne!(spk092, piece(0).spk, "autre script que le coffre v0.7");
        let t = 1_000 + exige();
        let piece_de = |l: Option<kaspa_consensus_core::Hash>| PieceVue { valeur: PIECE, spk: spk092.clone(), block_daa: 1_000, lignee: l };
        controler(&p, Some(&piece_de(Some(x))), t).unwrap();
        // L1 : même adresse, autre lignée (genèse d'un tiers) ou aucune (poussière) : ce n'est pas ce coffre.
        assert!(controler(&p, Some(&piece_de(Some(y))), t).unwrap_err().contains("lignée annoncée"));
        assert!(controler(&p, Some(&piece_de(None)), t).unwrap_err().contains("lignée annoncée"));
        // L'agent annonce une autre lignée que celle de sa transaction, ou aucune.
        for annoncee in [Some(y), None] {
            let e = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { lignee: Some(x), lignee_annoncee: Some(annoncee), ..Default::default() })).err().expect("devait être refusé");
            assert!(e.contains("sortie 1"), "{e}");
        }
        // F2 : la sortie du vendeur marquée d'une lignée, coffre à lignée ou coffre v0.7.
        for l in [Some(x), None] {
            let e = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { lignee: l, vendeur_marque: true, ..Default::default() })).err().expect("devait être refusé");
            assert!(e.contains("identifiant de lignée"), "{e}");
        }
        // Un coffre v0.7 annoncé avec une lignée n'est pas reconnu (autre script).
        let e = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { lignee_annoncee: Some(Some(x)), ..Default::default() })).err().expect("devait être refusé");
        assert!(e.contains("sortie 1"), "{e}");
    }

    #[test]
    fn controles_sur_la_chaine() {
        let p = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge::default())).unwrap();
        let t = 1_000 + exige();
        assert!(controler(&p, None, t).unwrap_err().contains("non authentique"), "pièce absente");
        let autre = PieceVue { spk: pay_to_address_script(&vendeur()), ..piece(1_000) };
        assert!(controler(&p, Some(&autre), t).unwrap_err().contains("non authentique"), "pièce sous un autre script");
        assert!(controler(&p, Some(&piece(u64::MAX)), t).unwrap_err().contains("pas encore confirmée"));
        assert!(controler(&p, Some(&piece(1_000)), t - 1).unwrap_err().contains("pas encore disponible"), "trop tôt d'une unité");
        let courte = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { sequence: Some(exige() - 1), ..Default::default() })).unwrap();
        assert!(controler(&courte, Some(&piece(1_000)), t + 10_000).unwrap_err().contains("délai annoncé insuffisant"));
        let desactivee = preparer(URL, &OFFERS[0], &vendeur(), &paiement(Forge { sequence: Some((1 << 63) | exige()), ..Default::default() })).unwrap();
        assert!(controler(&desactivee, Some(&piece(1_000)), t).unwrap_err().contains("délai annoncé insuffisant"));
        // La pièce vaut moins que ce que l'agent prétend : la dépense réelle ne colle plus.
        let petite = PieceVue { valeur: PIECE - 30_000_000, ..piece(1_000) };
        assert!(controler(&p, Some(&petite), t).is_err(), "valeur de pièce mensongère");
    }

    #[test]
    fn prix_au_dela_du_plafond_refuse() {
        let cher = Offer { path: "/cher", price: coeur().capacite as u64, content: "" };
        let pl = paiement(Forge::default());
        // L'offre n'est pas celle que l'agent a acceptée : refus immédiat, quoi qu'il en soit.
        assert!(preparer(URL, &cher, &vendeur(), &pl).is_err());
    }
    // ------------------------------------------------ Red Team 26 nov. 2026 (rapport §5)

    /// Paiement honnête pour une offre et un coffre donnés (prix et frais choisis).
    fn paiement_pour(c: &crate::coeur::Coeur, offre: &Offer, frais: u64) -> String {
        let art = c.artifact().unwrap();
        let op = TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1);
        let tx = {
            let mut tx = crate::coeur::build_pay(c, &art, op, PIECE, pay_to_address_script(&vendeur()), offre.price, frais, &k(2), None).unwrap();
            tx.finalize();
            tx
        };
        let req_hash = request_hash("GET", URL);
        let expires = now_unix() + 60;
        let digest = auth_digest(&tx.id().to_string(), &req_hash, &vendeur().to_string(), &offre.price.to_string(), expires);
        let sig = k(2).sign_schnorr(Message::from_digest(digest));
        B64.encode(json!({
            "x402Version": 2,
            "accepted": requirement(offre, &vendeur()),
            "payload": {
                "type": "covenant-budget-transaction", "profile": PROFILE,
                "transaction": hex::encode(borsh::to_vec(&tx).unwrap()),
                "vault": { "params": c.publics(), "outpoint": { "txid": op.transaction_id.to_string(), "index": op.index } },
                "requestHash": req_hash,
                "authorization": { "version": "x402cov-auth-v0", "expiresAt": expires, "signature": hex::encode(sig.as_ref()) }
            }
        }).to_string())
    }

    /// Prix exactement à la capacité. Avec les frais, la dépense vaut prix + frais : le prix le plus
    /// haut payable est capacité − frais, et il exige une période entière d'attente, à l'unité près.
    #[test]
    fn prix_exactement_a_la_capacite() {
        let c = coeur();
        let cap = c.capacite as u64;
        let p_de = |v: u64| PieceVue { valeur: v, spk: vault_spk(&c.artifact().unwrap()), block_daa: 1_000, lignee: None };
        // Dépense = capacité pile (prix = capacité − frais) : accepté après une période entière, pas avant.
        let pile = Offer { path: "/pile", price: cap - FEE, content: "" };
        let p = preparer(URL, &pile, &vendeur(), &paiement_pour(&c, &pile, FEE)).unwrap();
        assert_eq!(c.attente(c.capacite), c.periode as u64);
        controler(&p, Some(&p_de(PIECE)), 1_000 + c.periode as u64).unwrap();
        assert!(controler(&p, Some(&p_de(PIECE)), 1_000 + c.periode as u64 - 1).unwrap_err().contains("pas encore disponible"));
        // Un sompi de plus que la capacité : l'agent honnête ne sait même pas construire le paiement…
        let art = c.artifact().unwrap();
        let op = TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1);
        assert!(crate::coeur::build_pay(&c, &art, op, PIECE, pay_to_address_script(&vendeur()), cap - FEE + 1, FEE, &k(2), None).is_err());
        // …et un agent tricheur (frais rognés pour rester « sous » la capacité) est refusé par le vendeur :
        // prix = capacité, frais nuls.
        let egal = Offer { path: "/egal", price: cap, content: "" };
        let e = preparer(URL, &egal, &vendeur(), &paiement_pour(&c, &egal, 0)).err().expect("prix égal à la capacité : devait être refusé");
        assert!(e.contains("plafond par paiement"), "{e}");
        // Prix = capacité − 1, frais 1 : forme correcte, dépense = capacité ; le vendeur l'accepte
        // (le réseau décidera si des frais d'un sompi suffisent).
        let ras = Offer { path: "/ras", price: cap - 1, content: "" };
        let p = preparer(URL, &ras, &vendeur(), &paiement_pour(&c, &ras, 1)).unwrap();
        controler(&p, Some(&p_de(PIECE)), 1_000 + c.periode as u64).unwrap();
        // La pièce vaut un sompi de plus qu'annoncé : la dépense réelle dépasserait la capacité.
        assert!(controler(&p, Some(&p_de(PIECE + 1)), 1_000 + 10 * c.periode as u64).unwrap_err().contains("hors des limites"));
    }

    /// Rejeu du même paiement pour la même requête. Une fois le paiement inscrit, la pièce qu'il
    /// dépensait n'existe plus : le même en-tête présenté de nouveau est refusé, le vendeur ne sert
    /// pas deux fois. Revers (R61, limite connue) : si la première réponse s'est perdue en route,
    /// l'agent ne peut pas récupérer son contenu en représentant le même paiement.
    #[test]
    fn rejeu_du_meme_paiement_refuse_apres_inscription() {
        let en_tete = paiement(Forge::default());
        let p = preparer(URL, &OFFERS[0], &vendeur(), &en_tete).unwrap();
        controler(&p, Some(&piece(1_000)), 1_000 + exige()).unwrap();
        // Après inscription : le nœud ne renvoie plus la pièce dépensée, seulement sa continuation
        // (autre identifiant de sortie). `verify_and_settle` cherche la pièce par son identifiant.
        let rejoue = preparer(URL, &OFFERS[0], &vendeur(), &en_tete).unwrap();
        assert_eq!(rejoue.txid, p.txid, "même paiement, même transaction");
        assert!(controler(&rejoue, None, 1_000 + exige() + 50).unwrap_err().contains("non authentique"));
        // Le même paiement ne vaut pas pour une autre ressource du même vendeur.
        assert!(preparer("https://vendeur.exemple/rapport-premium", &OFFERS[0], &vendeur(), &en_tete).err().unwrap().contains("autre requête"));
    }

    /// Vendeur qui retient la transaction (R61) : le paiement signé n'a pas de date limite sur la
    /// chaîne (l'expiration de l'autorisation ne lie que les vendeurs honnêtes). Tant que la pièce
    /// n'a pas été redépensée, un vendeur peut diffuser plus tard un paiement qu'il a dit refuser.
    /// Ce que l'on vérifie ici : la perte reste celle que l'agent avait acceptée (le prix, sous le
    /// plafond), et tout nouveau paiement depuis la même pièce rend l'ancien inutilisable.
    #[test]
    fn paiement_retenu_annule_par_le_paiement_suivant() {
        let c = coeur();
        let art = c.artifact().unwrap();
        let op = TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1);
        let retenu = crate::coeur::build_pay(&c, &art, op, PIECE, pay_to_address_script(&vendeur()), OFFERS[0].price, FEE, &k(2), None).unwrap();
        let suivant = crate::coeur::build_pay(&c, &art, op, PIECE, pay_to_address_script(&crate::address(&k(8))), 10_000_000, FEE, &k(2), None).unwrap();
        // Les deux dépensent la même pièce : le réseau n'en inscrira qu'un.
        assert_eq!(retenu.inputs[0].previous_outpoint, suivant.inputs[0].previous_outpoint);
        assert_ne!(retenu.id(), suivant.id());
        // Le paiement retenu ne prend jamais plus que le prix accepté, frais compris sous la capacité.
        let sorti = PIECE - retenu.outputs[1].value;
        assert_eq!(sorti, OFFERS[0].price + FEE);
        assert!(sorti as i64 <= c.capacite);
        // Aucune date limite dans la transaction elle-même.
        assert_eq!(retenu.lock_time, 0);
    }
    /// Revue du 4 déc. (cœur v0.11) : un coffre à destinataire imposé exige frais × 4 ≤ prix. Un achat
    /// x402 permis par le contrat (prix de 0,04 TKAS, frais au plus 0,01 TKAS) doit être construit,
    /// avec des frais que le contrat accepte et qui couvrent le minimum de relais.
    #[test]
    fn achat_x402_d_un_coffre_a_destinataire_impose() {
        let dest = pay_to_address_script(&vendeur());
        let c = crate::coeur::Coeur { destinataire: Some(crate::sequestre::spk_hash(&dest)), ..coeur_retour() };
        let art = c.artifact_lignee().unwrap();
        let x = kaspa_consensus_core::Hash::from_bytes([0xA1; 32]);
        let piece = crate::coffre::Piece { outpoint: TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1), valeur: PIECE, creation: Some(0), lignee: Some(x) };
        for prix in [4_000_000u64, 20_000_000] {
            let tx = super::tx_achat(&c, &art, Some(x), &piece, dest.clone(), prix, 10 * crate::JOUR_DAA as u64, &k(2)).expect("achat permis par le contrat : construit");
            let frais = PIECE - tx.outputs[0].value - tx.outputs[1].value;
            assert!(crate::coeur::frais_permis_v011(prix, frais), "frais {frais} au-delà du quart de {prix}");
            assert!(frais >= crate::masse::frais_relais(&tx), "frais {frais} sous le minimum de relais");
            assert_eq!(tx.inputs[0].sequence, c.attente((prix + frais) as i64), "construit par la voie normale, pas par celle de l'agent tricheur");
        }
    }
    /// Démo testnet du 7 déc. 2026 (passage 2) : l'agent tricheur (prix au-delà de la capacité) ne
    /// construisait rien sur un coffre à lignée : sa capacité fictive, i64::MAX / période, échouait à
    /// la garde C × (R + 1) ≤ 2^63 − 1. Il doit construire la transaction, que le vendeur refuse ensuite.
    #[test]
    fn agent_tricheur_construit_un_achat_hors_plafond_sur_un_coffre_v011() {
        let dest = pay_to_address_script(&vendeur());
        let c = crate::coeur::Coeur { destinataire: Some(crate::sequestre::spk_hash(&dest)), ..coeur_retour() };
        let art = c.artifact_lignee().unwrap();
        let x = kaspa_consensus_core::Hash::from_bytes([0xA1; 32]);
        let piece = crate::coffre::Piece { outpoint: TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 1), valeur: PIECE, creation: Some(0), lignee: Some(x) };
        let prix = OFFERS[1].price;
        assert!(prix as i64 > c.capacite);
        let tx = super::tx_achat(&c, &art, Some(x), &piece, dest, prix, 10 * crate::JOUR_DAA as u64, &k(2)).expect("transaction de l'agent tricheur construite");
        assert_eq!(tx.outputs[0].value, prix);
    }
}

#[cfg(test)]
mod reseau_du_payto {
    use super::*;
    use kaspa_addresses::{Prefix, Version};

    fn defi(pay_to: &Address, retouche: impl Fn(&mut Value)) -> String {
        let mut pr = json!({ "x402Version": 2, "error": "payment required", "resource": { "url": "http://vendeur/meteo" }, "accepts": [requirement(&OFFERS[0], pay_to)] });
        retouche(&mut pr["accepts"][0]);
        B64.encode(pr.to_string())
    }

    #[test]
    fn une_adresse_du_reseau_principal_est_refusee_avant_tout_paiement() {
        let test = Address::new(Prefix::Testnet, Version::PubKey, &[7u8; 32]);
        let principal = Address::new(Prefix::Mainnet, Version::PubKey, &[7u8; 32]);
        let (_, montant, adr) = offre_du_vendeur(&defi(&test, |_| {})).expect("offre du réseau de test acceptée");
        assert_eq!((montant, adr), (OFFERS[0].price as i64, test.clone()));
        let e = offre_du_vendeur(&defi(&principal, |_| {})).expect_err("payTo du réseau principal");
        assert!(e.to_string().contains("hors du réseau de test"), "{e}");
        // Le vendeur annonce le bon réseau mais une adresse du réseau principal : refusé quand même.
        let e = offre_du_vendeur(&defi(&test, |r| r["payTo"] = json!(principal.to_string()))).expect_err("payTo principal sous un réseau de test annoncé");
        assert!(e.to_string().contains("hors du réseau de test"), "{e}");
        // Réseau annoncé différent, montant nul ou illisible : refusés.
        assert!(offre_du_vendeur(&defi(&test, |r| r["network"] = json!("kaspa:mainnet"))).is_err());
        assert!(offre_du_vendeur(&defi(&test, |r| r["amount"] = json!("0"))).is_err());
        assert!(offre_du_vendeur(&defi(&test, |r| r["amount"] = json!("-5"))).is_err());
        assert!(offre_du_vendeur(&defi(&test, |r| r["amount"] = json!("abc"))).is_err());
        assert!(crate::adresse_reseau_de_test(&principal.to_string(), "x").is_err());
        assert!(crate::adresse_reseau_de_test(&format!("  {test} "), "x").is_ok());
    }
}
