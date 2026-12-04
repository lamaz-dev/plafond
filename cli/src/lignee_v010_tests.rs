// Red team du cœur v0.10 (destinataire imposé facultatif dans `pay`), 3 déc. 2026.
// Note : spec/red-team/coeur-v0.10-2026-12-03.md. Lecture du bytecode : spec/coeur-v0.10-bytecode.md.
// Ce fichier est inclus dans `lignee::tests` (banc d'essai : vrai moteur de script de Kaspa, lignées
// validées par la fonction du nœud). Trois coffres sont comparés partout :
//   - le cœur v0.9.2 (`vrai()`), la référence relue ;
//   - le cœur v0.10 libre (`v010_libre()`, empreinte nulle) : il doit se comporter comme la v0.9.2 ;
//   - le cœur v0.10 à destinataire imposé (`v010_impose()`) : le destinataire est la clé 10, le
//     bénéficiaire de toutes les transactions du banc ; il doit se comporter comme la v0.9.2, moins
//     les paiements vers un autre script.

use kaspa_addresses::{Address, Prefix, Version};

pub(super) const AUTRE_TIERS: &str = "destinataire imposé : paiement vers un autre tiers";
pub(super) const VERS_RETOUR: &str = "destinataire imposé : paiement vers l'adresse de retour";
pub(super) const TROISIEME_SORTIE: &str = "destinataire imposé : le destinataire reçoit une miette, une troisième sortie part chez un tiers";
const PAIEMENT: &str = "paiement de l'agent";

/// La même clé que `p2pk(b)`, sous la forme ECDSA (autre script, autre adresse).
fn ecdsa(b: u8) -> ScriptPublicKey {
    pay_to_address_script(&Address::new(Prefix::Testnet, Version::PubKeyECDSA, &k(b).public_key().serialize()))
}
/// Adresse « script » (P2SH) dont le script de dépense est celui de `spk`.
fn p2sh_de(spk: &ScriptPublicKey) -> ScriptPublicKey {
    kaspa_txscript::pay_to_script_hash_script(spk.script())
}

/// Paiement de l'agent, à pleine capacité, après une période entière : seule la sortie 0 varie.
fn paiement_vers(b: &Banc, spk: &ScriptPublicKey) -> Essai {
    monter(&[sg(&b.coffre, V, "pay", 2).dans(x_id())], &[o(C - FR, spk), la(V - C, &vault_spk(&b.coffre), x_id(), 0)], R)
}

/// DÉTOURNEMENTS : paiements permis en montant et en temps, vers un autre script que le
/// destinataire imposé (clé 10). Chacun est accepté par un coffre libre (témoin : seule la règle du
/// destinataire peut le refuser) et doit être refusé par un coffre à destinataire imposé.
pub(super) fn detournements(b: &Banc) -> Vec<(&'static str, Essai)> {
    let x = p2pk(10);
    let mut plus_long = x.script().to_vec();
    plus_long.push(0x61); // OpNop ajouté à la fin du script du destinataire
    let tronque = x.script()[..x.script().len() - 1].to_vec();
    vec![
        (AUTRE_TIERS, paiement_vers(b, &p2pk(12))),
        ("destinataire imposé : paiement vers l'adresse de l'agent", paiement_vers(b, &p2pk(2))),
        ("destinataire imposé : paiement vers l'adresse du propriétaire", paiement_vers(b, &p2pk(1))),
        (VERS_RETOUR, paiement_vers(b, &p2pk(11))),
        ("destinataire imposé : paiement vers un autre coffre", paiement_vers(b, &vault_spk(&b.autre))),
        ("destinataire imposé : paiement vers le sas du coffre", paiement_vers(b, &vault_spk(&b.sas))),
        // Même clé que le destinataire, autre forme de script : ce n'est pas le même script.
        ("destinataire imposé : la clé du destinataire sous forme ECDSA", paiement_vers(b, &ecdsa(10))),
        ("destinataire imposé : le script du destinataire enveloppé dans une adresse script (P2SH)", paiement_vers(b, &p2sh_de(&x))),
        // L'empreinte couvre la version du script (2 octets) et le script entier, pas un préfixe.
        ("destinataire imposé : même script, autre version de script", paiement_vers(b, &ScriptPublicKey::from_vec(1, x.script().to_vec()))),
        ("destinataire imposé : script du destinataire allongé d'un octet", paiement_vers(b, &ScriptPublicKey::from_vec(0, plus_long))),
        ("destinataire imposé : script du destinataire tronqué d'un octet", paiement_vers(b, &ScriptPublicKey::from_vec(0, tronque))),
        ("destinataire imposé : script vide", paiement_vers(b, &ScriptPublicKey::from_vec(0, vec![]))),
    ]
}

/// CONTOURNEMENTS : façons de faire sortir de l'argent vers un tiers, ou vers le destinataire par
/// une autre entrée que `pay`. Refusés par tous les coffres (v0.9.2, v0.10 libre, v0.10 imposé).
pub(super) fn contournements(b: &Banc) -> Vec<(&'static str, Essai)> {
    let (m, x, tiers12) = (vault_spk(&b.coffre), p2pk(10), p2pk(12));
    let pay = sg(&b.coffre, V, "pay", 2).dans(x_id());
    let ctrl = sg(&b.coffre, V, "ownerControl", 1).dans(x_id());
    let absorb = sc(&b.coffre, V, "absorb").dans(x_id());
    vec![
        (TROISIEME_SORTIE, monter(&[pay.clone()], &[o(1_000, &x), la(V - C, &m, x_id(), 0), o(C - FR - 1_000, &tiers12)], R)),
        ("destinataire imposé : sorties inversées (le destinataire en sortie 1)", monter(&[pay.clone()], &[la(V - C, &m, x_id(), 0), o(C - FR, &x)], R)),
        ("destinataire imposé : le destinataire seul, sans le reste au coffre", monter(&[pay.clone()], &[o(V - FR, &x)], R)),
        ("destinataire imposé : pièce d'un tiers ajoutée en entrée, sa valeur vers le destinataire", monter(&[pay.clone(), tiers(12, C)], &[o(2 * C - FR, &x), la(V - C, &m, x_id(), 0)], R)),
        // Les autres entrées du coffre ne paient pas le destinataire : il n'est pas l'adresse de retour.
        ("destinataire imposé : l'agent signe un gel vers le destinataire", monter(&[sg(&b.coffre, V, "ownerControl", 2).dans(x_id())], &[o(V - FR, &x)], 0)),
        ("destinataire imposé : clé du propriétaire, gel vers le destinataire", monter(&[ctrl.clone()], &[o(V - FR, &x)], 0)),
        ("destinataire imposé : clé du propriétaire, retrait partiel vers le destinataire", monter(&[ctrl.clone()], &[l(V / 2 - FR, &m), o(V / 2, &x)], 2 * R)),
        ("destinataire imposé : regonflement sans clé dont la pièce part chez le destinataire", monter(&[absorb.clone(), tiers(12, 2 * C)], &[l(V + C, &x), o(C - FR, &tiers12)], 0)),
        ("destinataire imposé : dépôt du sas renvoyé au destinataire", monter(&[sg(&b.sas, D, "retour", 1)], &[o(D - FR, &x)], 0)),
        ("destinataire imposé : dépôt du sas versé au destinataire", monter(&[absorb.clone(), sc(&b.sas, D, "recharger")], &[l(V + D - FR, &x)], 0)),
    ]
}

/// Toutes les attaques d'un banc : celles de la v0.9.2, plus, pour un coffre à destinataire imposé,
/// les détournements et les contournements.
pub(super) fn toutes_les_attaques(b: &Banc, impose: bool) -> Vec<(&'static str, Essai)> {
    let mut a = attaques(b);
    a.extend(contournements(b));
    if impose {
        a.extend(detournements(b));
    }
    a
}

/// TOUT LE BANC DE LA v0.9.2 REJOUÉ SUR LA v0.10. Les mêmes transactions légitimes passent et les
/// mêmes attaques nommées sont refusées, que le coffre soit libre ou à destinataire imposé (le
/// bénéficiaire du banc est alors le destinataire). `ownerControl`, `absorb` et le sas n'ont rien
/// gagné ni perdu.
#[test]
fn v010_tout_le_banc_de_la_v092_rejoue() {
    let (reference, libre, impose) = (vrai(), v010_libre(), v010_impose());
    let n_legit = legitimes(&reference).len();
    let n_att = attaques(&reference).len();
    for (quel, b) in [("libre", &libre), ("destinataire imposé", &impose)] {
        let legit = legitimes(b);
        assert_eq!(legit.len(), n_legit);
        for (nom, essai) in &legit {
            assert!(acceptee(essai), "v0.10 {quel} : refusé à tort : {nom}");
        }
        let att = toutes_les_attaques(b, quel != "libre");
        for (nom, essai) in &att {
            assert!(!acceptee(essai), "v0.10 {quel} : attaque acceptée : {nom}");
        }
        let noms: std::collections::HashSet<&str> = att.iter().map(|a| a.0).collect();
        assert_eq!(noms.len(), att.len(), "deux attaques portent le même nom");
        assert!(att.len() >= n_att + contournements(b).len());
    }
    // Témoins : chaque détournement passe sur un coffre libre (v0.9.2 et v0.10) ; seule la règle
    // du destinataire le refuse. Les contournements, eux, ne passent nulle part.
    for b in [&reference, &libre] {
        for (nom, essai) in detournements(b) {
            assert!(acceptee(&essai), "témoin : sur un coffre libre, « {nom} » doit passer");
        }
        for (nom, essai) in contournements(b) {
            assert!(!acceptee(&essai), "contournement accepté par un coffre libre : {nom}");
        }
    }
    // Les trois coffres ont trois adresses, et le sas suit le coffre (il en contient l'empreinte).
    let adresses: std::collections::HashSet<ScriptPublicKey> = [&reference, &libre, &impose].iter().flat_map(|b| [vault_spk(&b.coffre), vault_spk(&b.sas)]).collect();
    assert_eq!(adresses.len(), 6, "v0.9.2, v0.10 libre et v0.10 imposé : coffres et sas tous distincts");
    eprintln!(
        "v0.10 libre et imposé : {n_legit} transactions légitimes acceptées, {n_att} attaques de la v0.9.2 refusées, {} contournements refusés, {} détournements refusés (imposé) et acceptés (libre, témoin)",
        contournements(&impose).len(),
        detournements(&impose).len()
    );
}

/// Le destinataire est un SCRIPT, quel qu'il soit : adresse à clé (Schnorr ou ECDSA), adresse
/// script (P2SH, par exemple le sas d'un autre coffre). Pour chacun : lui seul est payé, et la
/// même clé sous une autre forme ne l'est pas.
#[test]
fn v010_formes_de_destinataire() {
    let autre_sas = vault_spk(&vrai().sas);
    let formes = [("clé Schnorr", p2pk(10)), ("clé ECDSA", ecdsa(10)), ("adresse script (P2SH)", p2sh_de(&p2pk(10))), ("sas d'un autre coffre", autre_sas)];
    for (nom, dest) in &formes {
        let b = banc_de(crate::coeur::SOURCE_V010, SOURCE, Some(crate::sequestre::spk_hash(dest)));
        assert!(acceptee(&paiement_vers(&b, dest)), "destinataire {nom} : paiement refusé à tort");
        for (autre_nom, autre) in formes.iter().filter(|f| f.1 != *dest) {
            assert!(!acceptee(&paiement_vers(&b, autre)), "destinataire {nom} : paiement accepté vers {autre_nom}");
        }
    }
    // L'empreinte calculée par l'outil est celle que le script calcule : version (2 octets, gros
    // boutiste) puis script. Une empreinte du script SANS la version ne désigne personne.
    let x = p2pk(10);
    let sans_version: [u8; 32] = blake2b_simd::Params::new().hash_length(32).hash(x.script()).as_bytes().try_into().unwrap();
    assert_ne!(sans_version, crate::sequestre::spk_hash(&x));
    let b = banc_de(crate::coeur::SOURCE_V010, SOURCE, Some(sans_version));
    assert!(!acceptee(&paiement_vers(&b, &x)), "empreinte sans la version du script : le coffre ne peut payer personne");
    // Le coffre ne peut pas être son propre destinataire (il faudrait un point fixe de blake2b) ;
    // et même en libre, la sortie 0 n'est jamais le coffre.
    for b in [v010_libre(), v010_impose()] {
        assert!(!acceptee(&paiement_vers(&b, &vault_spk(&b.coffre))), "paiement vers le coffre lui-même");
    }
}

/// DESTINATAIRE = ADRESSE DE RETOUR (l'outil refuse d'en créer ; le réseau, lui, l'accepte). Rien de
/// plus ne sort : l'agent paie l'adresse de retour au rythme et au plafond du contrat, et elle seule ;
/// le gel et le retrait partiel restent ceux du propriétaire. Aucune règle ne se neutralise.
#[test]
fn v010_destinataire_egal_a_l_adresse_de_retour() {
    let rt = p2pk(11);
    let b = banc_de(crate::coeur::SOURCE_V010, SOURCE, Some(crate::sequestre::spk_hash(&rt)));
    let m = vault_spk(&b.coffre);
    let pay = sg(&b.coffre, V, "pay", 2).dans(x_id());
    assert!(acceptee(&paiement_vers(&b, &rt)), "l'agent paie l'adresse de retour, au rythme permis");
    assert!(!acceptee(&paiement_vers(&b, &p2pk(10))) && !acceptee(&paiement_vers(&b, &p2pk(2))), "et personne d'autre");
    assert!(!acceptee(&monter(&[pay.clone()], &[o(C - FR, &rt), la(V - C, &m, x_id(), 0)], R - 1)), "pas plus vite");
    assert!(!acceptee(&monter(&[pay.clone()], &[o(C - FR + 1, &rt), la(V - C - 1, &m, x_id(), 0)], 2 * R)), "pas plus que le plafond");
    assert!(!acceptee(&monter(&[pay.clone()], &[o(V - FR, &rt)], 2 * R)), "pas tout le coffre d'un coup");
    assert!(!acceptee(&monter(&[sg(&b.coffre, V, "ownerControl", 2).dans(x_id())], &[o(V - FR, &rt)], 0)), "l'agent ne gèle pas");
    assert!(acceptee(&monter(&[sg(&b.coffre, V, "ownerControl", 1).dans(x_id())], &[o(V - FR, &rt)], 0)), "le propriétaire gèle, comme avant");
}

/// LE SAS EST LIÉ AU SCRIPT DU COFFRE, DONC À SON DESTINATAIRE, SUR LE RÉSEAU. Un dépôt fait au sas
/// du coffre libre des mêmes clés ne se verse pas dans le coffre à destinataire imposé, ni l'inverse :
/// le sas compare l'empreinte du script de l'entrée 0.
#[test]
fn v010_sas_lie_au_script_du_coffre() {
    let (libre, impose) = (v010_libre(), v010_impose());
    let verser = |coffre: &Banc, sas: &Banc| monter(&[sc(&coffre.coffre, V, "absorb").dans(x_id()), sc(&sas.sas, D, "recharger")], &[l(V + D - FR, &vault_spk(&coffre.coffre))], 0);
    assert!(acceptee(&verser(&libre, &libre)) && acceptee(&verser(&impose, &impose)), "témoins");
    assert!(!acceptee(&verser(&impose, &libre)), "dépôt du sas du coffre libre versé dans le coffre à destinataire imposé");
    assert!(!acceptee(&verser(&libre, &impose)), "dépôt du sas du coffre à destinataire imposé versé dans le coffre libre");
    assert!(!acceptee(&verser(&vrai(), &impose)) && !acceptee(&verser(&impose, &vrai())), "ni avec le coffre v0.9.2 des mêmes clés");
}

/// LIMITE D1 (ouverte, documentée). Le contrat fixe le SCRIPT de la sortie 0, pas sa valeur : la
/// dépense `spent` compte le paiement ET les frais. Une clé d'agent volée ne peut payer que le
/// destinataire, mais elle peut lui donner une miette et laisser le reste de sa dépense aux
/// mineurs (frais), au rythme du contrat. Ce n'est ni un vol vers une adresse choisie, ni un
/// dépassement : la borne de perte est inchangée, et c'est déjà le cas en v0.9.2. Mais « l'agent
/// ne peut payer que le destinataire » ne veut pas dire « tout ce que l'agent dépense arrive au
/// destinataire ». Figé ici pour que cela ne change pas sans être vu.
#[test]
fn v010_limite_d1_la_depense_peut_partir_en_frais() {
    let b = v010_impose();
    let (m, x) = (vault_spk(&b.coffre), p2pk(10));
    let pay = sg(&b.coffre, V, "pay", 2).dans(x_id());
    // 1 sompi au destinataire, C − 1 aux mineurs, après une période entière : accepté.
    assert!(acceptee(&monter(&[pay.clone()], &[o(1, &x), la(V - C, &m, x_id(), 0)], R)), "limite D1 : la dépense part en frais");
    // Même une sortie nulle vers le destinataire satisfait le script (le réseau, lui, la refuse :
    // règle de consensus hors script, non exécutée par ce banc).
    assert!(acceptee(&monter(&[pay.clone()], &[o(0, &x), la(V - C, &m, x_id(), 0)], R)));
    // Ce qui borne cette fuite : le plafond et le rythme, comme pour un paiement.
    assert!(!acceptee(&monter(&[pay.clone()], &[o(1, &x), la(V - C - 1, &m, x_id(), 0)], 2 * R)), "un sompi au-delà du plafond");
    assert!(!acceptee(&monter(&[pay.clone()], &[o(1, &x), la(V - C, &m, x_id(), 0)], R - 1)), "un cran avant le rythme");
    // Et l'outil, lui, ne construit jamais cela : ses frais sont fixes (`FEE`).
    let c = Coeur { destinataire: Some(dest_x()), ..coeur_avec(2, C as i64) };
    let tx = build_pay(&c, (op_essai(0), V), x_id(), x, C - FEE, FEE, &k(2), None).unwrap();
    assert_eq!(V - tx.outputs.iter().map(|o| o.value).sum::<u64>(), FEE);
}

/// LIMITE F2 (héritée de la v0.9.2, reclassée). La pièce payée au destinataire peut naître marquée
/// d'une lignée NEUVE (genèse autorisée par l'entrée du coffre) : `pay` ne l'interdit pas. En
/// v0.9.2 l'agent choisissait son bénéficiaire ; en v0.10 le destinataire est un tiers fixé, qui
/// peut recevoir d'une clé d'agent volée des pièces que son portefeuille n'affiche peut-être pas.
/// L'argent reste à son script, dépensable par lui. Elle ne peut pas entrer dans la lignée du coffre.
#[test]
fn v010_limite_f2_piece_du_destinataire_marquee() {
    for b in [vrai(), v010_libre(), v010_impose()] {
        let (m, x) = (vault_spk(&b.coffre), p2pk(10));
        let pay = sg(&b.coffre, V, "pay", 2).dans(x_id());
        assert!(acceptee(&monter(&[pay.clone()], &[genese(0, C - FR, &x, 0), la(V - C, &m, x_id(), 0)], R)), "limite F2 : pièce payée marquée d'une lignée neuve");
        assert!(!acceptee(&monter(&[pay.clone()], &[la(C - FR, &x, x_id(), 0), la(V - C, &m, x_id(), 0)], R)), "le destinataire n'entre pas dans la lignée du coffre");
    }
}

/// LE BYTECODE v0.10 EST CELUI DE LA v0.9.2 PLUS UN BLOC (spec/coeur-v0.10-bytecode.md). Vérifié
/// octet par octet, pour un coffre libre et pour un coffre à destinataire imposé :
///   - octets 0–104 : ceux de la v0.9.2 (aiguillage, signature, gardes, forme, sorties 1 et 0) ;
///   - octets 105–213 : le bloc ajouté, 109 octets (empreinte nulle, empreinte du destinataire,
///     comparaison, `OpIf`, empreinte de la sortie 0, comparaison, `OpVerify`, `OpEndIf`) ;
///   - octets 214–268 : la suite de `pay` de la v0.9.2 (lignée, plafond, rythme), à l'identique ;
///   - octet 269 : un `OpDrop` de plus (la variable `libre` est retirée de la pile) ;
///   - octets 270–659 : la fin de `pay`, `ownerControl` et `absorb` de la v0.9.2, à l'identique.
/// Le destinataire n'apparaît qu'à deux endroits, tous deux dans le bloc.
#[test]
fn v010_bytecode_v092_plus_un_bloc() {
    let r = Coeur { owner: crate::xonly(&k(1)), agent: crate::xonly(&k(2)), capacite: crate::CAPACITY, periode: crate::JOUR_DAA, retour: Some(empreinte(&p2pk(1))), destinataire: None };
    let b2 = |d: &[u8]| hex::encode(blake2b_simd::Params::new().hash_length(32).hash(d).as_bytes());
    let v092 = crate::bytecode(&r.artifact_v092().unwrap());
    assert_eq!((v092.len(), b2(&v092).as_str()), (550, "78375a86a323cb215a46c0b334b12c4bc52e3cc9e9307fc374efca2416658edc"), "bytecode v0.9.2 de référence");
    let reference: [u8; 32] = crate::sequestre::spk_hash(&p2pk(3));
    for (dest, empreinte_attendue) in [(None, "fc61dd81f5e6a9b74de0789f6da718ad9d13397f4b3a4c704b74a74f73834455"), (Some(reference), "e2f28bc062139da34d4003f54148bb399bafd977a57d6847d32885bac496e6df")] {
        let v010 = crate::bytecode(&r.artifact_v010(dest).unwrap());
        assert_eq!((v010.len(), b2(&v010).as_str()), (660, empreinte_attendue), "bytecode v0.10 de référence (contracts/EMPREINTES.txt)");
        let d = dest.unwrap_or([0u8; 32]);
        let mut bloc = vec![0x20];
        bloc.extend([0u8; 32]); // push 32 : l'empreinte nulle (`libre`)
        bloc.push(0x20);
        bloc.extend(d); // push 32 : destinataireSpkHash
        bloc.extend([0x78, 0x87, 0x91, 0x63]); // OpOver OpEqual OpNot OpIf : si destinataire ≠ libre
        bloc.extend([0x00, 0xc3, 0xaa, 0x20]); // 0 OpTxOutputSpk OpBlake2b push 32
        bloc.extend(d); // destinataireSpkHash
        bloc.extend([0x87, 0x69, 0x68]); // OpEqual OpVerify OpEndIf
        assert_eq!(bloc.len(), 109);
        assert_eq!(&v010[..105], &v092[..105], "début de pay : v0.9.2 à l'identique");
        assert_eq!(&v010[105..214], &bloc[..], "le bloc du destinataire imposé");
        assert_eq!(&v010[214..269], &v092[105..160], "suite de pay : v0.9.2 à l'identique");
        assert_eq!(v010[269], 0x75, "un OpDrop de plus : la variable libre");
        assert_eq!(&v010[270..], &v092[160..], "fin de pay, ownerControl, absorb : v0.9.2 à l'identique");
        // L'empreinte du destinataire ne figure nulle part ailleurs dans le script.
        if dest.is_some() {
            assert_eq!(v010.windows(32).filter(|w| *w == d).count(), 2);
        }
    }
    // Deux coffres v0.10 de mêmes réglages ne diffèrent que par les deux copies de l'empreinte.
    let (a, b) = (crate::bytecode(&r.artifact_v010(None).unwrap()), crate::bytecode(&r.artifact_v010(Some(reference)).unwrap()));
    let differents: Vec<usize> = (0..a.len()).filter(|i| a[*i] != b[*i]).collect();
    assert!(differents.iter().all(|i| (139..171).contains(i) || (179..211).contains(i)), "octets différents hors des deux empreintes : {differents:?}");
    // Pour la lecture opcode par opcode : PLAFOND_EXPORT_V010=<dossier> écrit les trois bytecodes.
    if let Ok(dir) = std::env::var("PLAFOND_EXPORT_V010") {
        std::fs::write(format!("{dir}/coeur-v0.9.2.hex"), hex::encode(&v092)).unwrap();
        std::fs::write(format!("{dir}/coeur-v0.10-libre.hex"), hex::encode(&a)).unwrap();
        std::fs::write(format!("{dir}/coeur-v0.10-impose.hex"), hex::encode(&b)).unwrap();
    }
}

/// Une transaction `pay` tirée au hasard, montée de la même façon sur un banc donné.
#[derive(Clone, Debug)]
struct Tirage {
    valeur: u64,
    montant: u64,
    frais: u64,
    seq: u64,
    /// Script de la sortie payée (indice dans `scripts_du_tirage`).
    qui: usize,
    signe: u8,
    forme: u8,
    dans_la_lignee: bool,
}
const N_SCRIPTS: usize = 9;
fn scripts_du_tirage(b: &Banc) -> [ScriptPublicKey; N_SCRIPTS] {
    let x = p2pk(10);
    [x.clone(), x.clone(), x.clone(), p2pk(12), p2pk(11), p2pk(2), vault_spk(&b.coffre), ecdsa(10), p2sh_de(&x)]
}
fn monter_tirage(b: &Banc, t: &Tirage) -> Option<Essai> {
    let m = vault_spk(&b.coffre);
    let spk = &scripts_du_tirage(b)[t.qui];
    let reste = t.valeur.checked_sub(t.montant)?.checked_sub(t.frais)?;
    let mut entree = sg(&b.coffre, t.valeur, "pay", t.signe);
    if t.dans_la_lignee {
        entree = entree.dans(x_id());
    }
    let sorties = match t.forme {
        0 => vec![o(t.montant, spk), o(reste, &m)],
        1 => vec![la(reste, &m, x_id(), 0), o(t.montant, spk)],
        2 => vec![o(t.montant / 2, spk), la(reste, &m, x_id(), 0), o(t.montant - t.montant / 2, &p2pk(12))],
        3 => vec![genese(0, t.montant, spk, 0), la(reste, &m, x_id(), 0)],
        4 => vec![la(t.montant, spk, x_id(), 0), la(reste, &m, x_id(), 0)],
        5 => vec![o(t.montant + reste, spk)],
        _ => vec![o(t.montant, spk), la(reste, &m, x_id(), 0)],
    };
    Some(monter(&[entree], &sorties, t.seq))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(400)))]
    /// DIFFÉRENTIEL. Pour toute transaction `pay` tirée au hasard (montant, frais, verrou, script
    /// payé, signataire, forme des sorties, lignée) :
    ///   - le cœur v0.10 libre rend le même verdict que le cœur v0.9.2 ;
    ///   - le cœur v0.10 à destinataire imposé accepte si et seulement si le cœur v0.9.2 accepte
    ///     ET que la sortie 0 porte exactement le script du destinataire.
    /// Donc la v0.10 n'accepte RIEN que la v0.9.2 refuse, et ne refuse en plus que les autres
    /// bénéficiaires.
    #[test]
    fn v010_differentiel_avec_la_v092(
        valeur in prop_oneof![Just(V), C / 2..2 * V],
        montant in prop_oneof![4 => 0u64..=C, 1 => C - FR - 2..=C + 2],
        frais in prop_oneof![3 => Just(FR), 1 => 0u64..=C, 1 => Just(0u64)],
        seq in prop_oneof![3 => Just(R), 3 => 0u64..2 * R, 1 => Just(SEQUENCE_LOCK_TIME_DISABLED | R)],
        qui in 0usize..N_SCRIPTS,
        signe in prop_oneof![8 => Just(2u8), 1 => Just(1u8), 1 => Just(10u8)],
        forme in 0u8..12,
        dans_la_lignee in prop_oneof![9 => Just(true), 1 => Just(false)],
    ) {
        let t = Tirage { valeur, montant, frais, seq, qui, signe, forme, dans_la_lignee };
        let (reference, libre, impose) = (vrai(), v010_libre(), v010_impose());
        let (Some(e092), Some(el), Some(ei)) = (monter_tirage(&reference, &t), monter_tirage(&libre, &t), monter_tirage(&impose, &t)) else { return Ok(()) };
        let a092 = acceptee(&e092);
        prop_assert_eq!(acceptee(&el), a092, "v0.10 libre et v0.9.2 en désaccord : {:?}", t);
        let au_destinataire = crate::sequestre::spk_hash(&ei.0.outputs[0].script_public_key) == dest_x();
        prop_assert_eq!(acceptee(&ei), a092 && au_destinataire, "v0.10 imposé : verdict inattendu : {:?}", t);
    }
}

/// Le différentiel n'est pas vide de sens : sur un échantillon fixe, on rencontre bien les trois
/// cas (accepté partout ; accepté en libre et refusé en imposé ; refusé partout).
#[test]
fn v010_differentiel_les_trois_cas_existent() {
    let (reference, impose) = (vrai(), v010_impose());
    let t = |qui: usize, montant: u64| Tirage { valeur: V, montant, frais: FR, seq: R, qui, signe: 2, forme: 6, dans_la_lignee: true };
    let verdicts = |t: &Tirage| (acceptee(&monter_tirage(&reference, t).unwrap()), acceptee(&monter_tirage(&impose, t).unwrap()));
    assert_eq!(verdicts(&t(0, C - FR)), (true, true), "au destinataire, au plafond");
    assert_eq!(verdicts(&t(3, C - FR)), (true, false), "à un autre tiers");
    assert_eq!(verdicts(&t(0, C - FR + 1)), (false, false), "au destinataire, un sompi au-delà du plafond");
    assert_eq!(verdicts(&t(6, C - FR)), (false, false), "au coffre lui-même");
}

/// LES TRANSACTIONS DE L'OUTIL POUR UN COFFRE À DESTINATAIRE IMPOSÉ : genèse, paiement, versement
/// sans clé, gel, retrait partiel, fermeture, retour d'un dépôt. Chacune est acceptée par le vrai
/// moteur avec le script v0.11 (celui que l’outil crée), dans les budgets de calcul et les frais de la v0.9.2 (le script est
/// plus long de 110 octets : la masse et le calcul sont mesurés ici).
#[test]
fn v011_transactions_de_l_outil() {
    let (x, rt) = (p2pk(10), p2pk(11));
    let libre = coeur_avec(2, C as i64);
    let c = Coeur { destinataire: Some(dest_x()), ..libre.clone() };
    let art = c.artifact_lignee().unwrap();
    assert_eq!(crate::bytecode(&art), crate::bytecode(&c.artifact_v011(Some(dest_x())).unwrap()), "destinataire imposé : script v0.11");
    assert_eq!(crate::bytecode(&libre.artifact_lignee().unwrap()), crate::bytecode(&libre.artifact_v092().unwrap()), "coffre libre : script v0.9.2");
    let m = vault_spk(&art);
    let op = |i: u32| TransactionOutpoint::new(TransactionId::from_bytes([9; 32]), i);

    // Genèse : les pièces naissent au script v0.10, dans une lignée ; elle dépend du destinataire.
    let fonds = [(op(0), UtxoEntry::new(3 * V, p2pk(1), 500, false, None))];
    let (genese, lignee) = build_genese(&c, &fonds, &[V, V], Some((V - FEE, p2pk(1))), &k(1)).unwrap();
    let entries: Vec<UtxoEntry> = fonds.iter().map(|f| f.1.clone()).collect();
    assert!(acceptee_a(&genese, &entries, 1_000), "genèse acceptée");
    assert!(genese.outputs[..2].iter().all(|o| o.script_public_key == m && o.covenant.map(|b| b.covenant_id) == Some(lignee)));
    assert_ne!(lignee, build_genese(&libre, &fonds, &[V, V], Some((V - FEE, p2pk(1))), &k(1)).unwrap().1, "autre destinataire, autre lignée");
    assert!(crate::masse::masses(&genese, &entries).unwrap().standard() && crate::garde_diffusion(&genese).is_ok());

    // Le sas de ce coffre contient l'empreinte du script v0.10 : il ne verse que dans CE coffre.
    let sas = Sas::pour(&c, lignee, FRAIS_MAX_DEFAUT).unwrap();
    let art_s = sas.artifact().unwrap();
    assert!(sas.verifier(&c).is_ok() && sas.verifier(&libre).is_err(), "le sas d'un coffre à destinataire imposé n'est pas celui du coffre libre");
    assert_ne!(vault_spk(&art_s), vault_spk(&Sas::pour(&libre, lignee, FRAIS_MAX_DEFAUT).unwrap().artifact().unwrap()));

    // Paiement au destinataire : accepté, dans le budget de calcul et les frais ordinaires.
    let piece = UtxoEntry::new(V, m.clone(), 1_000, false, Some(lignee));
    let pay = build_pay(&c, (op(1), V), lignee, x.clone(), C - FEE, FEE, &k(2), None).unwrap();
    let u_pay = script_entree(&pay, std::slice::from_ref(&piece), 0).expect("paiement au destinataire accepté");
    assert!(u_pay <= CB_PAY as u64, "budget du paiement v0.10 : {u_pay}");
    assert!(!acceptee_a(&pay, std::slice::from_ref(&piece), 1_000 + R - 1) && acceptee_a(&pay, std::slice::from_ref(&piece), 1_000 + R), "verrou relatif");
    let mp = crate::masse::masses(&pay, std::slice::from_ref(&piece)).unwrap();
    assert!(mp.standard() && mp.compute * 100 <= FEE && crate::masse::frais_relais(&pay) <= FEE && crate::garde_diffusion(&pay).is_ok(), "masse du paiement v0.10 : {} / {} / {}", mp.compute, mp.transient, mp.storage);
    // Le plus petit paiement possible reste celui de `masse.rs`.
    // v0.11 : l'outil paie au plus le quart du montant en frais (`frais_de_paiement`).
    let frais_de = |montant: u64| crate::coffre::frais_de_paiement(&c, montant);
    let masse_de = |montant: u64| {
        let tx = build_pay(&c, (op(1), V), lignee, x.clone(), montant, frais_de(montant), &k(2), None).unwrap();
        assert!(crate::masse::frais_relais(&tx) <= frais_de(montant), "frais de relais couverts pour {montant}");
        crate::masse::masses(&tx, std::slice::from_ref(&piece)).unwrap()
    };
    let (mut lo, mut hi) = (1_200_000u64, C / 2);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if masse_de(mid).standard() { hi = mid } else { lo = mid + 1 }
    }
    let petit = lo;
    assert!(masse_de(petit).standard() && !masse_de(petit - 1).standard() && (1_990_000..2_010_000).contains(&petit), "plus petit paiement v0.11 : {petit}");

    // L'OUTIL REFUSE CE QUE LE RÉSEAU REFUSERAIT : un autre bénéficiaire (comme un montant au-delà
    // de la capacité). Sans contrôle local, la transaction se construit et c'est le réseau qui refuse.
    assert!(build_pay(&c, (op(1), V), lignee, p2pk(12), C - FEE, FEE, &k(2), None).is_err(), "l'outil refuse un autre bénéficiaire que le destinataire imposé");
    assert!(build_pay(&c, (op(1), V), lignee, rt.clone(), C - FEE, FEE, &k(2), None).is_err(), "l'outil refuse l'adresse de retour comme bénéficiaire");
    assert!(build_pay(&c, (op(1), V), lignee, x.clone(), C, 1, &k(2), None).is_err(), "au-delà de la capacité");
    let tard = Some(u32::MAX as u64);
    let detourne = build_pay_sans_controle(&c, (op(1), V), lignee, p2pk(12), C - FEE, FEE, &k(2), tard).unwrap();
    assert!(detourne.inputs[0].signature_script.ends_with(&crate::bytecode(&art)) && script_entree(&detourne, std::slice::from_ref(&piece), 0).is_none(), "autre bénéficiaire : refusé par la règle, vrai script présenté");
    // Un coffre libre paie qui il veut, comme avant.
    assert!(build_pay(&libre, (op(1), V), lignee, p2pk(12), C - FEE, FEE, &k(2), None).is_ok());

    // Versement sans clé.
    let tx = build_recharger(&c, &sas, (op(1), V), (op(2), D), FRAIS_RECHARGE).unwrap();
    let er = vec![piece.clone(), UtxoEntry::new(D, vault_spk(&art_s), 2_000, false, None)];
    let (u0, u1) = (script_entree(&tx, &er, 0).expect("absorb accepté"), script_entree(&tx, &er, 1).expect("recharger accepté"));
    assert!(u0 <= CB_ABSORB as u64 && u1 <= CB_RECHARGER as u64, "budgets de calcul v0.10 : absorb {u0}, recharger {u1}");
    let mr = crate::masse::masses(&tx, &er).unwrap();
    assert!(mr.standard() && crate::masse::frais_relais(&tx) <= FRAIS_RECHARGE && crate::garde_diffusion(&tx).is_ok(), "masse du versement v0.10 : {} / {}", mr.compute, mr.storage);
    assert!(FRAIS_MAX_DEFAUT as u64 >= 3 * crate::masse::frais_relais(&tx), "le plafond du sas garde sa marge avec le script v0.10");
    // Le dépôt du sas d'un coffre libre ne se verse pas dans le coffre à destinataire imposé.
    let sas_libre = Sas::pour(&libre, lignee, FRAIS_MAX_DEFAUT).unwrap();
    assert!(build_recharger(&c, &sas_libre, (op(1), V), (op(2), D), FRAIS_RECHARGE).is_err(), "sas d'un autre coffre refusé par l'outil");

    // Gel, retrait partiel, fermeture, retour d'un dépôt : comme en v0.9.2.
    let gel = build_gel(&c, &[(op(1), V, Some(lignee))], &rt, FEE, &k(1)).unwrap();
    assert!(script_entree(&gel, std::slice::from_ref(&piece), 0).expect("gel accepté") <= CB_OWNER as u64);
    assert!(build_gel(&c, &[(op(1), V, Some(lignee))], &x, FEE, &k(1)).is_err(), "pas de gel vers le destinataire");
    let rp = build_retrait_partiel(&c, (op(1), V), lignee, &rt, 100_000_000, FEE, &k(1), None).unwrap();
    assert!(script_entree(&rp, std::slice::from_ref(&piece), 0).expect("retrait partiel accepté") <= CB_RETRAIT as u64);
    assert!(build_retrait_partiel(&c, (op(1), V), lignee, &x, 100_000_000, FEE, &k(1), None).is_err(), "pas de retrait vers le destinataire");
    assert!(crate::masse::masses(&rp, std::slice::from_ref(&piece)).unwrap().standard() && crate::masse::frais_relais(&rp) <= FEE);
    let fe = build_fermeture(&c, &sas, &[(op(1), V, Some(lignee)), (op(5), V, Some(lignee))], &[(op(2), D)], &rt, FEE, FRAIS_RECHARGE, &k(1)).unwrap();
    let ef = vec![piece.clone(), piece.clone(), UtxoEntry::new(D, vault_spk(&art_s), 0, false, None)];
    assert!(acceptee_a(&fe, &ef, 10_000) && fe.outputs.iter().all(|o| o.covenant.is_none() && o.script_public_key == rt), "fermeture : tout à l'adresse de retour");
    assert!(crate::masse::masses(&fe, &ef).unwrap().standard() && crate::garde_diffusion(&fe).is_ok());
    let retour = build_retour(&sas, &[(op(2), D)], &rt, FRAIS_RECHARGE, &k(1)).unwrap();
    assert!(script_entree(&retour, &[UtxoEntry::new(D, vault_spk(&art_s), 0, false, None)], 0).is_some(), "retour d'un dépôt");
    eprintln!("cœur v0.10 : {} octets ; pay = {u_pay} unité(s) de calcul, masse {} / {} / {} ; versement : masse {} / {}", crate::bytecode(&art).len(), mp.compute, mp.transient, mp.storage, mr.compute, mr.storage);
}

/// BUDGET DE CALCUL DE `pay`, QUELLE QUE SOIT LA FORME DU DESTINATAIRE. Le bloc ajouté coûte une
/// empreinte et deux comparaisons de plus ; le budget déclaré par l'outil (`CB_PAY`) est resté celui
/// de la v0.9.2. S'il ne suffisait plus pour une forme d'adresse (script plus long à hacher), aucun
/// paiement construit par l'outil ne passerait : coffre inutilisable pour l'agent. Mesuré ici pour
/// chaque forme, et avec les plus grands réglages permis (constantes les plus longues).
#[test]
fn v010_budget_de_calcul_selon_le_destinataire() {
    let op = TransactionOutpoint::new(TransactionId::from_bytes([9; 32]), 1);
    let x_l = x_id();
    let mesurer = |c: &Coeur, dest: &ScriptPublicKey, valeur: u64, montant: u64| {
        let piece = UtxoEntry::new(valeur, vault_spk(&c.artifact_lignee().unwrap()), 1_000, false, Some(x_l));
        let tx = build_pay(c, (op, valeur), x_l, dest.clone(), montant, FEE, &k(2), None).unwrap();
        script_entree(&tx, std::slice::from_ref(&piece), 0).expect("paiement accepté")
    };
    let libre = coeur_avec(2, C as i64);
    let reference = mesurer(&libre, &p2pk(10), V, C - FEE);
    let mut pire = 0;
    for (nom, dest) in [("clé Schnorr", p2pk(10)), ("clé ECDSA", ecdsa(10)), ("adresse script (P2SH)", p2sh_de(&p2pk(10)))] {
        let c = Coeur { destinataire: Some(crate::sequestre::spk_hash(&dest)), ..libre.clone() };
        let u = mesurer(&c, &dest, V, C - FEE);
        assert!(u <= CB_PAY as u64, "destinataire {nom} : {u} unités, budget déclaré {CB_PAY}");
        pire = pire.max(u);
        // Plus grands réglages permis : période maximale (2^32 − 1), capacité juste sous C × (R + 1) ≤ 2^63 − 1.
        let grand = Coeur { capacite: (i64::MAX / (crate::coeur::PERIODE_MAX + 1)) - 1, periode: crate::coeur::PERIODE_MAX, ..c.clone() };
        grand.verifier().unwrap();
        let v = grand.capacite as u64 * 2;
        let u = mesurer(&grand, &dest, v, 1_000_000_000);
        assert!(u <= CB_PAY as u64, "destinataire {nom}, grands réglages : {u} unités, budget déclaré {CB_PAY}");
        pire = pire.max(u);
    }
    eprintln!("pay : {reference} unité(s) de calcul en v0.9.2, au plus {pire} en v0.10 à destinataire imposé ; budget déclaré {CB_PAY}");
}

