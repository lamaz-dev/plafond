//! Boucle complète v0.12 (contracts/v012/principal.sil + contracts/v012/sas.sil, avec le cœur v0.11
//! contracts/coeur.sil pour les agents), contre le vrai moteur de script, compilateur figé.
//!
//!   trésorerie → sas du principal → principal → sas d'un agent de la liste → coffre de l'agent
//!   gel de l'agent → sas du principal → principal ; gel du principal → coffre de secours.
mod common;
use blake2b_simd::Params;
use common::{bytecode, compile_contract, encode_entry_sig_script, execute_input_with_covenants, push_redeem_script};
use kaspa_consensus_core::hashing::sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash};
use kaspa_consensus_core::hashing::sighash_type::SIG_HASH_ALL;
use kaspa_consensus_core::Hash;
use kaspa_consensus_core::tx::{
    CovenantBinding, PopulatedTransaction, ScriptPublicKey, Transaction, TransactionId, TransactionInput, TransactionOutpoint, TransactionOutput,
    UtxoEntry,
};
use kaspa_txscript::pay_to_script_hash_script;
use secp256k1::{Keypair, Message};
use silverscript_abi::{ArtifactValue, SilAbiArtifact};
use silverscript_lang::compiler::CompileOptions;

const COEUR: &str = include_str!("coeur.sil");
const SAS: &str = include_str!("sas_v012.sil");
const PRINCIPAL: &str = include_str!("principal_v012.sil");
const C: i64 = 50_000_000; // capacité d'un agent
const CP: i64 = 200_000_000; // capacité du principal
const R: i64 = 36_000;
const V: u64 = 3_000_000_000; // pièce du principal
const VA: u64 = 300_000_000; // pièce d'un agent
const F: u64 = 6_000_000; // plafond de frais des sas
const FEE: u64 = 3_000_000;
const LIGNEE_P: Hash = Hash::from_bytes([0xC4; 32]);
const LIGNEE_A: Hash = Hash::from_bytes([0xA1; 32]);
const PROFONDEUR: usize = 10;

fn kp(b: u8) -> Keypair {
    Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap()
}
fn x(b: u8) -> Vec<u8> {
    kp(b).x_only_public_key().0.serialize().to_vec()
}
fn p2pk(b: u8) -> ScriptPublicKey {
    let mut s = vec![0x20];
    s.extend(x(b));
    s.push(0xac);
    ScriptPublicKey::new(0, s.into())
}
fn h(b: &[u8]) -> Vec<u8> {
    Params::new().hash_length(32).hash(b).as_bytes().to_vec()
}
fn spk_hash(spk: &ScriptPublicKey) -> Vec<u8> {
    h(&spk.version().to_be_bytes().into_iter().chain(spk.script().iter().copied()).collect::<Vec<u8>>())
}
fn spk(a: &SilAbiArtifact) -> ScriptPublicKey {
    pay_to_script_hash_script(&bytecode(a))
}
fn trouve(hay: &[u8], n: &[u8]) -> Vec<usize> {
    (0..=hay.len() - n.len()).filter(|&i| &hay[i..i + n.len()] == n).collect()
}

const SECOURS: u8 = 11;
const PROPRIO: u8 = 1;
const DISTRIB: u8 = 3;

/// Sas v0.12 compilé (propriétaire 1, frais F) et ses quatre morceaux fixes.
fn sas(coffre: &[u8], lignee: &[u8], retour: &[u8]) -> SilAbiArtifact {
    compile_contract(SAS, &[coffre.to_vec().into(), lignee.to_vec().into(), retour.to_vec().into(), x(PROPRIO).into(), (F as i64).into()], CompileOptions::default()).unwrap()
}
fn morceaux_sas() -> Vec<Vec<u8>> {
    let (m1, m2, m3) = ([0x5au8; 32], [0x6bu8; 32], [0x7cu8; 32]);
    let b = bytecode(&sas(&m1, &m2, &m3));
    let (p1, p2, p3) = (trouve(&b, &m1), trouve(&b, &m2), trouve(&b, &m3));
    assert!(p1.len() == 1 && p2.len() == 1 && p3.len() == 1 && p1[0] < p2[0] && p2[0] < p3[0]);
    vec![b[..p1[0]].to_vec(), b[p1[0] + 32..p2[0]].to_vec(), b[p2[0] + 32..p3[0]].to_vec(), b[p3[0] + 32..].to_vec()]
}
/// Coffre d'agent : cœur v0.11, propriétaire 1, agent `agent`, retour donné.
fn agent(agent: u8, retour: &[u8]) -> SilAbiArtifact {
    compile_contract(COEUR, &[x(PROPRIO).into(), x(agent).into(), C.into(), R.into(), retour.to_vec().into(), vec![0u8; 32].into()], CompileOptions::default()).unwrap()
}
/// Fiche d'un agent : son script, découpé autour des deux emplacements de l'adresse de retour.
fn fiche(a: u8) -> [Vec<u8>; 3] {
    let m = [0x9du8; 32];
    let b = bytecode(&agent(a, &m));
    let p = trouve(&b, &m);
    assert_eq!(p.len(), 2);
    [b[..p[0]].to_vec(), b[p[0] + 32..p[1]].to_vec(), b[p[1] + 32..].to_vec()]
}
fn feuille(f: &[Vec<u8>; 3]) -> Vec<u8> {
    h(&[h(&f[0]), h(&f[1]), h(&f[2])].concat())
}
/// Arbre de Merkle de profondeur 10 ; feuilles absentes = 32 zéros. Rend (racine, preuves).
fn arbre(feuilles: &[Vec<u8>]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut niveaux = vec![(0..1 << PROFONDEUR).map(|i| feuilles.get(i).cloned().unwrap_or(vec![0u8; 32])).collect::<Vec<_>>()];
    for _ in 0..PROFONDEUR {
        let n = niveaux.last().unwrap();
        niveaux.push(n.chunks(2).map(|p| h(&[p[0].clone(), p[1].clone()].concat())).collect());
    }
    let preuves = (0..feuilles.len())
        .map(|mut i| {
            let mut p = vec![];
            for l in 0..PROFONDEUR {
                p.extend(niveaux[l][i ^ 1].clone());
                i /= 2;
            }
            p
        })
        .collect();
    (niveaux[PROFONDEUR][0].clone(), preuves)
}

struct Monde {
    principal: SilAbiArtifact,
    sas_p: SilAbiArtifact,
    agents: Vec<(SilAbiArtifact, SilAbiArtifact, [Vec<u8>; 3])>, // (coffre, sas, fiche)
    preuves: Vec<Vec<u8>>,
}
fn monde(strict: bool, agents_cles: &[u8]) -> Monde {
    let t = morceaux_sas();
    let fiches: Vec<[Vec<u8>; 3]> = agents_cles.iter().map(|&a| fiche(a)).collect();
    let (racine, preuves) = arbre(&fiches.iter().map(feuille).collect::<Vec<_>>());
    let secours = spk_hash(&p2pk(SECOURS));
    let mut args: Vec<ArtifactValue> = vec![x(PROPRIO).into(), x(DISTRIB).into(), CP.into(), R.into(), secours.clone().into(), racine.into(), (strict as i64).into()];
    args.extend(t.iter().map(|m| m.clone().into()));
    let principal = compile_contract(PRINCIPAL, &args, CompileOptions::default()).unwrap();
    let sas_p = sas(&spk_hash(&spk(&principal)), LIGNEE_P.as_bytes().as_slice(), &secours);
    let h_sas_p = spk_hash(&spk(&sas_p));
    let agents = agents_cles
        .iter()
        .zip(fiches)
        .map(|(&a, f)| {
            let c = agent(a, &h_sas_p);
            assert_eq!(bytecode(&c), [f[0].clone(), h_sas_p.clone(), f[1].clone(), h_sas_p.clone(), f[2].clone()].concat(), "la fiche recompose le coffre");
            let s = sas(&spk_hash(&spk(&c)), LIGNEE_A.as_bytes().as_slice(), &h_sas_p);
            (c, s, f)
        })
        .collect();
    Monde { principal, sas_p, agents, preuves }
}

fn liee(valeur: u64, s: ScriptPublicKey, id: Hash, entree: u16) -> TransactionOutput {
    TransactionOutput { value: valeur, script_public_key: s, covenant: Some(CovenantBinding { authorizing_input: entree, covenant_id: id }) }
}
fn libre(valeur: u64, s: ScriptPublicKey) -> TransactionOutput {
    TransactionOutput { value: valeur, script_public_key: s, covenant: None }
}
fn signer(tx: &Transaction, utxos: &[UtxoEntry], i: usize, cle: u8) -> Vec<u8> {
    let r = SigHashReusedValuesUnsync::new();
    let hh = calc_schnorr_signature_hash(&PopulatedTransaction::new(tx, utxos.to_vec()), i, SIG_HASH_ALL, &r);
    let mut sig = kp(cle).sign_schnorr(Message::from_digest_slice(hh.as_bytes().as_slice()).unwrap()).as_ref().to_vec();
    sig.push(SIG_HASH_ALL.to_u8());
    sig
}

/// Distribution : le principal (une pièce V, lignée P) verse `versement` à `vers`, avec la fiche et la
/// preuve données. `proprio` : signature du propriétaire en plus (niveau Strict).
#[allow(clippy::too_many_arguments)]
fn distribuer(m: &Monde, vers: ScriptPublicKey, versement: u64, seq: u64, f: &[Vec<u8>; 3], preuve: &[u8], index: i64, signataire: u8, proprio: bool) -> bool {
    let mp = spk(&m.principal);
    let inputs = vec![TransactionInput::new_with_compute_budget(TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 0), vec![], seq, 5000)];
    let outputs = vec![libre(versement, vers), liee(V - versement - FEE, mp.clone(), LIGNEE_P, 0)];
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    let utxos = vec![UtxoEntry::new(V, mp, 0, false, Some(LIGNEE_P))];
    let sd = signer(&tx, &utxos, 0, signataire);
    // Hors niveau Strict, la signature du propriétaire n'est pas lue : 65 octets nuls.
    let so = if proprio { signer(&tx, &utxos, 0, PROPRIO) } else { vec![0u8; 65] };
    let args: Vec<ArtifactValue> = vec![
        sd.into(),
        so.into(),
        f[0].clone().into(),
        f[1].clone().into(),
        f[2].clone().into(),
        LIGNEE_A.as_bytes().to_vec().into(),
        preuve.to_vec().into(),
        index.into(),
    ];
    let mut ss = encode_entry_sig_script(&m.principal, "distribuer", &args).unwrap();
    ss.extend(push_redeem_script(&bytecode(&m.principal)));
    tx.inputs[0].signature_script = ss;
    match execute_input_with_covenants(tx, utxos, 0) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("refus : {e:?}");
            false
        }
    }
}
const VERSEMENT: u64 = C as u64 + FEE;
fn seq_ok() -> u64 {
    (VERSEMENT + FEE) * R as u64 / CP as u64 + 1
}

/// Exécute chaque entrée ; `entrees` : (contrat, valeur, entrée, signataire, lignée de la pièce).
type In<'a> = (&'a SilAbiArtifact, u64, &'static str, Option<u8>, Option<Hash>);
fn passe(entrees: &[In], outputs: Vec<TransactionOutput>) -> bool {
    let inputs = (0..entrees.len())
        .map(|i| TransactionInput::new_with_compute_budget(TransactionOutpoint::new(TransactionId::from_bytes([3; 32]), i as u32), vec![], 0, 1000))
        .collect();
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    let utxos: Vec<UtxoEntry> = entrees.iter().map(|(a, v, _, _, l)| UtxoEntry::new(*v, spk(a), 0, false, *l)).collect();
    for (i, (a, _, entree, signe, _)) in entrees.iter().enumerate() {
        let args: Vec<ArtifactValue> = signe.map(|c| vec![ArtifactValue::from(signer(&tx, &utxos, i, c))]).unwrap_or_default();
        let mut ss = encode_entry_sig_script(a, entree, &args).unwrap();
        ss.extend(push_redeem_script(&bytecode(a)));
        tx.inputs[i].signature_script = ss;
    }
    (0..entrees.len()).all(|i| execute_input_with_covenants(tx.clone(), utxos.clone(), i).is_ok())
}

#[test]
fn le_principal_ne_distribue_qu_aux_sas_des_agents_de_sa_liste() {
    let m = monde(false, &[2, 4, 6]);
    let (_, sas_a, f) = &m.agents[1];
    let ok = |vers: ScriptPublicKey| distribuer(&m, vers, VERSEMENT, seq_ok(), f, &m.preuves[1], 1, DISTRIB, false);
    assert!(ok(spk(sas_a)), "principal → sas de l'agent n° 1 de la liste : accepté");
    assert!(distribuer(&m, spk(&m.agents[0].1), VERSEMENT, seq_ok(), &m.agents[0].2, &m.preuves[0], 0, DISTRIB, false), "agent n° 0 : accepté");
    assert!(!ok(p2pk(8)), "vers un tiers : refusé");
    assert!(!ok(spk(&m.agents[1].0)), "vers le coffre de l'agent directement, hors sas : refusé");
    assert!(!ok(spk(&m.sas_p)), "vers son propre sas : refusé");
    assert!(!ok(p2pk(SECOURS)), "vers le secours par la clé de distribution : refusé");
    // Le sas d'un AUTRE agent de la liste, avec la fiche de l'agent n° 1 : refusé.
    assert!(!ok(spk(&m.agents[2].1)), "fiche de l'agent 1, sas de l'agent 2 : refusé");
}

#[test]
fn un_agent_hors_liste_ou_qui_ne_revient_pas_au_principal_est_refuse() {
    let m = monde(false, &[2, 4]);
    // Agent 9, jamais mis dans la liste : sa fiche n'a pas de preuve valable.
    let f9 = fiche(9);
    let h_sas_p = spk_hash(&spk(&m.sas_p));
    let c9 = agent(9, &h_sas_p);
    let s9 = sas(&spk_hash(&spk(&c9)), LIGNEE_A.as_bytes().as_slice(), &h_sas_p);
    for i in 0..2 {
        assert!(!distribuer(&m, spk(&s9), VERSEMENT, seq_ok(), &f9, &m.preuves[i], i as i64, DISTRIB, false), "agent hors liste : refusé");
    }
    // Agent de la liste, mais dont le coffre rendrait au coffre de secours (pas au principal) : son sas
    // n'est pas celui que le principal recalcule.
    let secours = spk_hash(&p2pk(SECOURS));
    let c2s = agent(2, &secours);
    let s2s = sas(&spk_hash(&spk(&c2s)), LIGNEE_A.as_bytes().as_slice(), &secours);
    assert!(!distribuer(&m, spk(&s2s), VERSEMENT, seq_ok(), &m.agents[0].2, &m.preuves[0], 0, DISTRIB, false), "agent qui ne revient pas au principal : refusé");
    // Mauvais index, preuve trafiquée, preuve trop courte.
    let (_, s, f) = &m.agents[0];
    assert!(!distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &m.preuves[0], 1, DISTRIB, false), "mauvais index : refusé");
    let mut p = m.preuves[0].clone();
    p[40] ^= 1;
    assert!(!distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &p, 0, DISTRIB, false), "preuve trafiquée : refusé");
    assert!(!distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &m.preuves[0][..288], 0, DISTRIB, false), "preuve courte : refusé");
    assert!(!distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &m.preuves[0], 1024, DISTRIB, false), "index hors arbre : refusé");
}

#[test]
fn la_distribution_suit_le_rythme_les_frais_et_les_cles() {
    let m = monde(false, &[2]);
    let (_, s, f) = &m.agents[0];
    let d = |versement: u64, seq: u64, cle: u8| distribuer(&m, spk(s), versement, seq, f, &m.preuves[0], 0, cle, false);
    assert!(d(VERSEMENT, seq_ok(), DISTRIB));
    assert!(!d(VERSEMENT, seq_ok() - 2, DISTRIB), "trop tôt : refusé");
    assert!(!d(VERSEMENT, seq_ok(), 7), "mauvaise clé : refusé");
    assert!(!d(VERSEMENT, seq_ok(), PROPRIO), "clé du propriétaire à la place de la distribution : refusé");
    assert!(!d(CP as u64, (CP as u64) * R as u64 / CP as u64 + 1, DISTRIB), "au-delà de la capacité : refusé");
    assert!(!d(FEE * 3, seq_ok(), DISTRIB), "frais supérieurs au quart du versement : refusé");
}

#[test]
fn niveau_strict_la_distribution_exige_aussi_le_proprietaire() {
    let m = monde(true, &[2]);
    let (_, s, f) = &m.agents[0];
    assert!(!distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &m.preuves[0], 0, DISTRIB, false), "clé de distribution seule : refusé");
    assert!(distribuer(&m, spk(s), VERSEMENT, seq_ok(), f, &m.preuves[0], 0, DISTRIB, true), "deux signatures : accepté");
}

#[test]
fn la_boucle_le_gel_de_l_agent_revient_au_principal_celui_du_principal_au_secours() {
    let m = monde(false, &[2]);
    let (c, s, _) = &m.agents[0];
    let (mp, msp) = (spk(&m.principal), spk(&m.sas_p));
    let aucune = None;
    // Le versement du principal entre dans le coffre de l'agent, sans clé.
    assert!(passe(&[(c, VA, "absorb", None, Some(LIGNEE_A)), (s, VERSEMENT, "recharger", None, aucune)], vec![liee(VA + C as u64, spk(c), LIGNEE_A, 0)]));
    // Gel de l'agent (propriétaire) → sas du principal : accepté ; vers le secours ou un tiers : refusé.
    let gel = |vers: ScriptPublicKey| passe(&[(c, VA, "ownerControl", Some(PROPRIO), Some(LIGNEE_A))], vec![libre(VA - FEE, vers)]);
    assert!(gel(msp.clone()), "gel de l'agent → sas du principal : accepté");
    assert!(!gel(p2pk(SECOURS)), "gel de l'agent → secours : refusé (il revient au principal)");
    assert!(!gel(p2pk(8)), "gel de l'agent → tiers : refusé");
    // Dépôt bloqué dans le sas de l'agent → sas du principal.
    assert!(passe(&[(s, VERSEMENT, "retour", Some(PROPRIO), aucune)], vec![libre(VERSEMENT - FEE, msp.clone())]), "sas de l'agent → sas du principal");
    assert!(!passe(&[(s, VERSEMENT, "retour", Some(PROPRIO), aucune)], vec![libre(VERSEMENT - FEE, p2pk(SECOURS))]), "sas de l'agent → secours : refusé");
    // Le sas du principal reverse au principal, sans clé, si le montant atteint sa capacité.
    let g = CP as u64 + F;
    assert!(passe(&[(&m.principal, V, "absorb", None, Some(LIGNEE_P)), (&m.sas_p, g, "recharger", None, aucune)], vec![liee(V + CP as u64, mp.clone(), LIGNEE_P, 0)]), "retour au principal, sans clé");
    assert!(!passe(&[(&m.principal, V, "absorb", None, Some(LIGNEE_P)), (&m.sas_p, CP as u64 / 2, "recharger", None, aucune)], vec![liee(V + CP as u64 / 2 - FEE, mp.clone(), LIGNEE_P, 0)]), "petit montant : pas encore");
    // Gel du principal → secours seulement.
    let gelp = |vers: ScriptPublicKey| passe(&[(&m.principal, V, "ownerControl", Some(PROPRIO), Some(LIGNEE_P))], vec![libre(V - FEE, vers)]);
    assert!(gelp(p2pk(SECOURS)), "gel du principal → secours : accepté");
    assert!(!gelp(msp.clone()), "gel du principal → son propre sas : refusé");
    assert!(!gelp(spk(s)), "gel du principal → sas d'un agent : refusé");
    assert!(!gelp(p2pk(8)), "gel du principal → tiers : refusé");
}

#[test]
fn les_petits_montants_se_regroupent_dans_le_sas_du_principal_sans_rien_perdre() {
    let m = monde(false, &[2]);
    let msp = spk(&m.sas_p);
    let n = None;
    let (a, b) = (VA, 2 * VA);
    assert!(passe(&[(&m.sas_p, a, "regrouper", None, n), (&m.sas_p, b, "regrouper", None, n)], vec![libre(a + b, msp.clone())]), "deux pièces → une, sans perte");
    assert!(!passe(&[(&m.sas_p, a, "regrouper", None, n), (&m.sas_p, b, "regrouper", None, n)], vec![libre(a + b - 1, msp.clone())]), "un sompi prélevé : refusé");
    assert!(!passe(&[(&m.sas_p, a, "regrouper", None, n), (&m.sas_p, b, "regrouper", None, n)], vec![libre(a + b, p2pk(8))]), "vers un tiers : refusé");
    assert!(!passe(&[(&m.sas_p, a, "regrouper", None, n), (&m.sas_p, b, "regrouper", None, n)], vec![libre(a, msp.clone()), libre(b, p2pk(8))]), "une part détournée : refusé");
    // Un sas d'agent ne peut pas se fondre dans le sas du principal par cette voie.
    let s = &m.agents[0].1;
    assert!(!passe(&[(&m.sas_p, a, "regrouper", None, n), (s, b, "regrouper", None, n)], vec![libre(a + b, msp.clone())]), "deux sas différents : refusé");
}
