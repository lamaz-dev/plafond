// Cœur v0.11, 3 déc. 2026 : deux règles de plus dans `pay`, seulement à destinataire imposé.
//   1. frais ≤ FRAIS_MAX_PAIEMENT (3 000 000 sompi) : ferme la limite D1 de la v0.10 ;
//   2. la sortie 0 ne déclare aucune lignée : ferme la limite F2.
// Note : spec/red-team/coeur-v0.11-2026-12-03.md. Ce fichier est inclus dans `lignee::tests`, à côté
// de celui de la v0.10, dont il réutilise les attaques (`super::v010`).

use super::v010::{contournements, detournements, toutes_les_attaques};
use crate::coeur::FRAIS_MAX_PAIEMENT as FM;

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
    assert!(FR <= FM);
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

/// D1 FERMÉE. À destinataire imposé, ce que l'agent dépense arrive au destinataire, à
/// FRAIS_MAX_PAIEMENT près. Seuil exact : FM accepté, FM + 1 refusé. La v0.10 acceptait la miette.
#[test]
fn v011_d1_frais_bornes() {
    let (v10, v11, libre) = (v010_impose_(), v011_impose(), v011_libre());
    let miette = |b: &Banc| paiement(b, 1, V - C, false);
    assert!(acceptee(&miette(&v10)), "témoin : la v0.10 accepte la miette (limite D1)");
    assert!(!acceptee(&miette(&v11)), "v0.11 : 1 sompi au destinataire, le reste en frais : refusé");
    assert!(!acceptee(&paiement(&v11, 0, V - C, false)), "v0.11 : sortie nulle au destinataire : refusé");
    // Le seuil, au sompi près, avec la dépense maximale et avec une petite dépense.
    for depense in [C, FM + 1_000] {
        assert!(acceptee(&paiement(&v11, depense - FM, V - depense, false)), "frais = FM, dépense {depense} : accepté");
        assert!(!acceptee(&paiement(&v11, depense - FM - 1, V - depense, false)), "frais = FM + 1, dépense {depense} : refusé");
    }
    // Frais nuls : accepté (le réseau, lui, exige des frais minimaux ; hors script).
    assert!(acceptee(&paiement(&v11, C, V - C, false)));
    // Le coffre libre v0.11 ne borne pas les frais : il est la v0.9.2 (son bénéficiaire est libre).
    assert!(acceptee(&miette(&libre)), "coffre libre : pay de la v0.9.2, à l'identique");
    // Le plafond et le rythme tiennent toujours.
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
    let regles = [("require(frais <= 3000000);", "frais"), ("require(OpOutputCovenantId(0) == libre);", "lignée")];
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
    // Le seuil lui-même : 3 000 001 dans le source laisse passer un sompi de frais de trop.
    let large = src.replace("require(frais <= 3000000);", "require(frais <= 3000001);");
    let b = banc_de(&large, SOURCE, Some(dest_x()));
    assert!(acceptee(&paiement(&b, C - FM - 1, V - C, false)));
}

/// LE BYTECODE v0.11 EST CELUI DE LA v0.10 PLUS UN BLOC DE 22 OCTETS, inséré juste avant le
/// `OpEndIf` du destinataire imposé (octet 213 de la v0.10), donc exécuté seulement à destinataire
/// imposé (spec/coeur-v0.11-bytecode.md) :
///   OpTxInputIndex OpTxInputAmount 1 OpTxOutputAmount OpSub 0 OpTxOutputAmount OpSub   frais
///   OpDup <3 000 000> OpLessThanOrEqual OpVerify                                     frais ≤ FM
///   0 OpOutputCovenantId 2 OpPick OpEqual OpVerify                                   sortie 0 : aucune lignée
///   OpDrop                                                                           retire `frais`
/// Le reste du script (`pay` hors du bloc, `ownerControl`, `absorb`) est celui de la v0.10, octet
/// pour octet.
#[test]
fn v011_bytecode_v010_plus_un_bloc() {
    let r = Coeur { owner: crate::xonly(&k(1)), agent: crate::xonly(&k(2)), capacite: crate::CAPACITY, periode: crate::JOUR_DAA, retour: Some(empreinte(&p2pk(1))), destinataire: None };
    let bloc = hex::decode("b9be51c29400c2947603c0c62da16900d55279876975").unwrap();
    assert_eq!(&bloc[10..13], &3_000_000u32.to_le_bytes()[..3], "le seuil écrit dans le script");
    assert_eq!(FM, 3_000_000);
    for dest in [None, Some(crate::sequestre::spk_hash(&p2pk(3)))] {
        let a = crate::bytecode(&r.artifact_v010(dest).unwrap());
        let b = crate::bytecode(&r.artifact_v011(dest).unwrap());
        assert_eq!(b.len(), a.len() + 22);
        assert_eq!(a[213], 0x68, "v0.10 : OpEndIf du destinataire imposé");
        assert_eq!(&b[..213], &a[..213]);
        assert_eq!(&b[213..235], &bloc[..]);
        assert_eq!(&b[235..], &a[213..]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(400)))]
    /// DIFFÉRENTIEL v0.10 → v0.11. Pour toute transaction `pay` tirée au hasard :
    ///   - v0.11 libre et v0.9.2 rendent le même verdict ;
    ///   - v0.11 imposé accepte si et seulement si v0.10 imposé accepte ET frais ≤ FM ET la sortie 0
    ///     ne porte aucune lignée. Donc la v0.11 n'accepte rien que la v0.10 refuse.
    #[test]
    fn v011_differentiel_avec_la_v010(
        valeur in prop_oneof![Just(V), C / 2..2 * V],
        montant in prop_oneof![4 => 0u64..=C, 1 => C - FR - 2..=C + 2],
        frais in prop_oneof![3 => Just(FR), 2 => FM - 2..=FM + 2, 1 => 0u64..=C, 1 => Just(0u64)],
        seq in prop_oneof![3 => Just(R), 3 => 0u64..2 * R],
        forme in prop_oneof![6 => Just(6u8), 2 => Just(3u8), 1 => 0u8..12],
        signe in prop_oneof![8 => Just(2u8), 1 => Just(1u8)],
    ) {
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
        prop_assert_eq!(acceptee(&e11), acceptee(&e10) && frais <= FM && ordinaire, "valeur {} montant {} frais {} seq {} forme {}", valeur, montant, frais, seq, forme);
    }
}

/// L'OUTIL ne construit pas un paiement que la v0.11 refuserait : frais au-delà de FRAIS_MAX_PAIEMENT
/// à destinataire imposé. Un coffre libre (v0.9.2) n'a pas ce seuil.
#[test]
fn v011_outil_frais_au_dela_refuses() {
    let libre = coeur_avec(2, C as i64);
    let c = Coeur { destinataire: Some(dest_x()), ..libre.clone() };
    assert!(build_pay(&c, (op_essai(0), V), x_id(), p2pk(10), C - FM, FM, &k(2), None).is_ok());
    let e = build_pay(&c, (op_essai(0), V), x_id(), p2pk(10), C - FM - 1, FM + 1, &k(2), None).unwrap_err().to_string();
    assert!(e.contains("frais"), "{e}");
    assert!(build_pay(&libre, (op_essai(0), V), x_id(), p2pk(10), C - FM - 1, FM + 1, &k(2), None).is_ok());
    // La fiche d'un coffre à destinataire imposé s'annonce v0.11 ; « coeur-v0.10 » n'est plus une version de l'outil.
    assert_eq!(crate::coffre::VERSION_V011, "coeur-v0.11");
    assert!(crate::coffre::version_a_creer(None, Some("kaspatest:x")).unwrap() == crate::coffre::VERSION_V011);
}
