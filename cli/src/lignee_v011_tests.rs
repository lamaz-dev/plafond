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

/// L'OUTIL ne construit pas un paiement que la v0.11 refuserait : frais au-delà du quart du paiement
/// à destinataire imposé. Un coffre libre (v0.9.2) n'a pas cette règle.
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
    // Revue du 4 déc. : les bords ajoutés (petite pièce, champs libres de la transaction).
    e.extend(premier_ecart(&b.coffre));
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
    // Un sompi de frais de plus : le seuil au sompi près est vérifié par v011_d1_frais_bornes.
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

// ---------------------------------------------------------------------------------------------------
// Relecture Red Team de la révision du 4 déc. 2026 (frais × 4 ≤ sortie 0) :
// spec/red-team/coeur-v0.11-2026-12-03.md, section « Révision du 4 déc. ».
// ---------------------------------------------------------------------------------------------------

/// DÉBORDEMENT DE frais × 4. Au moment de l'`OpMul`, `frais` n'est borné que par la valeur de l'entrée
/// (la règle `spent <= capacity` vient APRÈS dans le script) : avec une pièce de plus de
/// i64::MAX / 4 ≈ 2,3 × 10^18 sompi (MAX_SOMPI ≈ 2,9 × 10^18), frais × 4 déborde. Le moteur échoue
/// (`checked_mul`, NumberTooBig) : refus. Juste sous le débordement, refus par la comparaison. Dans les
/// deux cas, la règle mathématique (4 × frais > sortie 0) refusait aussi : le débordement ne change
/// aucun verdict.
#[test]
fn v011_debordement_de_frais_x4() {
    let v11 = v011_impose();
    let (m, x) = (vault_spk(&v11.coffre), p2pk(10));
    let max = kaspa_consensus_core::constants::MAX_SOMPI;
    let pivot = (i64::MAX / 4) as u64; // plus grands frais dont le quadruple tient dans un i64
    let essai = |frais: u64| {
        // 1 sompi au destinataire, le reste moins `frais` au coffre.
        let e = monter(&[sg(&v11.coffre, max, "pay", 2).dans(x_id())], &[o(1, &x), la(max - 1 - frais, &m, x_id(), 0)], R);
        crate::masse::unites_sous_la_limite_du_reseau(&e.0, e.1)
    };
    let deborde = essai(pivot + 1).expect_err("frais × 4 au-delà de i64::MAX : refusé");
    assert!(deborde.contains("NumberTooBig") || deborde.contains("Product exceeds"), "refus par débordement de l'OpMul : {deborde}");
    let juste = essai(pivot).expect_err("frais × 4 = i64::MAX − 3 > sortie 0 : refusé");
    assert!(juste.contains("VerifyError") || juste.contains("verification failed") || juste.contains("Verify"), "refus par la comparaison, pas par débordement : {juste}");
    assert!(!juste.contains("NumberTooBig"), "{juste}");
    eprintln!("débordement : « {deborde} » ; juste sous le débordement : « {juste} »");
    // Témoin : sur cette même pièce géante, un paiement honnête passe (pas de débordement ailleurs).
    assert!(acceptee(&monter(&[sg(&v11.coffre, max, "pay", 2).dans(x_id())], &[o(C - fmax(C), &x), la(max - C, &m, x_id(), 0)], R)));
}

/// Paiement d'essai sur un coffre donné (artifact), sans banc : `vers` au bénéficiaire `dest`, `reste`
/// au coffre dans la lignée x, la sortie 0 marquée d'une lignée neuve si `marquee`.
fn pay_sur(a: &SilAbiArtifact, piece: u64, vers: u64, reste: u64, dest: &ScriptPublicKey, marquee: bool, seq: u64) -> Essai {
    let s0 = if marquee { genese(0, vers, dest, 0) } else { o(vers, dest) };
    monter(&[sg(a, piece, "pay", 2).dans(x_id())], &[s0, la(reste, &vault_spk(a), x_id(), 0)], seq)
}

/// Le paiement `pay_sur`, mais avec des champs de la transaction que les autres essais laissent à
/// zéro : temps de verrouillage 1 (déjà échu), charge utile d'un octet, et gaz 1 sur une voie
/// d'utilisateur (KIP-21 ; permis pour une transaction de version 1). Signé APRÈS ces changements.
fn pay_varie(a: &SilAbiArtifact, piece: u64, vers: u64, reste: u64, champ: u8) -> Essai {
    let (x, m) = (p2pk(10), vault_spk(a));
    let input = TransactionInput::new_with_compute_budget(op_essai(0), vec![], R, 20);
    let entree = UtxoEntry::new(piece, m.clone(), 1_000, false, Some(x_id()));
    let outputs = vec![o(vers, &x), la(reste, &m, x_id(), 0)]
        .into_iter()
        .map(|(v, spk, lien)| TransactionOutput { value: v, script_public_key: spk, covenant: lien.map(|(id, e)| CovenantBinding { authorizing_input: e, covenant_id: id }) })
        .collect();
    let (lock_time, voie, gaz, charge) = match champ {
        0 => (1u64, kaspa_consensus_core::subnets::SUBNETWORK_ID_NATIVE, 0u64, vec![]),
        1 => (0, kaspa_consensus_core::subnets::SUBNETWORK_ID_NATIVE, 0, vec![1u8]),
        _ => (0, kaspa_consensus_core::subnets::SubnetworkId::from_bytes([1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), 1, vec![]),
    };
    let mut tx = Transaction::new(1, vec![input], outputs, lock_time, voie, gaz, charge);
    let s = sign(&tx, std::slice::from_ref(&entree), 0, &k(2));
    tx.inputs[0].signature_script = vault_sigscript(a, "pay", &[s.into()]).unwrap();
    tx.finalize();
    (tx, vec![entree])
}

/// Oracle rapide, indépendant de `ecarts_v011` : ce que doit faire un coffre v0.11 à destinataire
/// imposé (clé 10), sur 20 transactions choisies aux bords des deux règles et des règles héritées.
/// Renvoie le nom du premier écart.
fn premier_ecart(a: &SilAbiArtifact) -> Option<String> {
    let (m, x, autre, rt) = (vault_spk(a), p2pk(10), p2pk(12), p2pk(11));
    let max = kaspa_consensus_core::constants::MAX_SOMPI;
    let pay = |piece: u64, vers: u64, depense: u64, seq: u64| pay_sur(a, piece, vers, piece - depense, &x, false, seq);
    let cas: Vec<(&str, Essai, bool)> = vec![
        ("paiement de l'outil", pay(V, C - crate::FEE, C, R), true),
        ("frais = quart, dépense C", pay(V, C - fmax(C), C, R), true),
        ("frais = quart + 1, dépense C", pay(V, C - fmax(C) - 1, C, R), false),
        ("frais = quart, dépense 2 000 000", pay(V, 1_600_000, 2_000_000, R), true),
        ("frais = quart + 1, dépense 2 000 000", pay(V, 1_599_999, 2_000_000, R), false),
        ("frais = quart, dépense 5", pay(V, 4, 5, R), true),
        ("frais = quart + 1, dépense 5", pay(V, 3, 5, R), false),
        ("frais nuls", pay(V, C, C, R), true),
        ("miette", pay(V, 1, C, R), false),
        ("sortie 0 nulle, frais 1", pay(V, 0, 1, R), false),
        ("pièce marquée", pay_sur(a, V, C - crate::FEE, V - C, &x, true, R), false),
        ("autre bénéficiaire", pay_sur(a, V, C - crate::FEE, V - C, &autre, false, R), false),
        ("un cran avant le rythme", pay(V, C - crate::FEE, C, R - 1), false),
        ("petite dépense à son âge exact", pay(V, 1_600_000, 2_000_000, 2_000_000 * R / C), true),
        ("petite dépense un cran trop tôt", pay(V, 1_600_000, 2_000_000, 2_000_000 * R / C - 1), false),
        ("au-delà de la capacité", pay(V, C - fmax(C) + 1, C + 1, R), false),
        ("pièce géante, paiement honnête", pay(max, C - fmax(C), C, R), true),
        ("pièce géante, 1 sompi et frais énormes", pay(max, 1, max - 1, R), false),
        ("gel par le propriétaire", monter(&[sg(a, V, "ownerControl", 1).dans(x_id())], &[o(V - FR, &rt)], 0), true),
        ("regonflage sans clé", monter(&[sc(a, V, "absorb").dans(x_id()), tiers(10, 2 * C)], &[la(V + C, &m, x_id(), 0), o(C - FR, &x)], 0), true),
        // Revue du 4 déc. : le balayage montrait des mutants dangereux que rien ne tuait.
        // (a) Dépense de plus de la moitié de la pièce (reste au coffre plus petit que le paiement) :
        //     aucun essai ne le faisait, et `v_e mod v_1` passait pour `v_e − v_1`.
        ("petite pièce, frais = quart", pay(C + 1, C - fmax(C), C, R), true),
        ("petite pièce, frais = quart + 1", pay(C + 1, C - fmax(C) - 1, C, R), false),
        ("petite pièce, miette", pay(C + 1, 1, C, R), false),
        // (b) Champs que le dépensier choisit librement et que les essais laissaient à zéro : un
        //     indice de sortie lu dans le temps de verrouillage, la charge utile ou le gaz passait.
        ("miette, temps de verrouillage 1", pay_varie(a, V, 1, V - C, 0), false),
        ("miette, charge utile d'un octet", pay_varie(a, V, 1, V - C, 1), false),
        ("miette, gaz 1 (voie d'utilisateur)", pay_varie(a, V, 1, V - C, 2), false),
        ("frais = quart + 1, temps de verrouillage 1", pay_varie(a, V, C - fmax(C) - 1, V - C, 0), false),
        ("frais = quart + 1, charge utile d'un octet", pay_varie(a, V, C - fmax(C) - 1, V - C, 1), false),
        ("frais = quart + 1, gaz 1", pay_varie(a, V, C - fmax(C) - 1, V - C, 2), false),
        ("frais = quart, temps de verrouillage 1", pay_varie(a, V, C - fmax(C), V - C, 0), true),
        ("frais = quart, charge utile d'un octet", pay_varie(a, V, C - fmax(C), V - C, 1), true),
        ("frais = quart, gaz 1", pay_varie(a, V, C - fmax(C), V - C, 2), true),
    ];
    cas.into_iter().find(|(_, e, ok)| acceptee(e) != *ok).map(|(n, _, ok)| format!("{n} : {}", if ok { "refusé à tort" } else { "accepté à tort" }))
}

/// BALAYAGE EXHAUSTIF DES MUTANTS D'UN OCTET DU BLOC v0.11 (revue du 4 déc.), indépendant de
/// `v011_mutants_du_bytecode` : chacun des 22 octets du bloc compilé remplacé par chacune des 255
/// autres valeurs (5 610 mutants). Un mutant est « tué » s'il s'écarte de l'oracle rapide
/// (`premier_ecart`) ; les survivants passent ensuite l'oracle complet (`ecarts_v011` : tout le banc,
/// attaques comprises). Ceux qui survivent aux deux sont listés et doivent être exactement les mutants
/// justifiés ci-dessous, tous équivalents. Avant la revue du 4 déc., 13 autres survivaient, dont des
/// mutants dangereux : l'oracle ne faisait varier ni la part de la pièce dépensée, ni le temps de
/// verrouillage, la charge utile ou le gaz (`premier_ecart`, cas (a) et (b)). Environ 10 s.
#[test]
fn v011_balayage_des_mutants_du_bloc() {
    let base = v011_impose().coffre;
    assert!(premier_ecart(&base).is_none(), "témoin : le bloc intact passe l'oracle rapide : {:?}", premier_ecart(&base));
    let debut = {
        let bc = &base.contracts.values().next().unwrap().compiled.bytecode;
        let d: Vec<usize> = (0..bc.len() - 22).filter(|i| bc[*i..*i + 22] == BLOC_V011).collect();
        assert_eq!(d.len(), 1);
        d[0]
    };
    let mut survivants = vec![];
    let mut tues = 0usize;
    for pos in 0..22 {
        for octet in 0u8..=255 {
            if octet == BLOC_V011[pos] {
                continue;
            }
            let mut a = base.clone();
            a.contracts.values_mut().next().unwrap().compiled.bytecode[debut + pos] = octet;
            if premier_ecart(&a).is_some() {
                tues += 1;
                continue;
            }
            let e = ecarts_v011(&banc_mute(&[(pos, octet)]));
            if e.is_empty() {
                survivants.push((pos, octet));
            } else {
                tues += 1;
            }
        }
    }
    eprintln!("{tues} mutants tués sur {} ; survivants : {:02x?}", 22 * 255, survivants);
    // Survivants attendus, chacun justifié dans spec/coeur-v0.11-bytecode.md (§4 bis). Tous sont
    // ÉQUIVALENTS sous les règles déjà vérifiées par le contrat ou imposées par le consensus :
    //  - 0 ↔ OpTxInputIndex (octets 0, 5, 11, 15) : l'entrée active est l'entrée 0 (une seule entrée) ;
    //  - 1 → OpTxInputCount (octet 2), 2 → OpTxOutputCount (octet 17) : une entrée, deux sorties ;
    //  - 1 → OpTxVersion (octet 2) : la sortie 1 porte une lignée, ce que le consensus interdit en
    //    version 0 (CovenantBindingInV0) ; au-delà de 1, version inconnue : la version vaut 1 ;
    //  - OpVerify → OpDiv / OpMod (octets 14, 20) : diviser `frais` par le booléen échoue s'il est
    //    nul et laisse `frais` (ou 0) à la place de `frais`, que plus rien ne lit ;
    //  - OpDrop → OpToAltStack, OpNip, OpCat, OpEqual, OpBlake2bWithKey (octet 21) : retirent un
    //    élément, ou remplacent `libre` et `frais` par un seul ; plus rien ne lit `libre` ni `frais`
    //    ensuite et l'`OpDrop` final de `pay` retire ce qui reste à leur place.
    for s in &survivants {
        eprintln!("  survivant : octet {} du bloc, {:02x} → {:02x}", s.0, BLOC_V011[s.0], s.1);
    }
    let attendus: Vec<(usize, u8)> = SURVIVANTS_ATTENDUS.to_vec();
    assert_eq!(survivants, attendus, "survivants inattendus : à justifier ou à tuer");
}
/// DISPONIBILITÉ DE L'OUTIL (revue du 4 déc.). Pour un coffre à destinataire imposé, l'outil paie
/// `frais_de_paiement` = min(FEE, montant / 4). Sur TOUT paiement standard (masse KIP-9 ≤ 500 000 g),
/// depuis une pièce de 3 TKAS ou une pièce de 1 000 TKAS (où le plus petit paiement standard est le
/// plus petit possible) :
///   - les frais couvrent le minimum de relais du testnet (100 sompi/g) ET restent sous le quart ;
///   - la transaction est acceptée par le script et passe la garde de diffusion.
/// Mesure aussi le prix au gramme (masse tarifée, blocs pleins) que le CONTRAT permet d'offrir et
/// celui que l'OUTIL offre (ses frais sont plafonnés à FEE), selon le montant.
#[test]
fn v011_outil_relais_et_quart() {
    let c = Coeur { destinataire: Some(dest_x()), ..coeur_avec(2, C as i64) };
    let f_outil = |a: u64| crate::coffre::frais_de_paiement(&c, a);
    for piece in [V, 100_000_000_000u64] {
        let construire = |a: u64| {
            let tx = build_pay(&c, (op_essai(0), piece), x_id(), p2pk(10), a, f_outil(a), &k(2), None).unwrap();
            (tx, UtxoEntry::new(piece, vault_spk(&c.artifact_lignee().unwrap()), 1_000, false, Some(x_id())))
        };
        let standard = |a: u64| {
            let (tx, e) = construire(a);
            crate::masse::masses(&tx, std::slice::from_ref(&e)).unwrap().standard()
        };
        let a_max = C - crate::FEE; // plus gros paiement de l'outil (frais = FEE dès 6 000 000)
        let a_min = plus_petit(a_max, standard).unwrap();
        let (tx, _) = construire(a_min);
        let relais = crate::masse::frais_relais(&tx);
        eprintln!(
            "pièce {piece} : plus petit paiement standard {a_min} (frais de l'outil {}), minimum de relais {relais}, 4 × relais = {} ; trou : {} ; prix de relais qui ouvrirait un trou : > {} sompi/g",
            f_outil(a_min),
            4 * relais,
            if 4 * relais > a_min { "OUI" } else { "aucun" },
            a_min / 4 / (relais / crate::masse::SOMPI_PAR_GRAMME)
        );
        assert!(4 * relais <= a_min, "trou entre le plus petit paiement standard et 4 × le minimum de relais");
        // Tous les montants : grille géométrique de a_min à a_max, plus les bords autour de 4 × FEE.
        let mut a = a_min;
        let mut montants = vec![a_min, a_min + 1, 4 * crate::FEE - 1, 4 * crate::FEE, 4 * crate::FEE + 1, a_max - 1, a_max];
        while a < a_max {
            montants.push(a);
            a += a / 50 + 1;
        }
        for a in montants {
            let (tx, e) = construire(a);
            let f = f_outil(a);
            assert!(crate::coeur::frais_permis_v011(a, f), "frais {f} au-delà du quart de {a}");
            assert!(f >= crate::masse::frais_relais(&tx), "montant {a} : frais {f} sous le minimum de relais {}", crate::masse::frais_relais(&tx));
            assert!(script_entree(&tx, std::slice::from_ref(&e), 0).is_some(), "montant {a} : refusé par le script");
            assert!(crate::garde_diffusion(&tx).is_ok());
        }
        if piece == V {
            eprintln!("  montant (sompi) | frais outil | masse tarifée (g) | prix max. contrat | prix outil (sompi/g)");
            for a in [a_min, 4_000_000, 6_000_000, 10_000_000, 20_000_000, 40_000_000, a_max] {
                let (tx, e) = construire(a);
                let t = masse_tarifee(&tx, &e);
                // Le contrat permet frais ≤ a / 4 ET a + frais ≤ C (capacité).
                eprintln!("  {a:>15} | {:>11} | {t:>17} | {:>16} | {:>6}", f_outil(a), (a / RF).min(C - a) / t, f_outil(a) / t);
            }
        }
    }
}

/// Survivants du balayage (octet du bloc, nouvelle valeur), justifiés dans le test.
const SURVIVANTS_ATTENDUS: [(usize, u8); 16] = [
    (0, 0x00),
    (2, 0xb2),
    (2, 0xb3),
    (5, 0xb9),
    (11, 0xb9),
    (14, 0x96),
    (14, 0x97),
    (15, 0xb9),
    (17, 0xb4),
    (20, 0x96),
    (20, 0x97),
    (21, 0x6b),
    (21, 0x77),
    (21, 0x7e),
    (21, 0x87),
    (21, 0xa7),
];
