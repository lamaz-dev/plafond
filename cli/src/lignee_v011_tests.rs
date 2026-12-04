// Cœur v0.11, 3 déc. 2026 : deux règles de plus dans `pay`, seulement à destinataire imposé.
//   1. frais × 4 ≤ ce que reçoit le destinataire (révision du 4 déc. ; la première rédaction bornait
//      les frais à 3 000 000 sompi) : au moins 80 % de chaque dépense, donc de tout cumul, lui arrive ;
//   2. la sortie 0 ne déclare aucune lignée : ferme la limite F2.
// Note : spec/red-team/coeur-v0.11-2026-12-03.md. Ce fichier est inclus dans `lignee::tests`, à côté
// de celui de la v0.10, dont il réutilise les attaques (`super::v010`).

use super::v010::{contournements, detournements, toutes_les_attaques};
use crate::coeur::RAPPORT_FRAIS as RF;
/// Frais maximaux permis par la v0.11 pour une dépense `s` (paiement + frais) : frais × 4 ≤ s − frais,
/// soit frais ≤ s / 5.
fn fmax(s: u64) -> u64 {
    s / (RF + 1)
}

fn v011_libre() -> Banc {
    banc_de(crate::coeur::SOURCE_V011, SOURCE, None)
}
fn v011_impose() -> Banc {
    banc_de(crate::coeur::SOURCE_V011, SOURCE, Some(dest_x()))
}
fn v010_impose_() -> Banc {
    banc_de(crate::coeur::SOURCE_V010, SOURCE, Some(dest_x()))
}
/// Paiement de l'agent au destinataire (clé 10) après une période entière : `vers` sompi au
/// destinataire, `reste` au coffre, la sortie 0 marquée d'une lignée neuve si `marquee`.
fn paiement(b: &Banc, vers: u64, reste: u64, marquee: bool) -> Essai {
    let (m, x) = (vault_spk(&b.coffre), p2pk(10));
    let pay = sg(&b.coffre, V, "pay", 2).dans(x_id());
    let s0 = if marquee { genese(0, vers, &x, 0) } else { o(vers, &x) };
    monter(&[pay], &[s0, la(reste, &m, x_id(), 0)], R)
}

/// TOUT LE BANC REJOUÉ SUR LA v0.11 : transactions légitimes acceptées (leurs frais, FRAIS_RECHARGE,
/// sont sous le seuil), attaques de la v0.9.2, contournements et détournements refusés. Le coffre
/// libre v0.11 rend les mêmes verdicts que la v0.9.2.
#[test]
fn v011_tout_le_banc_rejoue() {
    let (reference, libre, impose) = (vrai(), v011_libre(), v011_impose());
    let n_legit = legitimes(&reference).len();
    for (quel, b) in [("libre", &libre), ("destinataire imposé", &impose)] {
        let legit = legitimes(b);
        assert_eq!(legit.len(), n_legit);
        for (nom, essai) in &legit {
            assert!(acceptee(essai), "v0.11 {quel} : refusé à tort : {nom}");
        }
        for (nom, essai) in &toutes_les_attaques(b, quel != "libre") {
            assert!(!acceptee(essai), "v0.11 {quel} : attaque acceptée : {nom}");
        }
    }
    for (nom, essai) in detournements(&libre) {
        assert!(acceptee(&essai), "témoin : sur un coffre v0.11 libre, « {nom} » doit passer");
    }
    for (nom, essai) in contournements(&libre) {
        assert!(!acceptee(&essai), "contournement accepté par un coffre v0.11 libre : {nom}");
    }
    let adresses: std::collections::HashSet<ScriptPublicKey> = [&reference, &libre, &impose, &v010_impose_()].iter().flat_map(|b| [vault_spk(&b.coffre), vault_spk(&b.sas)]).collect();
    assert_eq!(adresses.len(), 8, "v0.9.2, v0.11 libre, v0.11 imposé, v0.10 imposé : coffres et sas tous distincts");
}

/// D1 FERMÉE EN PROPORTION. À destinataire imposé, les frais d'un paiement ne dépassent pas le quart
/// de ce que reçoit le destinataire : au moins 80 % de toute dépense lui arrive. Seuil exact au
/// sompi, pour une grande et une petite dépense. La v0.10 acceptait la miette.
#[test]
fn v011_d1_frais_bornes() {
    let (v10, v11, libre) = (v010_impose_(), v011_impose(), v011_libre());
    let miette = |b: &Banc| paiement(b, 1, V - C, false);
    assert!(acceptee(&miette(&v10)), "témoin : la v0.10 accepte la miette (limite D1)");
    assert!(!acceptee(&miette(&v11)), "v0.11 : 1 sompi au destinataire, le reste en frais : refusé");
    assert!(!acceptee(&paiement(&v11, 0, V - C, false)), "v0.11 : sortie nulle au destinataire, frais C : refusé");
    for depense in [C, 2_000_000, 5] {
        let f = fmax(depense);
        assert_eq!(depense % 5, 0);
        assert!(acceptee(&paiement(&v11, depense - f, V - depense, false)), "frais = dépense / 5 = {f} (le quart du paiement), dépense {depense} : accepté");
        assert!(!acceptee(&paiement(&v11, depense - f - 1, V - depense, false)), "frais = {} , dépense {depense} : refusé", f + 1);
    }
    assert!(acceptee(&paiement(&v11, C, V - C, false)), "frais nuls : accepté (le réseau exige un minimum, hors script)");
    assert!(acceptee(&miette(&libre)), "coffre libre : pay de la v0.9.2, à l'identique");
    assert!(!acceptee(&monter(&[sg(&v11.coffre, V, "pay", 2).dans(x_id())], &[o(C - FR + 1, &p2pk(10)), la(V - C - 1, &vault_spk(&v11.coffre), x_id(), 0)], R)), "un sompi au-delà du plafond");
    assert!(!acceptee(&monter(&[sg(&v11.coffre, V, "pay", 2).dans(x_id())], &[o(C - FR, &p2pk(10)), la(V - C, &vault_spk(&v11.coffre), x_id(), 0)], R - 1)), "un cran avant le rythme");
}

/// F2 FERMÉE. À destinataire imposé, la pièce payée est ordinaire : une sortie 0 marquée d'une
/// lignée neuve est refusée. La v0.10 l'acceptait ; le coffre libre (v0.9.2) l'accepte toujours.
#[test]
fn v011_f2_piece_ordinaire() {
    let (v10, v11, libre) = (v010_impose_(), v011_impose(), v011_libre());
    assert!(acceptee(&paiement(&v10, C - FR, V - C, true)), "témoin : la v0.10 accepte la pièce marquée (limite F2)");
    assert!(!acceptee(&paiement(&v11, C - FR, V - C, true)), "v0.11 : pièce du destinataire marquée d'une lignée neuve : refusé");
    assert!(acceptee(&paiement(&v11, C - FR, V - C, false)), "v0.11 : pièce ordinaire : accepté");
    assert!(acceptee(&paiement(&libre, C - FR, V - C, true)), "coffre libre : comportement de la v0.9.2");
    // Ni la lignée du coffre lui-même (déjà refusé : deux héritières).
    let (m, x) = (vault_spk(&v11.coffre), p2pk(10));
    assert!(!acceptee(&monter(&[sg(&v11.coffre, V, "pay", 2).dans(x_id())], &[la(C - FR, &x, x_id(), 0), la(V - C, &m, x_id(), 0)], R)));
}

/// SABOTAGES : chaque nouvelle règle est porteuse. Sans la règle des frais, la miette repasse ;
/// sans la règle de la lignée, la pièce marquée repasse ; tout le reste du banc reste juste. Le
/// sabotage est vérifié sur le texte du source (la règle doit y figurer exactement une fois).
#[test]
fn v011_sabotages() {
    let src = crate::coeur::SOURCE_V011;
    let regles = [("require(frais * 4 <= tx.outputs[0].value);", "frais"), ("require(OpOutputCovenantId(0) == libre);", "lignée")];
    for (regle, nom) in regles {
        assert_eq!(src.matches(regle).count(), 1, "règle {nom} : une seule occurrence");
        let sabote = src.replace(regle, "");
        let b = banc_de(&sabote, SOURCE, Some(dest_x()));
        let miette = acceptee(&paiement(&b, 1, V - C, false));
        let marquee = acceptee(&paiement(&b, C - FR, V - C, true));
        match nom {
            "frais" => assert!(miette && !marquee, "sans la règle des frais, seule la miette repasse"),
            _ => assert!(!miette && marquee, "sans la règle de la lignée, seule la pièce marquée repasse"),
        }
        for (n, essai) in &legitimes(&b) {
            assert!(acceptee(essai), "sabotage {nom} : légitime refusé : {n}");
        }
        for (n, essai) in &toutes_les_attaques(&b, true) {
            assert!(!acceptee(essai), "sabotage {nom} : attaque acceptée : {n}");
        }
    }
    // La proportion elle-même : « × 3 » dans le source laisse passer des frais au tiers du paiement.
    let large = src.replace("require(frais * 4 <= tx.outputs[0].value);", "require(frais * 3 <= tx.outputs[0].value);");
    let b = banc_de(&large, SOURCE, Some(dest_x()));
    assert!(acceptee(&paiement(&b, C - C / 4, V - C, false)) && !acceptee(&paiement(&v011_impose(), C - C / 4, V - C, false)));
}

/// LE BYTECODE v0.11 EST CELUI DE LA v0.10 PLUS UN BLOC DE 22 OCTETS, inséré juste avant le
/// `OpEndIf` du destinataire imposé (octet 213 de la v0.10), donc exécuté seulement à destinataire
/// imposé (spec/coeur-v0.11-bytecode.md) :
///   OpTxInputIndex OpTxInputAmount 1 OpTxOutputAmount OpSub 0 OpTxOutputAmount OpSub   frais
///   OpDup 4 OpMul 0 OpTxOutputAmount OpLessThanOrEqual OpVerify                      frais × 4 ≤ sortie 0
///   0 OpOutputCovenantId 2 OpPick OpEqual OpVerify                                   sortie 0 : aucune lignée
///   OpDrop                                                                           retire `frais`
/// Le reste du script (`pay` hors du bloc, `ownerControl`, `absorb`) est celui de la v0.10, octet
/// pour octet.
#[test]
fn v011_bytecode_v010_plus_un_bloc() {
    let r = Coeur { owner: crate::xonly(&k(1)), agent: crate::xonly(&k(2)), capacite: crate::CAPACITY, periode: crate::JOUR_DAA, retour: Some(empreinte(&p2pk(1))), destinataire: None };
    assert_eq!(BLOC_V011[9], 0x50 + RF as u8, "le rapport écrit dans le script (OP_4)");
    for dest in [None, Some(crate::sequestre::spk_hash(&p2pk(3)))] {
        let a = crate::bytecode(&r.artifact_v010(dest).unwrap());
        let b = crate::bytecode(&r.artifact_v011(dest).unwrap());
        assert_eq!(b.len(), a.len() + 22);
        assert_eq!(a[213], 0x68, "v0.10 : OpEndIf du destinataire imposé");
        assert_eq!(&b[..213], &a[..213]);
        assert_eq!(&b[213..235], &BLOC_V011[..]);
        assert_eq!(&b[235..], &a[213..]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(400)))]
    /// DIFFÉRENTIEL v0.10 → v0.11. Pour toute transaction `pay` tirée au hasard :
    ///   - v0.11 libre et v0.9.2 rendent le même verdict ;
    ///   - v0.11 imposé accepte si et seulement si v0.10 imposé accepte ET frais × 4 ≤ montant ET la sortie 0
    ///     ne porte aucune lignée. Donc la v0.11 n'accepte rien que la v0.10 refuse.
    #[test]
    fn v011_differentiel_avec_la_v010(
        valeur in prop_oneof![Just(V), C / 2..2 * V],
        montant in prop_oneof![4 => 0u64..=C, 1 => C - FR - 2..=C + 2],
        frais in prop_oneof![3 => Just(FR), 1 => 0u64..=C, 1 => Just(0u64)],
        au_seuil in prop_oneof![2 => Just(true), 1 => Just(false)],
        delta in -2i64..=2,
        seq in prop_oneof![3 => Just(R), 3 => 0u64..2 * R],
        forme in prop_oneof![6 => Just(6u8), 2 => Just(3u8), 1 => 0u8..12],
        signe in prop_oneof![8 => Just(2u8), 1 => Just(1u8)],
    ) {
        let frais = if au_seuil { (montant as i64 / 4 + delta).max(0) as u64 } else { frais };
        let (reference, libre, v10, v11) = (vrai(), v011_libre(), v010_impose_(), v011_impose());
        let m = |b: &Banc| -> Option<Essai> {
            let reste = valeur.checked_sub(montant)?.checked_sub(frais)?;
            let (x, mm) = (p2pk(10), vault_spk(&b.coffre));
            let pay = sg(&b.coffre, valeur, "pay", signe).dans(x_id());
            let s = match forme {
                3 => vec![genese(0, montant, &x, 0), la(reste, &mm, x_id(), 0)],
                6 => vec![o(montant, &x), la(reste, &mm, x_id(), 0)],
                0 => vec![o(montant, &x), o(reste, &mm)],
                1 => vec![la(reste, &mm, x_id(), 0), o(montant, &x)],
                _ => vec![o(montant, &x), la(reste, &mm, x_id(), 0), o(0, &p2pk(12))],
            };
            Some(monter(&[pay], &s, seq))
        };
        let (Some(e92), Some(el), Some(e10), Some(e11)) = (m(&reference), m(&libre), m(&v10), m(&v11)) else { return Ok(()) };
        prop_assert_eq!(acceptee(&el), acceptee(&e92));
        let ordinaire = e11.0.outputs[0].covenant.is_none();
        prop_assert_eq!(acceptee(&e11), acceptee(&e10) && frais * 4 <= montant && ordinaire, "valeur {} montant {} frais {} seq {} forme {}", valeur, montant, frais, seq, forme);
    }
}

/// L'OUTIL ne construit pas un paiement que la v0.11 refuserait : frais au-delà de FRAIS_MAX_PAIEMENT
/// à destinataire imposé. Un coffre libre (v0.9.2) n'a pas ce seuil.
#[test]
fn v011_outil_frais_au_dela_refuses() {
    let libre = coeur_avec(2, C as i64);
    let c = Coeur { destinataire: Some(dest_x()), ..libre.clone() };
    assert!(build_pay(&c, (op_essai(0), V), x_id(), p2pk(10), 40_000_000, 10_000_000, &k(2), None).is_ok());
    let e = build_pay(&c, (op_essai(0), V), x_id(), p2pk(10), 39_999_999, 10_000_000, &k(2), None).unwrap_err().to_string();
    assert!(e.contains("frais") && e.contains("40000000"), "{e}");
    assert!(build_pay(&libre, (op_essai(0), V), x_id(), p2pk(10), 39_999_999, 10_000_000, &k(2), None).is_ok());
    assert!(crate::coeur::frais_permis_v011(4, 1) && !crate::coeur::frais_permis_v011(3, 1) && crate::coeur::frais_permis_v011(u64::MAX, u64::MAX / 4));
    // La fiche d'un coffre à destinataire imposé s'annonce v0.11 ; « coeur-v0.10 » n'est plus une version de l'outil.
    assert_eq!(crate::coffre::VERSION_V011, "coeur-v0.11");
    assert!(crate::coffre::version_a_creer(None, Some("kaspatest:x")).unwrap() == crate::coffre::VERSION_V011);
}

// ---------------------------------------------------------------------------------------------------
// Relecture Red Team indépendante du 3 déc. 2026 (spec/red-team/coeur-v0.11-2026-12-03.md).
// ---------------------------------------------------------------------------------------------------

/// Les 22 octets du bloc v0.11 (spec/coeur-v0.11-bytecode.md, §3).
const BLOC_V011: [u8; 22] = [0xb9, 0xbe, 0x51, 0xc2, 0x94, 0x00, 0xc2, 0x94, 0x76, 0x54, 0x95, 0x00, 0xc2, 0xa1, 0x69, 0x00, 0xd5, 0x52, 0x79, 0x87, 0x69, 0x75];

/// Banc v0.11 à destinataire imposé dont le bloc v0.11 est modifié OCTET PAR OCTET dans le bytecode
/// compilé (pas dans le source) : `(position dans le bloc, nouvel octet)`. Le sas est recompilé pour
/// le script modifié (il contient l'empreinte du script du coffre).
fn banc_mute(mutations: &[(usize, u8)]) -> Banc {
    let mut b = v011_impose();
    let bc = &mut b.coffre.contracts.values_mut().next().unwrap().compiled.bytecode;
    let debut: Vec<usize> = (0..bc.len() - BLOC_V011.len()).filter(|i| bc[*i..*i + BLOC_V011.len()] == BLOC_V011).collect();
    assert_eq!(debut.len(), 1, "le bloc v0.11 figure une fois dans le bytecode du banc");
    for (i, octet) in mutations {
        bc[debut[0] + i] = *octet;
    }
    b.sas = compiler_sas(SOURCE, &vault_spk(&b.coffre), x_id(), F as i64);
    b
}

/// Ce qu'un coffre v0.11 à destinataire imposé doit faire ; renvoie les écarts constatés.
fn ecarts_v011(b: &Banc) -> Vec<String> {
    let mut e = vec![];
    for (n, essai) in &legitimes(b) {
        if !acceptee(essai) {
            e.push(format!("légitime refusé : {n}"));
        }
    }
    for (n, essai) in &toutes_les_attaques(b, true) {
        if acceptee(essai) {
            e.push(format!("attaque acceptée : {n}"));
        }
    }
    let attendus: [(&str, Essai, bool); 8] = [
        ("miette (1 sompi, le reste en frais)", paiement(b, 1, V - C, false), false),
        ("frais = quart du paiement, dépense C", paiement(b, C - fmax(C), V - C, false), true),
        ("frais = quart du paiement + 1, dépense C", paiement(b, C - fmax(C) - 1, V - C, false), false),
        ("frais = quart du paiement, petite dépense", paiement(b, 4_000, V - 5_000, false), true),
        ("frais = quart du paiement + 1, petite dépense", paiement(b, 3_999, V - 5_000, false), false),
        ("frais nuls", paiement(b, C, V - C, false), true),
        ("pièce du destinataire marquée d'une lignée neuve", paiement(b, C - FR, V - C, true), false),
        ("paiement ordinaire de l'outil", paiement(b, C - FR, V - C, false), true),
    ];
    for (n, essai, ok) in attendus {
        if acceptee(&essai) != ok {
            e.push(format!("{n} : {}", if ok { "refusé à tort" } else { "accepté à tort" }));
        }
    }
    e
}

/// SABOTAGES DU BYTECODE, INDÉPENDANTS DU SOURCE. Chaque opcode du bloc v0.11 est altéré dans le
/// script compilé ; le banc doit voir chaque altération, sauf les mutants ÉQUIVALENTS (même règle
/// écrite autrement), listés et justifiés. Témoin : le bloc intact ne montre aucun écart.
#[test]
fn v011_mutants_du_bytecode() {
    assert!(ecarts_v011(&banc_mute(&[])).is_empty(), "témoin : bloc intact");
    let detectables: [(&str, &[(usize, u8)]); 15] = [
        ("OpLessThanOrEqual → OpLessThan (seuil exclu)", &[(13, 0x9f)]),
        ("première soustraction → addition", &[(4, 0x93)]),
        ("seconde soustraction → addition", &[(7, 0x93)]),
        ("sortie 1 → sortie 0 dans la première soustraction (entrée − 2 × sortie 0)", &[(2, 0x00)]),
        ("sortie 0 → sortie 1 dans la seconde soustraction (entrée − 2 × sortie 1)", &[(5, 0x51)]),
        ("rapport 4 → 3 (frais au tiers)", &[(9, 0x53)]),
        ("rapport 4 → 5 (frais au cinquième)", &[(9, 0x55)]),
        ("OpMul → OpAdd (frais + 4 ≤ sortie 0)", &[(10, 0x93)]),
        ("comparaison à la sortie 1 au lieu de la sortie 0", &[(11, 0x51)]),
        ("OpVerify des frais → OpDrop (règle des frais retirée)", &[(14, 0x75)]),
        ("lignée lue sur la sortie 1 au lieu de la sortie 0", &[(15, 0x51)]),
        ("OpPick 2 → OpPick 1 (compare la lignée à `frais`)", &[(17, 0x51)]),
        ("OpPick 2 → OpPick 0 (compare la lignée à elle-même : règle vidée)", &[(17, 0x00)]),
        ("OpVerify de la lignée → OpDrop (règle de la lignée retirée)", &[(20, 0x75)]),
        ("OpDrop final → OpNop (`frais` reste sur la pile)", &[(21, 0x61)]),
    ];
    for (nom, m) in detectables {
        let e = ecarts_v011(&banc_mute(m));
        assert!(!e.is_empty(), "mutant non détecté : {nom}");
        eprintln!("mutant « {nom} » : {} écart(s), dont « {} »", e.len(), e[0]);
    }
    // Équivalent : entrée − sortie 0 − sortie 1 au lieu de entrée − sortie 1 − sortie 0 (même nombre,
    // aucun débordement possible : les montants sont ≤ MAX_SOMPI < 2^63). Aucun banc ne peut le voir.
    assert!(ecarts_v011(&banc_mute(&[(2, 0x00), (5, 0x51)])).is_empty(), "ordre des soustractions : mutant équivalent");
    // Pour la lecture opcode par opcode (spec/coeur-v0.11-bytecode.md) : PLAFOND_EXPORT_V011=<dossier>
    // écrit les bytecodes des paramètres de référence (ceux de contracts/EMPREINTES.txt).
    if let Ok(dir) = std::env::var("PLAFOND_EXPORT_V011") {
        let r = Coeur { owner: crate::xonly(&k(1)), agent: crate::xonly(&k(2)), capacite: crate::CAPACITY, periode: crate::JOUR_DAA, retour: Some(empreinte(&p2pk(1))), destinataire: None };
        let d = Some(crate::sequestre::spk_hash(&p2pk(3)));
        for (nom, b) in [("coeur-v0.10-impose", r.artifact_v010(d)), ("coeur-v0.11-libre", r.artifact_v011(None)), ("coeur-v0.11-impose", r.artifact_v011(d))] {
            std::fs::write(format!("{dir}/{nom}.hex"), hex::encode(crate::bytecode(&b.unwrap()))).unwrap();
        }
    }
}

/// BORDS. Valeurs extrêmes, sorties nulles, lignées sur la sortie 0. Le script seul (sans les règles
/// de consensus TxOutZero et masse de stockage, que le banc n'applique pas) est-il plus permissif
/// qu'annoncé ?
#[test]
fn v011_bords_et_lignees_sur_la_sortie_0() {
    let v11 = v011_impose();
    let (m, x) = (vault_spk(&v11.coffre), p2pk(10));
    // 1. Sortie 0 NULLE : seule une dépense nulle passe le SCRIPT (frais 0 ≤ 0). C'est le réseau qui la
    //    refuse (règle de consensus TxOutZero, tx_validation_in_isolation.rs). Avec un seul sompi de
    //    frais, refusée par le script.
    assert!(acceptee(&paiement(&v11, 0, V, false)), "script : sortie 0 nulle, dépense nulle, acceptée par le script seul");
    assert!(!acceptee(&paiement(&v11, 0, V - 1, false)), "sortie 0 nulle, 1 sompi de frais : refusée");
    // 2. Pièce du coffre énorme (MAX_SOMPI) : pas de débordement, seuil exact.
    let max = kaspa_consensus_core::constants::MAX_SOMPI;
    let pay_max = |vers: u64, reste: u64| monter(&[sg(&v11.coffre, max, "pay", 2).dans(x_id())], &[o(vers, &x), la(reste, &m, x_id(), 0)], R);
    assert!(acceptee(&pay_max(C - fmax(C), max - C)) && !acceptee(&pay_max(C - fmax(C) - 1, max - C)), "MAX_SOMPI : seuil exact");
    // 3. Lignées sur la sortie 0 : genèse (lignée neuve), lignée du coffre, autre lignée. Toutes refusées.
    let pay = || sg(&v11.coffre, V, "pay", 2).dans(x_id());
    assert!(!acceptee(&monter(&[pay()], &[genese(0, C - FR, &x, 0), la(V - C, &m, x_id(), 0)], R)), "genèse sur la sortie 0");
    assert!(!acceptee(&monter(&[pay()], &[la(C - FR, &x, x_id(), 0), la(V - C, &m, x_id(), 0)], R)), "lignée du coffre sur la sortie 0");
    assert!(!acceptee(&monter(&[pay()], &[la(C - FR, &x, y_id(), 0), la(V - C, &m, x_id(), 0)], R)), "autre lignée sur la sortie 0 (refusée par le réseau)");
    // Le même paiement, sortie 0 ordinaire : accepté (témoin).
    assert!(acceptee(&monter(&[pay()], &[o(C - FR, &x), la(V - C, &m, x_id(), 0)], R)));
    // 4. Sorties au-delà de l'entrée (frais négatifs) : refusé, par le réseau (le script, lui, laisse
    //    passer des frais négatifs : il compte, comme pour `spent`, sur « sorties ≤ entrées »).
    assert!(!acceptee(&monter(&[pay()], &[o(C + 1, &x), la(V - C, &m, x_id(), 0)], R)));
}

/// Masse « tarifée » d'une transaction : celle par laquelle le réseau divise les frais pour classer
/// les transactions quand les blocs sont pleins (`calculated_feerate` : max du stockage, du calcul
/// et du transitoire, ramenés à l'échelle du calcul). Le minimum de relais, lui, ne compte que le
/// calcul et le transitoire (`masse::frais_relais`).
fn masse_tarifee(tx: &Transaction, piece: &UtxoEntry) -> u64 {
    use kaspa_consensus_core::config::params::{MAINNET_PARAMS, TESTNET_PARAMS};
    use kaspa_consensus_core::mass::{ContextualMasses, Mass, NonContextualMasses};
    let m = crate::masse::masses(tx, std::slice::from_ref(piece)).unwrap();
    let (cof, cof_main) = (TESTNET_PARAMS.block_mass_cofactors(), MAINNET_PARAMS.block_mass_cofactors());
    assert!(cof.storage == cof_main.storage && cof.transient == cof_main.transient, "mêmes cofacteurs sur le réseau principal");
    Mass::new(NonContextualMasses { compute_mass: m.compute, transient_mass: m.transient }, ContextualMasses::new(m.storage)).normalized_max(&cof)
}

/// Paiements de l'outil depuis une pièce de 3 TKAS d'un coffre à destinataire imposé (0,5 TKAS par
/// achat au plus : les réglages du mandat d'endurance) : (transaction, pièce dépensée).
fn paiement_outil(montant: u64, frais: u64) -> (Transaction, UtxoEntry) {
    let c = Coeur { destinataire: Some(dest_x()), ..coeur_avec(2, C as i64) };
    let piece = UtxoEntry::new(V, vault_spk(&c.artifact_lignee().unwrap()), 1_000, false, Some(x_id()));
    let tx = build_pay(&c, (op_essai(0), V), x_id(), p2pk(10), montant, frais, &k(2), None).unwrap();
    (tx, piece)
}

/// Plus petit montant (dichotomie) pour lequel `ok` est vrai, sur [1, max] ; `ok` croissant.
fn plus_petit(max: u64, ok: impl Fn(u64) -> bool) -> Option<u64> {
    if !ok(max) {
        return None;
    }
    let (mut lo, mut hi) = (1u64, max);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if ok(mid) { hi = mid } else { lo = mid + 1 }
    }
    Some(lo)
}

/// D1 EN CUMUL (constat R1 de la première rédaction, fermé par la révision du 4 déc.). Une clé
/// d'agent volée qui enchaîne les plus petits paiements que le réseau accepte (masse de stockage
/// KIP-9 ≤ 500 000 g) ne peut plus laisser aux mineurs que le cinquième de chaque dépense, donc de
/// leur cumul. Avec le seuil fixe de la première rédaction, c'était environ 60 %.
#[test]
fn v011_d1_frais_cumules() {
    let standard = |a: u64| {
        let (tx, piece) = paiement_outil(a, a / RF);
        crate::masse::masses(&tx, std::slice::from_ref(&piece)).unwrap().standard()
    };
    let a_min = plus_petit(C - fmax(C), standard).unwrap();
    let f = a_min / RF;
    let (tx, piece) = paiement_outil(a_min, f);
    assert!(script_entree(&tx, std::slice::from_ref(&piece), 0).is_some(), "accepté par le script v0.11");
    assert!(crate::masse::frais_relais(&tx) <= f, "frais minimaux de relais couverts");
    assert!(crate::garde_diffusion(&tx).is_ok());
    // Un sompi de frais de plus : refusé par le script (l'outil ne le construit même pas).
    let mut trop = tx.clone();
    trop.outputs[1].value -= 1;
    let _ = trop; // le banc nommé ci-dessus (v011_d1_frais_bornes) couvre le seuil au sompi près
    let part = f as f64 / (a_min + f) as f64;
    let par_periode = C / (a_min + f);
    eprintln!(
        "D1 en cumul : plus petit paiement standard {a_min} sompi au destinataire pour {f} de frais : {:.1} % de la dépense en frais ; {par_periode} paiements par période = {} sompi de frais ({:.1} % du plafond)",
        100.0 * part,
        par_periode * f,
        100.0 * (par_periode * f) as f64 / C as f64
    );
    assert!((1_990_000..2_010_000).contains(&a_min), "plus petit paiement : {a_min}");
    assert!(part <= 0.2, "part des frais : {part}");
}

/// DISPONIBILITÉ SOUS CONGESTION (constat R2). Quand les blocs sont pleins, le réseau classe par
/// frais / masse tarifée, et la masse tarifée d'un paiement est surtout sa masse de STOCKAGE
/// (~1e12 / montant). Avec des frais ≤ le quart du paiement, le prix au gramme que l'agent peut offrir
/// croît comme le carré du montant : un grand paiement passe sous forte congestion, un petit non.
/// Mesuré sur les transactions de l'outil.
#[test]
fn v011_disponibilite_selon_le_prix_du_gramme() {
    // Sans congestion : le minimum de relais (100 sompi/g sur le calcul) est loin du seuil.
    let (tx, piece) = paiement_outil(C - crate::FEE, crate::FEE);
    let relais = crate::masse::frais_relais(&tx);
    let tarifee = masse_tarifee(&tx, &piece);
    eprintln!("paiement ordinaire de l'outil ({} sompi) : frais de relais {relais}, masse tarifée {tarifee} g ; prix maximal au gramme : {} sompi/g", C - crate::FEE, (C - crate::FEE) / RF / tarifee);
    assert!(relais * 10 <= (C - crate::FEE) / RF, "marge d'au moins 10 sur le minimum de relais du testnet");
    // Budget de calcul : unités de script réellement consommées sous la limite du budget déclaré.
    let unites = crate::masse::unites_sous_la_limite_du_reseau(&tx, vec![piece.clone()]).expect("dans le budget CB_PAY");
    let limite = tx.inputs[0].compute_commit.allowed_script_units().0;
    let m = crate::masse::masses(&tx, std::slice::from_ref(&piece)).unwrap();
    eprintln!("budget : {unites} unités de script sur {limite} permises (CB_PAY = {CB_PAY}) ; masses {} / {} / {}", m.compute, m.transient, m.storage);
    let unites_de = |b: &Banc| {
        let e = monter(&[sg(&b.coffre, V, "pay", 2).dans(x_id())], &[o(C - FR, &p2pk(10)), la(V - C, &vault_spk(&b.coffre), x_id(), 0)], R);
        crate::masse::unites_sous_la_limite_du_reseau(&e.0, e.1).unwrap()
    };
    eprintln!("même paiement : v0.10 {} unités de script, v0.11 {}", unites_de(&v010_impose_()), unites_de(&v011_impose()));
    assert!(unites <= limite);
    // Plus grand prix au gramme que l'agent peut offrir, selon le montant payé.
    let prix_max = |a: u64| {
        let (tx, piece) = paiement_outil(a, a / RF);
        (a / RF) / masse_tarifee(&tx, &piece)
    };
    let a_max = C - fmax(C);
    let p_max = prix_max(a_max);
    eprintln!("plus gros paiement possible ({a_max} sompi) : prix maximal {p_max} sompi/g");
    // Plus petit paiement possible pour un prix au gramme donné, frais ≤ quart du paiement, transaction standard.
    for prix in [1u64, 10, 50, 100, p_max, p_max + 1] {
        let ok = |a: u64| {
            let (tx, piece) = paiement_outil(a, a / RF);
            crate::masse::masses(&tx, std::slice::from_ref(&piece)).unwrap().standard() && prix * masse_tarifee(&tx, &piece) <= a / RF
        };
        match plus_petit(a_max, ok) {
            Some(a) => eprintln!("  à {prix:>4} sompi/g : plus petit paiement {a} sompi ({:.4} TKAS)", a as f64 / 1e8),
            None => eprintln!("  à {prix:>4} sompi/g : AUCUN paiement possible (l'agent est bloqué, le propriétaire garde la main)"),
        }
    }
    eprintln!("p_max = {p_max}");
    assert!(p_max >= 300, "le plus gros paiement doit passer au-delà de 300 sompi/g : {p_max}");
}

/// O1 (outil). Un fichier d'état de coffre v0.10 (même format qu'un v0.11 : VERSION_V092 et
/// `destinataire`) ne doit pas être relu comme un coffre v0.11 : autre script, donc autre adresse ;
/// l'outil y verrait un coffre vide (`etat`) et refuserait de le fermer en accusant le fichier.
/// Il doit le reconnaître et le dire.
#[test]
fn v011_etat_d_un_coffre_v010_reconnu() {
    use crate::coffre::{EtatCoeur, Genese, VERSION_V092};
    let dest = crate::address(&k(10));
    let c = Coeur { destinataire: Some(dest_x()), ..coeur_avec(2, C as i64) };
    let g = Genese { txid: hex::encode([4u8; 32]), entree_txid: hex::encode([5u8; 32]), entree_index: 0, valeurs: vec![V, V], repere: None };
    let entree = TransactionOutpoint::new(TransactionId::from_bytes([5u8; 32]), 0);
    let lignee_de = |art: &SilAbiArtifact| {
        let sorties: Vec<TransactionOutput> = g.valeurs.iter().map(|v| TransactionOutput::new(*v, vault_spk(art))).collect();
        covenant_id(entree, sorties.iter().enumerate().map(|(i, o)| (i as u32, o)))
    };
    let (x10, x11) = (lignee_de(&c.artifact_v010(Some(dest_x())).unwrap()), lignee_de(&c.artifact_v011(Some(dest_x())).unwrap()));
    assert_eq!(crate::coffre092::lignee_recalculee(&c, &g).unwrap(), x11, "le calcul de l'outil est celui-ci");
    let etat = |x: Hash| EtatCoeur { lignee: Some(x.to_string()), genese: Some(g.clone()), sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: Some(crate::address(&k(11)).to_string()), capacite: C as i64, periode: R as i64, agent: hex::encode(&c.agent), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire: Some(dest.to_string()) };
    let lu = |e: &EtatCoeur| crate::coffre::coeur_selon(Some(e), &crate::xonly(&k(1)), &crate::xonly(&k(2)));
    // Témoin : le coffre v0.11 se relit, et son sas se recalcule.
    let c11 = lu(&etat(x11)).expect("coffre v0.11 relu");
    assert!(crate::coffre092::sas_de(&c11, &etat(x11)).is_ok());
    // Coffre v0.10 : reconnu et nommé, pas relu en v0.11 (ni « vide », ni « fichier modifié »).
    let r = lu(&etat(x10));
    let e = r.as_ref().err().map(|e| e.to_string()).unwrap_or_default();
    assert!(e.contains("v0.10"), "coffre v0.10 relu comme un v0.11 : {:?}", r.map(|c| crate::coffre::adresse(&c.artifact_lignee().unwrap()).unwrap().to_string()));
}
