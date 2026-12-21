//! Preuve de sinistre : le relevé complet des paiements d'un budget, dans un format qu'un expert ou un
//! assureur peut lire et recouper transaction par transaction sur le registre public.
//!
//! Deux parties :
//! - un **journal des paiements** sans limite, à côté du fichier d'état de chaque budget
//!   (`<état>.paiements-<lignée>.jsonl`), écrit par la console à chaque achat reconnu sur le réseau. L'état du
//!   coffre ne garde que les 50 derniers achats (affichage) ; ce journal, lui, ne perd rien. Une
//!   réorganisation du réseau qui défait ou réduit un achat y est inscrite comme une correction, jamais
//!   en effaçant une ligne ;
//! - le **rapport** : identité du budget (fiche signée), réglages, chaque paiement (transaction, montant
//!   frais compris, moment où la console l'a vu), totaux, et le contrôle « jamais au-dessus de la borne »
//!   sur un jour, 30 jours et toute la vie du budget.
//!
//! Limites dites dans le rapport lui-même : le moment noté est celui où la console a vu le paiement
//! (au plus tard), pas son inscription exacte ; deux paiements faits entre deux lectures de la console
//! apparaissent regroupés sous la transaction la plus récente (le montant total reste exact) ; le
//! bénéficiaire n'est pas lisible sans index des transactions : chaque transaction se recoupe sur un
//! explorateur public. Le registre public fait foi.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;

use crate::coffre::EtatCoeur;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ligne {
    /// « paiement » (première fois que la console voit cet achat) ou « correction » (le réseau l'a
    /// réduit ou défait : `sompi` est la nouvelle valeur, 0 s'il est défait).
    pub genre: String,
    pub txid: String,
    pub sompi: u64,
    /// Score DAA du réseau quand la console a vu l'achat.
    pub daa: u64,
    /// Heure de la machine quand la console l'a inscrit (millisecondes Unix).
    pub instant_ms: u64,
}

/// Un journal par budget : à côté du fichier d'état de l'agent, nommé d'après la lignée du budget,
/// pour qu'un budget fermé puis remplacé ne mélange jamais ses paiements avec ceux du suivant. Le
/// journal reste après la fermeture du budget (c'est là qu'on en a besoin).
pub fn chemin_journal(chemin_etat: &str, e: &EtatCoeur) -> String {
    let id = e.lignee.as_deref().map(|l| l.chars().take(16).collect::<String>()).unwrap_or_else(|| format!("v07-{}", e.cree_daa));
    format!("{chemin_etat}.paiements-{id}.jsonl")
}

pub fn lire(chemin_etat: &str, e: &EtatCoeur) -> Vec<Ligne> {
    std::fs::read_to_string(chemin_journal(chemin_etat, e)).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// Dernier montant connu de chaque transaction du journal.
fn derniers(lignes: &[Ligne]) -> HashMap<String, u64> {
    let mut m = HashMap::new();
    for l in lignes {
        m.insert(l.txid.clone(), l.sompi);
    }
    m
}

/// Lignes à ajouter au journal pour qu'il reflète les achats de l'état (fonction pure, testée).
/// Un achat sorti de l'état parce qu'il est trop ancien (l'état n'en garde que 50) n'est PAS une
/// correction : seuls les achats au moins aussi récents que le plus ancien gardé peuvent être corrigés.
pub fn a_ajouter(journal: &[Ligne], e: &EtatCoeur, instant_ms: u64) -> Vec<Ligne> {
    let connus = derniers(journal);
    let mut out = vec![];
    for a in &e.achats {
        match connus.get(&a.txid) {
            None => out.push(Ligne { genre: "paiement".into(), txid: a.txid.clone(), sompi: a.sompi, daa: a.daa, instant_ms }),
            Some(s) if *s != a.sompi => out.push(Ligne { genre: "correction".into(), txid: a.txid.clone(), sompi: a.sompi, daa: a.daa, instant_ms }),
            _ => {}
        }
    }
    if let Some(plus_ancien) = e.achats.iter().map(|a| a.daa).min() {
        let presents: std::collections::HashSet<&str> = e.achats.iter().map(|a| a.txid.as_str()).collect();
        let mut vus = std::collections::HashSet::new();
        for l in journal.iter().rev() {
            if !vus.insert(l.txid.as_str()) {
                continue;
            }
            if l.daa >= plus_ancien && l.sompi > 0 && !presents.contains(l.txid.as_str()) {
                out.push(Ligne { genre: "correction".into(), txid: l.txid.clone(), sompi: 0, daa: l.daa, instant_ms });
            }
        }
    }
    // Plus aucun achat dans l'état : sans repère, on ne corrige rien (prudence : ne rien effacer).
    out
}

/// Met le journal à jour. Erreurs ignorées (comme `memoriser`) : l'affichage ne doit pas tomber pour ça,
/// et le rapport signale un journal absent.
pub fn journaliser(chemin_etat: &str, e: &EtatCoeur) {
    let journal = lire(chemin_etat, e);
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let nouvelles = a_ajouter(&journal, e, t);
    if nouvelles.is_empty() {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(chemin_journal(chemin_etat, e)) {
        for l in nouvelles {
            if let Ok(s) = serde_json::to_string(&l) {
                let _ = writeln!(f, "{s}");
            }
        }
    }
}

/// Paiements consolidés : une entrée par transaction, montant final (corrections appliquées), défaits retirés.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Paiement {
    pub txid: String,
    pub sompi: u64,
    pub daa: u64,
    pub instant_ms: u64,
    pub corrige: bool,
}

pub fn consolider(journal: &[Ligne]) -> Vec<Paiement> {
    let mut ordre: Vec<String> = vec![];
    let mut m: HashMap<String, Paiement> = HashMap::new();
    for l in journal {
        match m.get_mut(&l.txid) {
            None => {
                ordre.push(l.txid.clone());
                m.insert(l.txid.clone(), Paiement { txid: l.txid.clone(), sompi: l.sompi, daa: l.daa, instant_ms: l.instant_ms, corrige: l.genre != "paiement" });
            }
            Some(p) => {
                p.sompi = l.sompi;
                p.corrige = true;
            }
        }
    }
    let mut v: Vec<Paiement> = ordre.into_iter().filter_map(|t| m.remove(&t)).filter(|p| p.sompi > 0).collect();
    v.sort_by_key(|p| (p.daa, p.instant_ms));
    v
}

/// Pire somme dépensée sur toute fenêtre de `d` unités DAA (fenêtres ancrées sur chaque paiement).
pub fn pire_fenetre(p: &[Paiement], d: u64) -> u64 {
    let mut pire = 0u64;
    let mut debut = 0;
    let mut somme = 0u64;
    for i in 0..p.len() {
        somme = somme.saturating_add(p[i].sompi);
        while p[i].daa.saturating_sub(p[debut].daa) > d {
            somme -= p[debut].sompi;
            debut += 1;
        }
        pire = pire.max(somme);
    }
    pire
}

/// Borne du contrat sur une fenêtre D pour un coffre ouvert avec k pièces : k × (C + C·D/R).
pub fn borne(k: usize, c: i64, r: i64, d: u64) -> u64 {
    let (k, c, r, d) = (k as u128, c.max(0) as u128, r.max(1) as u128, d as u128);
    (k * (c + c * d / r)).min(u64::MAX as u128) as u64
}

#[derive(Serialize, Clone, Debug)]
pub struct Controle {
    pub fenetre: String,
    pub pire_constate_sompi: u64,
    pub borne_sompi: u64,
    pub respecte: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Rapport {
    pub format: String,
    pub budget: String,
    pub emis_le_ms: u64,
    pub fiche: Option<crate::coffre092::Fiche>,
    pub capacite_sompi: i64,
    pub periode_daa: i64,
    pub pieces_a_la_creation: usize,
    pub paiements: Vec<Paiement>,
    pub total_sompi: u64,
    pub journal_depuis_ms: Option<u64>,
    pub controles: Vec<Controle>,
    pub limites: Vec<String>,
}

pub const FORMAT: &str = "preuve-sinistre-plafond-v0";

pub fn limites() -> Vec<String> {
    vec![
        "Le moment indiqué est celui où la console a vu le paiement sur le réseau (au plus tard), pas l'instant exact de son inscription.".into(),
        "Deux paiements faits entre deux lectures de la console apparaissent regroupés sous la transaction la plus récente ; le montant total reste exact.".into(),
        "Le bénéficiaire n'est pas lisible sans index des transactions : chaque transaction se recoupe sur un explorateur public du registre, qui fait foi.".into(),
        "Le relevé commence à la première ligne du journal des paiements ; les paiements antérieurs à la mise en service du journal n'y figurent pas.".into(),
        "Les montants comprennent les frais du réseau. Réseau de test : les montants n'ont pas de valeur.".into(),
    ]
}

pub fn rapport(nom: &str, e: &EtatCoeur, fiche: Option<crate::coffre092::Fiche>, journal: &[Ligne], emis_le_ms: u64) -> Rapport {
    let paiements = consolider(journal);
    let k = e.genese.as_ref().map(|g| g.valeurs.len()).unwrap_or(1).max(1);
    let total: u64 = paiements.iter().map(|p| p.sompi).fold(0, |a, b| a.saturating_add(b));
    let mut controles = vec![];
    for (nom_f, d) in [("1 jour", crate::JOUR_DAA as u64), ("30 jours", 30 * crate::JOUR_DAA as u64)] {
        let pire = pire_fenetre(&paiements, d);
        let b = borne(k, e.capacite, e.periode, d);
        controles.push(Controle { fenetre: nom_f.into(), pire_constate_sompi: pire, borne_sompi: b, respecte: pire <= b });
    }
    let apports: u64 = e.apports.iter().map(|a| a.sompi).fold(0, |a, b| a.saturating_add(b));
    controles.push(Controle { fenetre: "toute la vie du budget (argent versé)".into(), pire_constate_sompi: total, borne_sompi: apports, respecte: total <= apports });
    Rapport {
        format: FORMAT.into(),
        budget: nom.into(),
        emis_le_ms,
        fiche,
        capacite_sompi: e.capacite,
        periode_daa: e.periode,
        pieces_a_la_creation: k,
        paiements,
        total_sompi: total,
        journal_depuis_ms: journal.first().map(|l| l.instant_ms),
        controles,
        limites: limites(),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn kas(s: u64) -> String {
    let (e, f) = (s / 100_000_000, s % 100_000_000);
    if f == 0 { format!("{e} KAS") } else { format!("{e},{} KAS", format!("{f:08}").trim_end_matches('0')) }
}

fn date(ms: u64) -> String {
    // Date UTC lisible sans dépendance : AAAA-MM-JJ HH:MM UTC.
    let s = (ms / 1000) as i64;
    let (jours, sec) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = jours + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02} {:02}:{:02} UTC", if m <= 2 { y + 1 } else { y }, m, d, sec / 3600, (sec % 3600) / 60)
}

/// Relevé imprimable (HTML autonome, sans script ni ressource externe). Tout texte est échappé.
pub fn html(rapports: &[Rapport]) -> String {
    let mut b = String::new();
    for r in rapports {
        let ok = r.controles.iter().all(|c| c.respecte);
        b.push_str(&format!("<section><h2>{}</h2>", esc(&r.budget)));
        b.push_str(&format!(
            "<p class=\"{}\"><b>{}</b></p>",
            if ok { "ok" } else { "ko" },
            if ok { "Aucun dépassement de la borne constaté sur la période relevée." } else { "ANOMALIE : une dépense relevée dépasse la borne annoncée. À signaler immédiatement." }
        ));
        if let Some(f) = &r.fiche {
            b.push_str(&format!("<p>Budget (adresse) : <code>{}</code><br>Clé du propriétaire : <code>{}</code><br>Lignée : <code>{}</code></p>", esc(&f.adresse_coffre), esc(&f.coffre.owner), esc(&f.lignee)));
        }
        b.push_str(&format!(
            "<p>Réglages : au plus {} par paiement (frais compris), rechargé sur {} unités DAA ({} jour(s)) ; {} pièce(s) à la création.</p>",
            kas(r.capacite_sompi.max(0) as u64),
            r.periode_daa,
            r.periode_daa as f64 / crate::JOUR_DAA as f64,
            r.pieces_a_la_creation
        ));
        b.push_str("<table><tr><th>Fenêtre</th><th>Pire dépense relevée</th><th>Borne</th><th>Respectée</th></tr>");
        for c in &r.controles {
            b.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>", esc(&c.fenetre), kas(c.pire_constate_sompi), kas(c.borne_sompi), if c.respecte { "oui" } else { "NON" }));
        }
        b.push_str("</table>");
        b.push_str(&format!("<p>{} paiement(s), total {} — relevé depuis le {}.</p>", r.paiements.len(), kas(r.total_sompi), r.journal_depuis_ms.map(date).unwrap_or_else(|| "— (journal vide)".into())));
        if !r.paiements.is_empty() {
            b.push_str("<table><tr><th>Vu le</th><th>Montant (frais compris)</th><th>Transaction (à recouper sur le registre)</th></tr>");
            for p in &r.paiements {
                b.push_str(&format!(
                    "<tr><td>{}</td><td>{}{}</td><td><a href=\"https://tn10.kaspa.stream/transactions/{t}\">{t}</a></td></tr>",
                    date(p.instant_ms),
                    kas(p.sompi),
                    if p.corrige { " (corrigé par le réseau)" } else { "" },
                    t = esc(&p.txid)
                ));
            }
            b.push_str("</table>");
        }
        b.push_str("<p class=\"note\">Limites du relevé :</p><ul>");
        for l in &r.limites {
            b.push_str(&format!("<li class=\"note\">{}</li>", esc(l)));
        }
        b.push_str("</ul></section>");
    }
    let emis = rapports.first().map(|r| date(r.emis_le_ms)).unwrap_or_default();
    format!(
        "<!DOCTYPE html><html lang=\"fr\"><head><meta charset=\"utf-8\"><title>Relevé des paiements des agents — Plafond</title>\
<style>body{{font:14px/1.5 system-ui,sans-serif;color:#111;max-width:900px;margin:30px auto;padding:0 16px}}h1{{font-size:22px}}h2{{font-size:17px;border-top:1px solid #ccc;padding-top:14px}}\
table{{border-collapse:collapse;width:100%;margin:8px 0}}td,th{{border:1px solid #ccc;padding:5px 7px;text-align:left;font-size:13px}}code,a{{font-family:ui-monospace,monospace;font-size:12px;word-break:break-all}}\
.ok{{color:#0a6b4f}}.ko{{color:#b3261e}}.note{{color:#555;font-size:12.5px}}@media print{{a{{color:#111;text-decoration:none}}}}</style></head><body>\
<h1>Relevé des paiements des agents (preuve de sinistre)</h1><p class=\"note\">Émis le {emis}. Format {FORMAT}. Chaque transaction se vérifie sur le registre public ; en cas d'écart, le registre fait foi.</p>{b}</body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::AchatVu;

    fn etat(achats: Vec<(&str, u64, u64)>) -> EtatCoeur {
        let mut e: EtatCoeur = serde_json::from_value(serde_json::json!({
            "version": crate::coffre::VERSION_V092, "owner": "00", "capacite": 50_000_000i64, "periode": crate::JOUR_DAA,
            "agent": "00", "cree_daa": 0, "apports": [{ "txid": "aa", "sompi": 1_000_000_000u64, "daa": 0 }]
        }))
        .expect("état de test");
        e.achats = achats.into_iter().map(|(t, s, d)| AchatVu { txid: t.into(), sompi: s, daa: d, ..Default::default() }).collect();
        e
    }

    #[test]
    fn journal_complet_et_corrections() {
        let e = etat(vec![("t1", 10, 100), ("t2", 20, 200)]);
        let j = a_ajouter(&[], &e, 1);
        assert_eq!(j.len(), 2);
        assert!(j.iter().all(|l| l.genre == "paiement"));
        // Rien de neuf : rien à ajouter.
        assert!(a_ajouter(&j, &e, 2).is_empty());
        // Réorganisation : t2 réduit à 5, puis défait.
        let e2 = etat(vec![("t1", 10, 100), ("t2", 5, 200)]);
        let c = a_ajouter(&j, &e2, 3);
        assert_eq!((c.len(), c[0].genre.as_str(), c[0].sompi), (1, "correction", 5));
        let mut j2 = j.clone();
        j2.extend(c);
        let e3 = etat(vec![("t1", 10, 100)]);
        let c = a_ajouter(&j2, &e3, 4);
        assert_eq!((c.len(), c[0].txid.as_str(), c[0].sompi), (1, "t2", 0));
        j2.extend(c);
        assert_eq!(consolider(&j2).iter().map(|p| (p.txid.as_str(), p.sompi)).collect::<Vec<_>>(), vec![("t1", 10)]);
        // Achat sorti de l'état parce que trop ancien (fenêtre de 50) : PAS une correction.
        let e4 = etat(vec![("t3", 7, 300)]);
        let mut j3 = j.clone();
        j3.extend(a_ajouter(&j3, &e4, 5));
        assert_eq!(consolider(&j3).len(), 3, "t1 et t2 restent dans le relevé");
    }

    #[test]
    fn controles_de_borne() {
        let c = 50_000_000i64;
        let r = crate::JOUR_DAA;
        let jour = r as u64;
        // Fenêtre glissante.
        let p = |v: Vec<(u64, u64)>| v.into_iter().enumerate().map(|(i, (s, d))| Paiement { txid: format!("t{i}"), sompi: s, daa: d, instant_ms: 0, corrige: false }).collect::<Vec<_>>();
        assert_eq!(pire_fenetre(&p(vec![(10, 0), (20, 10), (30, jour + 20)]), jour), 30);
        assert_eq!(pire_fenetre(&p(vec![(10, 0), (20, 10), (30, jour + 5)]), jour), 50);
        assert_eq!(pire_fenetre(&[], jour), 0);
        assert_eq!(borne(1, c, r, jour), 2 * c as u64);
        // Un budget honnête : respecté ; un relevé au-dessus de la borne : signalé.
        let e = etat(vec![("t1", 40_000_000, 10), ("t2", 50_000_000, jour + 20)]);
        let j = a_ajouter(&[], &e, 1);
        let rp = rapport("Agent", &e, None, &j, 0);
        assert!(rp.controles.iter().all(|x| x.respecte), "{:?}", rp.controles);
        let e = etat(vec![("t1", 90_000_000, 10), ("t2", 90_000_000, 20)]);
        let rp = rapport("Agent", &e, None, &a_ajouter(&[], &e, 1), 0);
        assert!(!rp.controles[0].respecte);
        let h = html(&[rp]);
        assert!(h.contains("ANOMALIE"));
    }

    #[test]
    fn html_echappe_tout() {
        let e = etat(vec![("<script>x</script>", 1, 1)]);
        let rp = rapport("<img src=x onerror=alert(1)>", &e, None, &a_ajouter(&[], &e, 1), 0);
        let h = html(&[rp]);
        assert!(!h.contains("<script>x") && !h.contains("<img src=x"));
        assert!(h.contains("&lt;img src=x"));
        assert_eq!(date(0), "1970-01-01 00:00 UTC");
        assert_eq!(date(1_796_140_800_000), "2026-12-01 16:00 UTC");
    }

    /// Exemple à regarder : `cargo test --release exemple_releve -- --ignored` écrit /tmp/releve-exemple.html.
    #[test]
    #[ignore]
    fn exemple_releve() {
        let j = crate::JOUR_DAA as u64;
        let e = etat(vec![
            ("78fa19920dba8f78bac2b76f94df86fbb48c9456173051620106d52076849031", 5_150_000, 638_487_302),
            ("c63f50a2d4e1b8f0a9c7e6d5b4a3928170f6e5d4c3b2a19087f6e5d4c3b2a190", 5_150_000, 638_487_302 + j / 2),
            ("aefab3441c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d0324", 12_000_000, 638_487_302 + 2 * j),
        ]);
        let mut jl = a_ajouter(&[], &e, 1_796_150_000_000);
        jl[1].instant_ms = 1_796_193_000_000;
        jl[2].instant_ms = 1_796_323_000_000;
        let r = rapport("Agent de recherche", &e, None, &jl, 1_796_340_000_000);
        std::fs::write("/tmp/releve-exemple.html", html(&[r])).unwrap();
    }
}
