//! Le coffre Plafond (cœur v0.6) sur le réseau : création, paiement, rechargement, gel, état.
//!
//! Un coffre = une adresse (le script ne change jamais) et les pièces qu'elle contient. Il n'y a
//! pas d'état à suivre sur la chaîne : on lit les pièces de l'adresse sur le nœud, avec leur score
//! d'inscription, et le réseau fait respecter le rythme (verrou relatif). Le fichier local ne garde
//! que les réglages et les apports du propriétaire, pour tracer la courbe de perte promise.

use crate::coeur::{self, Coeur};
use crate::*;

pub const VERSION: &str = "coeur-v0.7";
/// Coffres à lignée (cœur v0.9.2, src/coffre092.rs) : ceux que l'outil crée maintenant. Le coffre
/// s'identifie par son adresse ET sa lignée ; son budget, ce sont les pièces de cette lignée.
pub const VERSION_V092: &str = "coeur-v0.9.2";
/// Fiche d'un coffre à destinataire imposé (cœur v0.11 ; la v0.10, essai du 3 déc., est retirée et
/// sa fiche « coeur-v0.10 » n'est plus reconnue). Le fichier d'état garde `VERSION_V092`
/// (même famille « à lignée ») et le champ `destinataire` ; seule la fiche publique change de nom.
pub const VERSION_V011: &str = "coeur-v0.11";
/// Destinataire imposé du prochain coffre créé (`deployer --destinataire <adresse>`, ou la variable
/// PLAFOND_DESTINATAIRE). `None` : coffre libre.
pub static DESTINATAIRE_COURANT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub fn destinataire_demande() -> Option<String> {
    DESTINATAIRE_COURANT.lock().unwrap_or_else(|e| e.into_inner()).clone()
        .or_else(|| std::env::var("PLAFOND_DESTINATAIRE").ok().filter(|a| !a.trim().is_empty()))
}
/// Coffres créés avant l'adresse de retour : retrouvés et gelables, plus créés.
pub const VERSION_V06: &str = "coeur-v0.6";
/// Marge (unités DAA, ≈ 2 s) entre l'âge lu et l'âge exigé : le bloc qui accepte le paiement est
/// toujours un peu plus tard que la lecture.
pub const MARGE: u64 = 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Apport {
    pub txid: String,
    pub sompi: u64,
    pub daa: u64,
}

/// Fichier local d'un coffre v0.6 : réglages et apports du propriétaire. Rien de secret, rien
/// d'indispensable : sans lui, le coffre se retrouve depuis les clés et les réglages.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EtatCoeur {
    pub version: String,
    /// Adresse de retour du coffre (v0.7) : seule destination possible du gel et du retrait.
    /// Absente : coffre v0.6 (le gel rend au propriétaire).
    #[serde(default)]
    pub retour: Option<String>,
    pub capacite: i64,
    pub periode: i64,
    pub agent: String,
    pub cree_daa: u64,
    #[serde(default)]
    pub apports: Vec<Apport>,
    /// Pièces vues à la dernière lecture (outpoint, valeur) : sert à reconnaître les achats.
    #[serde(default)]
    pub vues: Vec<(String, u64)>,
    /// Achats reconnus (les 50 derniers), plus récents en dernier.
    #[serde(default)]
    pub achats: Vec<AchatVu>,
    /// Cœur v0.10 : adresse du SEUL bénéficiaire que l'agent peut payer, fixée à la création.
    /// Absente : coffre libre (cœur v0.9.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destinataire: Option<String>,
    /// Coffre à lignée (v0.9.2) : identifiant de covenant de la lignée, en hexadécimal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lignee: Option<String>,
    /// Coffre à lignée : ce qu'il faut pour recalculer l'identifiant de la lignée sans faire
    /// confiance à personne (pièce dépensée par la création et valeurs des pièces créées).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genese: Option<Genese>,
    /// Coffre à lignée : plafond de frais inscrit dans le sas (adresse de dépôt).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sas_max_frais: Option<i64>,
    /// Coffre à lignée : signature du propriétaire sur l'adresse de dépôt (publique, vérifiable).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attestation: Option<String>,
    /// Retraits partiels du propriétaire : de l'argent repris, pas une dépense de l'agent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retraits: Vec<Apport>,
    /// Coffre à lignée : transactions de versement des dépôts reçus au sas (des apports qui ne
    /// viennent pas de la trésorerie). Sert seulement à les afficher sous leur vrai nom.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versements: Vec<String>,
    /// W11 (spec/red-team/systeme-2026-11-28.md) : transactions qui ont remis à zéro l'âge d'une
    /// pièce du coffre sans vrai dépôt et sans passer par cet outil. Seule la clé du propriétaire
    /// le peut : la console en fait une alerte. Les 10 dernières.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ages_remis: Vec<String>,
}

/// La création d'un coffre à lignée, telle que le réseau l'a vue : l'identifiant de la lignée est
/// blake2b(pièce dépensée en entrée 0 ; indice, valeur et script de chaque pièce créée).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Genese {
    pub txid: String,
    /// Pièce dépensée par l'entrée 0 de la création.
    pub entree_txid: String,
    pub entree_index: u32,
    pub valeurs: Vec<u64>,
    /// Bloc de tête du réseau noté juste AVANT la création : point de départ pour relire la
    /// transaction de création sur un nœud, sans indexeur (src/verification.rs). Absent pour les
    /// coffres créés avant le 28 nov. 2026 : leur création ne se relit pas, elle se prouve par calcul.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repere: Option<String>,
}

/// Un achat de l'agent, reconnu sur la chaîne : une pièce a disparu et sa continuation est apparue.
/// La dépense comprend les frais ; le bénéficiaire n'est pas lisible sans index des transactions.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct AchatVu {
    pub txid: String,
    pub sompi: u64,
    pub daa: u64,
    /// Pièces disparues entre les deux lectures qui ont fait reconnaître cet achat (outpoint,
    /// valeur). Si l'une d'elles réapparaît, la dépense a été défaite par une réorganisation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entrees: Vec<(String, u64)>,
    /// Continuations apparues avec cet achat (outpoints) : elles n'existent plus si l'achat est défait.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sorties: Vec<String>,
}

fn cle(p: &Piece) -> String {
    format!("{}:{}", p.outpoint.transaction_id, p.outpoint.index)
}

/// R57 : la date d'un apport est notée avant l'envoi (score virtuel lu sur le nœud). Si la pièce
/// est en réalité inscrite à un score plus petit (mineur en retard sur notre nœud, réorganisation),
/// son âge court depuis plus tôt que la courbe affichée. On recale donc l'apport sur l'inscription
/// lue sur le nœud, uniquement vers le passé : la courbe promise ne peut que s'élargir, jamais se
/// resserrer à tort. Renvoie vrai si une date a changé.
pub fn recaler_apports(e: &mut EtatCoeur, pieces: &[Piece]) -> bool {
    let mut change = false;
    for p in pieces {
        let Some(inscrit) = p.creation else { continue };
        let txid = p.outpoint.transaction_id.to_string();
        for a in e.apports.iter_mut().filter(|a| a.txid == txid && a.daa > inscrit) {
            a.daa = inscrit;
            change = true;
        }
    }
    if let Some(premier) = e.apports.iter().map(|a| a.daa).min().filter(|d| *d < e.cree_daa) {
        e.cree_daa = premier;
        change = true;
    }
    change
}

/// Compare les pièces lues aux pièces vues la dernière fois et enregistre les achats.
/// Une pièce nouvelle qui n'est pas un apport du propriétaire est une continuation ; la dépense est
/// ce qui a disparu moins ce qui est réapparu. Renvoie vrai si l'état a changé.
pub fn suivre(e: &mut EtatCoeur, pieces: &[Piece], now: u64) -> bool {
    let recale = recaler_apports(e, pieces);
    let actuelles: Vec<(String, u64)> = pieces.iter().filter(|p| p.creation.is_some()).map(|p| (cle(p), p.valeur)).collect();
    if actuelles == e.vues {
        return recale;
    }
    if !e.vues.is_empty() {
        // Réorganisation (chaos réseau) : une pièce qu'un achat reconnu avait dépensée réapparaît.
        // C'est la preuve qu'une dépense déjà comptée est défaite. La valeur revenue (pièces
        // réapparues comprises) moins ce qui a disparu est alors déduite des achats : d'abord de
        // ceux qui sont certainement défaits (ceux qui dépensaient une pièce réapparue, puis ceux
        // qui dépensaient leurs continuations), ensuite des plus récents. Une transaction
        // ré-inscrite à l'identique est ainsi comptée une fois, et un paiement concurrent inscrit
        // à la place l'est à son vrai montant. Sans pièce réapparue, un retour net n'est jamais
        // déduit : il peut venir d'un dépôt d'un tiers, qui ne doit pas pouvoir effacer les achats.
        let nouvelles_cles: std::collections::HashSet<&str> = actuelles.iter().filter(|a| !e.vues.contains(a)).map(|a| a.0.as_str()).collect();
        let reapparues: std::collections::HashSet<String> =
            e.achats.iter().flat_map(|a| a.entrees.iter()).filter(|k| nouvelles_cles.contains(k.0.as_str())).map(|k| k.0.clone()).collect();
        let mut defaites = reapparues.clone();
        let mut defaits = vec![false; e.achats.len()];
        loop {
            let mut change = false;
            for (i, a) in e.achats.iter().enumerate() {
                if !defaits[i] && a.entrees.iter().any(|k| defaites.contains(&k.0)) {
                    defaits[i] = true;
                    defaites.extend(a.sorties.iter().cloned());
                    change = true;
                }
            }
            if !change {
                break;
            }
        }
        let apports: std::collections::HashSet<&str> = e.apports.iter().map(|a| a.txid.as_str()).collect();
        let parties: Vec<&(String, u64)> = e.vues.iter().filter(|v| !actuelles.contains(v)).collect();
        let disparues: u64 = parties.iter().map(|v| v.1).sum();
        let nouvelles: Vec<&(String, u64)> = actuelles.iter().filter(|a| !e.vues.contains(a) && !reapparues.contains(&a.0)).collect();
        let revenant: u64 = actuelles.iter().filter(|a| reapparues.contains(&a.0)).map(|a| a.1).sum();
        let continuations: Vec<&&(String, u64)> = nouvelles.iter().filter(|n| !apports.contains(n.0.split(':').next().unwrap_or(""))).collect();
        // Pièces d'un apport : ce qui dépasse l'apport vient d'une pièce du coffre regonflée (R62),
        // ce n'est pas une dépense.
        let mut par_apport: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
        for n in nouvelles.iter().filter(|n| apports.contains(n.0.split(':').next().unwrap_or(""))) {
            *par_apport.entry(n.0.split(':').next().unwrap_or("")).or_default() += n.1;
        }
        let recycle: u64 = par_apport
            .iter()
            .map(|(t, v)| v.saturating_sub(e.apports.iter().filter(|a| a.txid == *t).map(|a| a.sompi).sum()))
            .sum();
        let revenu: u64 = continuations.iter().map(|n| n.1).sum::<u64>() + recycle;
        // Reprise du propriétaire (retrait partiel vers l'adresse de retour) : sa continuation n'est
        // pas un achat de l'agent. Si un achat a eu lieu entre les deux mêmes lectures, il reste
        // compté (ce qui est sorti moins les montants repris : les frais de la reprise y restent,
        // l'erreur ne peut que grossir les achats, jamais les cacher).
        let txid_de = |cle: &str| cle.split(':').next().unwrap_or("").to_string();
        let reprises: std::collections::HashSet<String> = e.retraits.iter().map(|r| r.txid.clone()).collect();
        let repris: u64 = e.retraits.iter().filter(|r| continuations.iter().any(|n| txid_de(&n.0) == r.txid)).map(|r| r.sompi).sum();
        let achat = continuations.iter().rev().find(|n| !reprises.contains(&txid_de(&n.0)));
        // W11 : une pièce remplacée par une pièce au moins aussi grosse, mais grossie de moins que
        // la capacité, par une transaction que cet outil n'a pas faite. Ce n'est ni un paiement (la
        // pièce diminuerait), ni un versement du sas (au moins la capacité), ni un geste de cet
        // outil (apports, reprises et versements sont connus) : c'est la clé du propriétaire,
        // utilisée ailleurs, qui a remis l'âge à zéro.
        for n in &continuations {
            let t = txid_de(&n.0);
            let connue = reprises.contains(&t) || e.versements.contains(&t) || e.ages_remis.contains(&t);
            let remise = e.vues.iter().any(|v| !actuelles.contains(v) && n.1 >= v.1 && ((n.1 - v.1) as i128) < e.capacite as i128);
            if !connue && remise {
                e.ages_remis.push(t);
                let n = e.ages_remis.len();
                if n > 10 {
                    e.ages_remis.drain(..n - 10);
                }
            }
        }
        let perte = match achat {
            None => 0,
            Some(_) => disparues.saturating_sub(revenu).saturating_sub(repris).saturating_sub(revenant),
        };
        if !reapparues.is_empty() {
            let mut retour = (revenu + repris + revenant).saturating_sub(disparues);
            let ordre: Vec<usize> = (0..e.achats.len()).rev().filter(|i| defaits[*i]).chain((0..e.achats.len()).rev().filter(|i| !defaits[*i])).collect();
            for i in ordre {
                let pris = retour.min(e.achats[i].sompi);
                e.achats[i].sompi -= pris;
                retour -= pris;
            }
            e.achats.retain(|a| a.sompi > 0);
        }
        if let (Some(dernier), true) = (achat, perte > 0) {
            e.achats.push(AchatVu {
                txid: dernier.0.split(':').next().unwrap_or("").to_string(),
                sompi: perte,
                daa: now,
                entrees: parties.iter().map(|v| (*v).clone()).collect(),
                sorties: continuations.iter().map(|n| n.0.clone()).collect(),
            });
            let n = e.achats.len();
            if n > 50 {
                e.achats.drain(..n - 50);
            }
        }
    }
    e.vues = actuelles;
    true
}

/// Enregistre l'état suivi (achats reconnus) ; erreur ignorée : ce n'est qu'un affichage.
pub fn memoriser(e: &EtatCoeur) {
    let _ = enregistrer(e);
    // Journal complet des paiements (preuve de sinistre) : l'état n'en garde que les 50 derniers.
    crate::sinistre::journaliser(&state_path(), e);
}

pub fn charger() -> Option<EtatCoeur> {
    let e: EtatCoeur = serde_json::from_str(&fs::read_to_string(state_path()).ok()?).ok()?;
    (e.version == VERSION || e.version == VERSION_V06 || (e.version == VERSION_V092 && e.lignee.is_some())).then_some(e)
}

/// Adresse de retour d'un coffre : celle fixée à la création, sinon l'adresse du propriétaire
/// (valeur par défaut, et seule destination possible d'un coffre v0.6).
pub fn adresse_retour(e: Option<&EtatCoeur>, owner_pk: &[u8]) -> Res<Address> {
    match e.and_then(|e| e.retour.as_deref()) {
        Some(a) => valider_retour(a),
        None => Ok(Address::new(Prefix::Testnet, Version::PubKey, owner_pk)),
    }
}

/// Adresse de retour saisie par l'utilisateur : une adresse du réseau de test, valide.
pub fn valider_retour(a: &str) -> Res<Address> {
    let adr = Address::try_from(a.trim()).map_err(|_| crate::langue::trf(format!("adresse de retour invalide : {a}"), format!("invalid return address: {a}")))?;
    if adr.prefix != Prefix::Testnet {
        return Err(crate::langue::tr("adresse de retour : une adresse du réseau de test (kaspatest:…) est attendue", "return address: a test network address (kaspatest:…) is expected").into());
    }
    Ok(adr)
}

/// Empreinte de l'adresse de retour, telle que le contrat la compare (v0.7).
pub fn empreinte_retour(adr: &Address) -> Vec<u8> {
    crate::sequestre::spk_hash(&pay_to_address_script(adr)).to_vec()
}

pub fn enregistrer(e: &EtatCoeur) -> Res<()> {
    let p = state_path();
    if let Some(dir) = std::path::Path::new(&p).parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(p, serde_json::to_string_pretty(e)?)?;
    Ok(())
}

/// Le contrat du coffre : réglages du fichier s'il existe (ils font foi), sinon règles courantes.
pub fn coeur_de(owner_pk: &[u8], agent_pk: &[u8]) -> Res<Coeur> {
    coeur_selon(charger().as_ref(), owner_pk, agent_pk)
}

/// Le contrat d'un coffre d'après son fichier d'état (`None` : pas de coffre, règles courantes).
pub fn coeur_selon(e: Option<&EtatCoeur>, owner_pk: &[u8], agent_pk: &[u8]) -> Res<Coeur> {
    let (capacite, periode) = match &e {
        Some(e) => (e.capacite, e.periode),
        None => (regles().capacite, regles().recharge_daa),
    };
    let retour = match &e {
        Some(e) if e.version == VERSION_V06 => None,
        // Adresse enregistrée invalide (fichier modifié à la main) : repli sur le propriétaire.
        _ => Some(empreinte_retour(
            &adresse_retour(e, owner_pk).unwrap_or_else(|_| Address::new(Prefix::Testnet, Version::PubKey, owner_pk)),
        )),
    };
    // Destinataire illisible ou incohérent : erreur. Un repli sur « libre » donnerait un autre
    // script (une autre adresse), sans contrôle local du bénéficiaire.
    let destinataire = match e {
        Some(e) => destinataire_de(e)?,
        None => None,
    };
    let c = Coeur { owner: owner_pk.to_vec(), agent: agent_pk.to_vec(), capacite, periode, retour, destinataire };
    // Red team v0.11, O1 : un coffre v0.10 n'est pas relu comme un coffre v0.11 (autre script, autre adresse).
    if let Some(e) = e.filter(|_| c.destinataire.is_some()) {
        if crate::coffre092::est_coffre_v010(&c, e) {
            return Err(crate::langue::tr("coffre à destinataire imposé créé en cœur v0.10 (essai du 3 déc. 2026, retiré) : cet outil ne relit que la v0.11, dont le script et l'adresse diffèrent. Ses pièces sont intactes à son adresse v0.10 ; pour le fermer, utilisez une version de l'outil qui gère la v0.10, avec ce même fichier d'état. Rien n'a été envoyé.", "fixed-payee vault created with core v0.10 (trial of 3 Dec 2026, withdrawn): this tool only reads v0.11, whose script and address differ. Its coins are intact at its v0.10 address; to close it, use a version of the tool that handles v0.10, with this same state file. Nothing was sent.").into());
        }
    }
    Ok(c)
}

/// Version du cœur d'un NOUVEAU coffre, selon PLAFOND_COEUR (`v0.7` : ancien cœur, essais de
/// comparaison) et le destinataire imposé demandé.
pub fn version_a_creer(plafond_coeur: Option<&str>, destinataire: Option<&str>) -> Res<&'static str> {
    Ok(match (plafond_coeur == Some("v0.7"), destinataire.is_some()) {
        // Le cœur v0.7 ne sait pas imposer un destinataire : créer quand même donnerait un coffre
        // LIBRE à qui en a demandé un bridé.
        (true, true) => return Err(crate::langue::tr("destinataire imposé demandé (--destinataire ou PLAFOND_DESTINATAIRE) avec PLAFOND_COEUR=v0.7 : le cœur v0.7 ne l'impose pas ; retirez l'un des deux", "fixed payee requested (--destinataire or PLAFOND_DESTINATAIRE) with PLAFOND_COEUR=v0.7: core v0.7 does not enforce it; remove one of the two").into()),
        (true, false) => VERSION,
        (false, true) => VERSION_V011,
        (false, false) => VERSION_V092,
    })
}

/// Arguments de `deployer [adresse_de_retour] [--destinataire <adresse>]` : (retour, destinataire).
pub fn args_deployer(args: &[String]) -> Res<(Option<String>, Option<String>)> {
    let (mut libres, mut destinataire): (Vec<String>, Option<String>) = (vec![], None);
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--destinataire" {
            let d = args.get(i + 1).filter(|d| !d.starts_with("--")).ok_or_else(|| crate::langue::tr("--destinataire attend une adresse", "--destinataire expects an address"))?;
            if destinataire.replace(d.clone()).is_some() {
                return Err(crate::langue::tr("--destinataire donné deux fois : un coffre n'a qu'un destinataire imposé", "--destinataire given twice: a vault has only one fixed payee").into());
            }
            i += 2;
        } else if args[i].starts_with("--") {
            return Err(crate::langue::trf(format!("option inconnue pour `deployer` : {}", args[i]), format!("unknown option for `deployer`: {}", args[i])).into());
        } else {
            libres.push(args[i].clone());
            i += 1;
        }
    }
    // Rien n'est ignoré : une seconde adresse sans drapeau est sans doute un destinataire oublié.
    if libres.len() > 1 {
        return Err(crate::langue::trf(format!("argument en trop pour `deployer` : {} (pour imposer un destinataire : --destinataire <adresse>)", libres[1]), format!("extra argument for `deployer`: {} (to fix a payee: --destinataire <address>)", libres[1])).into());
    }
    Ok((libres.pop(), destinataire))
}

/// Destinataire imposé d'un coffre (cœur v0.10), lu dans son fichier d'état : empreinte du script
/// de l'adresse enregistrée. Erreur si l'adresse est mal formée ou n'est pas sous sa forme exacte
/// (jamais de repli silencieux sur « libre » : le coffre aurait une autre adresse), et erreur si le
/// coffre n'a pas de lignée : un cœur v0.7 ou v0.6 n'impose aucun destinataire, l'outil ne doit
/// ni l'annoncer ni s'en servir pour refuser un paiement que le réseau accepterait.
pub fn destinataire_de(e: &EtatCoeur) -> Res<Option<[u8; 32]>> {
    match e.destinataire.as_deref() {
        None => Ok(None),
        Some(a) => {
            if lignee_de(Some(e)).is_none() {
                return Err(crate::langue::tr("fichier d'état incohérent : un destinataire imposé est inscrit, mais ce coffre n'a pas de lignée (cœur v0.7 ou v0.6) et son script n'en impose aucun", "inconsistent state file: a fixed payee is recorded, but this vault has no lineage (core v0.7 or v0.6) and its script enforces none").into());
            }
            let adr = destinataire_exact(a)?;
            Ok(Some(crate::sequestre::spk_hash(&pay_to_address_script(&adr))))
        }
    }
}

/// Adresse de destinataire imposé ENREGISTRÉE ou REÇUE (fichier d'état, fiche, attestation) : la
/// même règle que `valider_destinataire`, et en plus sa forme exacte, celle que l'outil écrit.
/// Elle est affichée telle quelle à qui lit la fiche : ni espace, ni saut de ligne, ni autre casse.
pub fn destinataire_exact(a: &str) -> Res<Address> {
    let adr = valider_destinataire(a)?;
    if adr.to_string() != a {
        return Err(crate::langue::trf(format!("adresse de destinataire imposé : forme inattendue (attendu exactement {adr})"), format!("fixed payee address: unexpected form (expected exactly {adr})")).into());
    }
    Ok(adr)
}

/// Destinataire imposé d'un NOUVEAU coffre : refusé s'il vide la règle de son sens. Le réseau, lui,
/// accepterait ces coffres ; c'est à l'outil de ne pas les créer.
pub fn controler_destinataire(dest: &Address, retour: &Address, agent_pk: &[u8]) -> Res<()> {
    if dest == retour {
        return Err(crate::langue::tr("le destinataire imposé ne peut pas être l'adresse de retour", "the fixed payee cannot be the return address").into());
    }
    if destinataire_sans_effet(dest, agent_pk, None).is_some() {
        return Err(crate::langue::tr("le destinataire imposé ne peut pas être une adresse de la clé de l'agent : qui volerait cette clé se paierait lui-même", "the fixed payee cannot be an address of the agent's key: whoever stole that key would pay themselves").into());
    }
    Ok(())
}

/// Un destinataire imposé que le réseau impose bel et bien, mais qui ne protège pas comme on le
/// croirait, et pourquoi (`None` : rien à signaler). `retour` : empreinte de l'adresse de retour.
///  - une adresse de la clé de l'agent (Schnorr, ou ECDSA des deux parités) : la clé volée se paie ;
///  - l'adresse de retour du coffre : l'agent « paie » le propriétaire, ce n'est pas un fournisseur.
pub fn destinataire_sans_effet(dest: &Address, agent_pk: &[u8], retour: Option<&[u8]>) -> Option<&'static str> {
    let cle = dest.payload.as_slice();
    let a_l_agent = match dest.version {
        Version::PubKey => cle == agent_pk,
        Version::PubKeyECDSA => cle.len() == 33 && &cle[1..] == agent_pk,
        Version::ScriptHash => false,
    };
    if a_l_agent {
        return Some("une adresse de la clé de l'agent");
    }
    if retour.is_some_and(|r| r == empreinte_retour(dest).as_slice()) {
        return Some("l'adresse de retour du coffre");
    }
    None
}

/// Adresse de destinataire imposé : une adresse du réseau de test, comme l'adresse de retour.
pub fn valider_destinataire(a: &str) -> Res<Address> {
    let adr = Address::try_from(a.trim()).map_err(|_| crate::langue::trf(format!("adresse de destinataire invalide : {a}"), format!("invalid payee address: {a}")))?;
    if adr.prefix != Prefix::Testnet {
        return Err(crate::langue::tr("destinataire imposé : une adresse du réseau de test (kaspatest:…) est attendue", "fixed payee: a test network address (kaspatest:…) is expected").into());
    }
    Ok(adr)
}

/// Lignée d'un coffre v0.9.2 (aucune pour un coffre v0.7 ou v0.6).
pub fn lignee_de(e: Option<&EtatCoeur>) -> Option<Hash> {
    let e = e.filter(|e| e.version == VERSION_V092)?;
    let octets = hex::decode(e.lignee.as_deref()?).ok()?;
    Some(Hash::from_bytes(<[u8; 32]>::try_from(octets.as_slice()).ok()?))
}

/// Le script du coffre selon sa version : v0.9.2 s'il a une lignée, sinon v0.7 (ou v0.6).
pub fn art_de(coeur: &Coeur, e: Option<&EtatCoeur>) -> Res<SilAbiArtifact> {
    if lignee_de(e).is_some() { coeur.artifact_lignee() } else { coeur.artifact() }
}

/// Le script du coffre en cours (fichier d'état local).
pub fn art_courant(coeur: &Coeur) -> Res<SilAbiArtifact> {
    art_de(coeur, charger().as_ref())
}

/// L1 : les pièces qui SONT le coffre. Coffre à lignée : celles qui portent sa lignée, et elles
/// seules (une pièce envoyée par un tiers à la même adresse n'en fait pas partie). Coffre v0.7 :
/// toutes les pièces de l'adresse, comme avant.
pub fn du_coffre(pieces: Vec<Piece>, lignee: Option<Hash>) -> (Vec<Piece>, Vec<Piece>) {
    match lignee {
        Some(x) => pieces.into_iter().partition(|p| p.lignee == Some(x)),
        None => (pieces, vec![]),
    }
}

pub fn adresse(art: &SilAbiArtifact) -> Res<Address> {
    Ok(extract_script_pub_key_address(&vault_spk(art), Prefix::Testnet).map_err(|_| crate::langue::tr("adresse de coffre invalide", "invalid vault address"))?)
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub outpoint: TransactionOutpoint,
    pub valeur: u64,
    /// Score DAA du bloc qui a inscrit la pièce ; `None` : pas encore confirmée.
    pub creation: Option<u64>,
    /// Lignée (identifiant de covenant) portée par la pièce, lue sur le nœud.
    pub lignee: Option<Hash>,
}

/// Pièces de l'adresse du coffre, lues sur le nœud (le nœud fait foi).
pub async fn pieces(c: &KaspaRpcClient, art: &SilAbiArtifact) -> Res<Vec<Piece>> {
    let spk = vault_spk(art);
    Ok(c.get_utxos_by_addresses(vec![adresse(art)?])
        .await?
        .into_iter()
        .filter(|u| u.utxo_entry.script_public_key == spk)
        .map(|u| Piece {
            lignee: u.utxo_entry.covenant_id,
            outpoint: u.outpoint.clone().into(),
            valeur: u.utxo_entry.amount,
            creation: (u.utxo_entry.block_daa_score != u64::MAX).then_some(u.utxo_entry.block_daa_score),
        })
        .collect())
}

/// Pièces du propriétaire choisies pour couvrir `montant` + frais.
pub async fn financer(c: &KaspaRpcClient, owner: &Keypair, montant: u64) -> Res<(Vec<UtxoEntry>, Vec<TransactionInput>, u64)> {
    let mut utxos = c.get_utxos_by_addresses(vec![address(owner)]).await?;
    // Largest coins first: a wallet full of small change (campaign payments coming back) must not
    // hide its large coins behind the 20-input limit.
    utxos.sort_by(|a, b| b.utxo_entry.amount.cmp(&a.utxo_entry.amount));
    let (mut entries, mut inputs, mut total) = (vec![], vec![], 0u64);
    for u in utxos.into_iter().filter(|u| u.utxo_entry.block_daa_score != u64::MAX).take(20) {
        total += u.utxo_entry.amount;
        entries.push(u.utxo_entry.clone().into());
        inputs.push(TransactionInput::new_with_compute_budget(u.outpoint.clone().into(), vec![], 0, CB_P2PK));
        if total >= montant + FEE * (inputs.len() as u64 + 1) {
            break;
        }
    }
    if total < montant + FEE * inputs.len().max(1) as u64 {
        return Err(crate::langue::trf(format!("solde du propriétaire insuffisant : {} TKAS, il en faut {}", total as f64 / 1e8, (montant + FEE) as f64 / 1e8), format!("owner balance too low: {} TKAS, {} needed", total as f64 / 1e8, (montant + FEE) as f64 / 1e8)).into());
    }
    Ok((entries, inputs, total))
}

/// Simple fonction de portefeuille : envoie `montant` depuis les pièces ordinaires de la clé `de`
/// vers un script, le reste revenant à `de`. Aucun coffre, aucun contrat.
pub async fn envoyer(c: &KaspaRpcClient, de: &Keypair, vers: &ScriptPublicKey, montant: u64) -> Res<String> {
    let (entries, inputs, total) = financer(c, de, montant).await?;
    let fee = FEE * inputs.len() as u64;
    let mut outputs = vec![TransactionOutput::new(montant, vers.clone())];
    let rendu = total.checked_sub(montant + fee).ok_or_else(|| crate::langue::tr("solde insuffisant pour ce montant et les frais", "balance too low for this amount and the fees"))?;
    if rendu > 0 {
        outputs.push(TransactionOutput::new(rendu, pay_to_address_script(&address(de))));
    }
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, de);
        tx.inputs[i].signature_script = ScriptBuilder::new().add_data(&s)?.drain();
    }
    tx.finalize();
    Ok(c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string())
}

/// Regroupe des petites pièces confirmées de la clé `de` en une seule, renvoyée à elle-même (aucun
/// coffre, aucun contrat). Utile quand un portefeuille de test est émietté par les retours de
/// campagne : `financer` ne prend que ses 20 plus grosses pièces. Prend au plus `max` pièces (les
/// plus grosses d'abord), puis en retire tant que la transaction n'est pas diffusable (masse).
/// Frais : le double du minimum de relais, au moins `FEE`. Rend (txid, montant regroupé, pièces).
/// `deja` : pièces déjà dépensées par un tour précédent (encore dans le mempool), ignorées puis complétées.
pub async fn regrouper(c: &KaspaRpcClient, de: &Keypair, max: usize, deja: &mut std::collections::HashSet<(String, u32)>) -> Res<(String, u64, usize)> {
    let mut utxos = c.get_utxos_by_addresses(vec![address(de)]).await?;
    utxos.retain(|u| u.utxo_entry.block_daa_score != u64::MAX && !deja.contains(&(u.outpoint.transaction_id.to_string(), u.outpoint.index)));
    utxos.sort_by(|a, b| b.utxo_entry.amount.cmp(&a.utxo_entry.amount));
    let spk = pay_to_address_script(&address(de));
    let mut n = utxos.len().min(max);
    while n >= 2 {
        let choisies = &utxos[..n];
        let entries: Vec<UtxoEntry> = choisies.iter().map(|u| u.utxo_entry.clone().into()).collect();
        let inputs: Vec<TransactionInput> = choisies.iter().map(|u| TransactionInput::new_with_compute_budget(u.outpoint.clone().into(), vec![], 0, CB_P2PK)).collect();
        let total: u64 = entries.iter().map(|e| e.amount).sum();
        let essai = Transaction::new(1, inputs.clone(), vec![TransactionOutput::new(total, spk.clone())], 0, Default::default(), 0, vec![]);
        let frais = (masse::frais_relais(&essai) * 2).max(FEE);
        let Some(net) = total.checked_sub(frais) else { n -= 1; continue };
        let mut tx = Transaction::new(1, inputs, vec![TransactionOutput::new(net, spk.clone())], 0, Default::default(), 0, vec![]);
        if !masse::masses(&tx, &entries).is_some_and(|m| m.standard()) {
            n = n * 9 / 10;
            continue;
        }
        for i in 0..tx.inputs.len() {
            let s = sign(&tx, &entries, i, de);
            tx.inputs[i].signature_script = ScriptBuilder::new().add_data(&s)?.drain();
        }
        tx.finalize();
        let txid = c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string();
        deja.extend(choisies.iter().map(|u| (u.outpoint.transaction_id.to_string(), u.outpoint.index)));
        return Ok((txid, net, n));
    }
    Err(crate::langue::tr("rien à regrouper : moins de deux pièces confirmées", "nothing to merge: fewer than two confirmed coins").into())
}

/// Découpe un dépôt en `k` pièces presque égales (la dernière prend le reste).
pub fn decouper(montant: u64, k: i64) -> Vec<u64> {
    let k = k.max(1) as u64;
    let part = montant / k;
    (0..k).map(|i| if i + 1 == k { montant - part * (k - 1) } else { part }).collect()
}

/// Envoie `montant` du propriétaire vers l'adresse du coffre, en `k` pièces (création ou rechargement).
async fn verser(c: &KaspaRpcClient, owner: &Keypair, art: &SilAbiArtifact, montant: u64, k: i64) -> Res<String> {
    let (entries, inputs, total) = financer(c, owner, montant).await?;
    let fee = FEE * inputs.len() as u64;
    let mut outputs: Vec<TransactionOutput> = decouper(montant, k).into_iter().map(|v| TransactionOutput::new(v, vault_spk(art))).collect();
    let rendu = total - montant - fee;
    if rendu > 0 {
        outputs.push(TransactionOutput::new(rendu, pay_to_address_script(&address(owner))));
    }
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, owner);
        tx.inputs[i].signature_script = ScriptBuilder::new().add_data(&s)?.drain();
    }
    tx.finalize();
    Ok(c.submit_transaction(garde_diffusion(&tx)?, false).await?.to_string())
}

/// Crée le coffre de l'agent : une pièce à l'adresse du contrat. Pas de genèse, pas de lignée.
pub async fn deployer(owner: &Keypair, agent: &Keypair) -> Res<String> {
    deployer_vers(owner, agent, std::env::var("PLAFOND_RETOUR").ok().filter(|a| !a.trim().is_empty()).as_deref()).await
}

/// Crée le coffre avec une adresse de retour : `None` = l'adresse du propriétaire (par défaut).
pub async fn deployer_vers(owner: &Keypair, agent: &Keypair, retour: Option<&str>) -> Res<String> {
    if charger().is_some() || load_state().is_ok() {
        return Err(crate::langue::tr("un coffre est déjà déployé", "a vault is already deployed").into());
    }
    // Nouveaux coffres : cœur v0.9.2, à lignée. PLAFOND_COEUR=v0.7 garde l'ancien cœur (essais de
    // comparaison) ; les coffres v0.7 existants restent gérés par les fonctions ci-dessous.
    if version_a_creer(std::env::var("PLAFOND_COEUR").ok().as_deref(), destinataire_demande().as_deref())? != VERSION {
        return crate::coffre092::creer(owner, agent, retour).await;
    }
    let r = regles();
    let retour_adr = match retour {
        Some(a) => valider_retour(a)?,
        None => address(owner),
    };
    let coeur = Coeur {
        owner: xonly(owner),
        agent: agent_pk(agent),
        capacite: r.capacite,
        periode: r.recharge_daa,
        retour: Some(empreinte_retour(&retour_adr)),
 destinataire: None,
    };
    let art = coeur.artifact()?;
    let c = connect().await?;
    let daa = virtual_daa(&c).await?;
    let txid = verser(&c, owner, &art, r.depot, r.pieces).await?;
    let e = EtatCoeur {
        lignee: None,
        genese: None,
        sas_max_frais: None,
        attestation: None,
        retraits: vec![], versements: vec![], ages_remis: vec![],
        version: VERSION.into(),
        // Rien d'enregistré pour l'adresse par défaut : le coffre suit l'adresse du propriétaire.
        retour: retour.map(|_| retour_adr.to_string()),
        capacite: coeur.capacite,
        periode: coeur.periode,
        agent: hex::encode(&coeur.agent),
        cree_daa: daa,
        // Une entrée par pièce : la courbe promise est la somme des courbes des pièces.
        apports: decouper(r.depot, r.pieces).into_iter().map(|sompi| Apport { txid: txid.clone(), sompi, daa }).collect(),
        vues: vec![],
        achats: vec![],
 destinataire: None,
    };
    enregistrer(&e)?;
    println!("Coffre créé (cœur v0.7) : {} TKAS en {} pièce(s) à l'adresse {}", r.depot as f64 / 1e8, r.pieces, adresse(&art)?);
    println!("Adresse de retour (gel, retrait) : {retour_adr}");
    println!("Transaction : {}", explorer(&txid));
    liberer(&c).await?;
    Ok(txid)
}

/// Nombre de pièces du mandat, fixé à la création : les apports de la transaction de création
/// (une entrée par pièce, même identifiant).
pub fn pieces_du_mandat(e: &EtatCoeur) -> usize {
    e.apports.first().map(|a| e.apports.iter().filter(|b| b.txid == a.txid).count()).unwrap_or(1).max(1)
}

/// Ce que fait « Ajouter des fonds ».
#[derive(Debug, Clone, PartialEq)]
pub enum Recharge {
    /// Regonfler cette pièce : elle repart d'un âge nul avec l'apport en plus. Le nombre de pièces,
    /// donc le rythme maximal du mandat, ne change pas (R62).
    Regonfler(TransactionOutpoint, u64),
    /// Il manque des pièces (coffre vidé par les achats) : en recréer une rend au mandat son rythme
    /// d'origine, sans le dépasser.
    Nouvelle,
    /// Toutes les pièces utilisables attendent leur confirmation : réessayer dans quelques secondes.
    Attendre,
}

/// R62 : choisir comment recharger sans ajouter de rythme. Chaque pièce a son propre rythme ; créer
/// une pièce de plus ferait dépasser le budget par période affiché dans les règles du mandat.
/// On regonfle donc la pièce qui a le moins de budget disponible maintenant (la plus jeune) : c'est
/// elle qui perd le moins en repartant d'un âge nul.
pub fn choisir_recharge(coeur: &Coeur, pieces: &[Piece], k: usize, now: u64) -> Recharge {
    let utiles: Vec<&Piece> = pieces.iter().filter(|p| p.valeur >= coeur_plancher()).collect();
    if utiles.len() < k {
        return Recharge::Nouvelle;
    }
    utiles
        .iter()
        .filter_map(|p| p.creation.map(|cr| (coeur.immediate(p.valeur, now.saturating_sub(cr)), *p)))
        .min_by_key(|(dispo, p)| (*dispo, p.valeur))
        .map(|(_, p)| Recharge::Regonfler(p.outpoint, p.valeur))
        .unwrap_or(Recharge::Attendre)
}

/// Transaction de rechargement par regonflement : la pièce du coffre (dépensée par `ownerControl`)
/// et les pièces du propriétaire donnent UNE pièce du coffre (valeur + apport), plus le rendu.
pub fn tx_regonfler(
    art: &SilAbiArtifact,
    piece: (TransactionOutpoint, u64),
    proprio: (Vec<UtxoEntry>, Vec<TransactionInput>, u64),
    montant: u64,
    owner: &Keypair,
) -> Res<(Transaction, Vec<UtxoEntry>)> {
    let (op, valeur) = piece;
    let (entrees_p, inputs_p, total_p) = proprio;
    let mut entries = vec![UtxoEntry::new(valeur, vault_spk(art), 0, false, None)];
    entries.extend(entrees_p);
    let mut inputs = vec![TransactionInput::new_with_compute_budget(op, vec![], 0, coeur::CB_OWNER)];
    inputs.extend(inputs_p);
    let fee = FEE * inputs.len() as u64;
    let rendu = total_p.checked_sub(montant + fee).ok_or_else(|| crate::langue::tr("solde du propriétaire insuffisant pour l'apport et les frais", "owner balance too low for the deposit and the fees"))?;
    let mut outputs = vec![TransactionOutput::new(valeur + montant, vault_spk(art))];
    if rendu > 0 {
        outputs.push(TransactionOutput::new(rendu, pay_to_address_script(&address(owner))));
    }
    let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, owner);
        tx.inputs[i].signature_script =
            if i == 0 { vault_sigscript(art, "ownerControl", &[s.into()])? } else { ScriptBuilder::new().add_data(&s)?.drain() };
    }
    tx.finalize();
    Ok((tx, entries))
}

/// « Ajouter des fonds ». Le rythme maximal du mandat reste celui choisi à la création (R62) :
/// on regonfle une pièce existante au lieu d'en ajouter une. L'apport devient dépensable
/// progressivement, au rythme du mandat. La courbe promise reste une borne juste : l'apport est
/// noté comme une racine à sa date, et la pièce regonflée a déjà sa propre courbe.
pub async fn recharger(owner: &Keypair, agent: &Keypair, montant: u64) -> Res<String> {
    let mut e = charger().ok_or_else(|| crate::langue::tr("aucun coffre déployé", "no vault deployed"))?;
    if lignee_de(Some(&e)).is_some() {
        return crate::coffre092::ajouter(owner, agent, montant).await;
    }
    let coeur = coeur_de(&xonly(owner), &agent_pk(agent))?;
    let art = coeur.artifact()?;
    let c = connect().await?;
    let daa = virtual_daa(&c).await?;
    let ps = pieces(&c, &art).await?;
    let (txid, quoi) = match choisir_recharge(&coeur, &ps, pieces_du_mandat(&e), daa) {
        Recharge::Nouvelle => (verser(&c, owner, &art, montant, 1).await?, "pièce recréée"),
        Recharge::Attendre => {
            liberer(&c).await?;
            return Err(crate::langue::tr("le coffre attend la confirmation d'une opération : réessayer dans quelques secondes", "the vault is waiting for an operation to be confirmed: try again in a few seconds").into());
        }
        Recharge::Regonfler(op, valeur) => {
            // Une entrée de plus que `verser` (la pièce du coffre) : `financer` prévoit ces frais.
            let proprio = financer(&c, owner, montant).await?;
            let (tx, _) = tx_regonfler(&art, (op, valeur), proprio, montant, owner)?;
            match c.submit_transaction(garde_diffusion(&tx)?, false).await {
                Ok(id) => (id.to_string(), "pièce existante regonflée, rythme inchangé"),
                Err(err) => {
                    liberer(&c).await?;
                    return Err(crate::langue::trf(format!("rechargement refusé ({err}) : un achat utilise peut-être cette pièce, réessayer"), format!("top-up refused ({err}): a purchase may be using this coin, try again")).into());
                }
            }
        }
    };
    e.apports.push(Apport { txid: txid.clone(), sompi: montant, daa });
    enregistrer(&e)?;
    println!("Coffre rechargé de {} TKAS ({quoi}) : {}", montant as f64 / 1e8, explorer(&txid));
    liberer(&c).await?;
    Ok(txid)
}

/// Chaos réseau : un paiement signé dont l'issue n'a pas été constatée (diffusion sans réponse,
/// refus d'un nœud alors qu'un autre l'a peut-être relayé, vendeur muet après la remise). Gardé
/// sur disque à côté de l'état du coffre, par demande, jusqu'à ce que son sort soit connu. Tant
/// qu'il peut encore être inscrit, une demande identique ne signe JAMAIS un paiement sur une
/// autre pièce : elle rediffuse le même (ou réutilise la même pièce, qui ne peut payer qu'une fois).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EnCours {
    /// Identité de la demande (destination et montant, ou requête x402).
    pub requete: String,
    pub txid: String,
    /// Pièce dépensée (« txid:index »).
    pub entree: String,
    /// La transaction signée (borsh, hexadécimal), pour la rediffuser telle quelle.
    pub tx: String,
}

/// Sort d'un paiement en cours, lu sur les pièces du coffre.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Sort {
    /// Une sortie de la transaction est dans le coffre : elle est inscrite (ou acceptée au
    /// mempool). Le paiement a eu lieu : ne pas payer une seconde fois.
    Inscrit,
    /// Sa pièce n'est pas dépensée : il peut encore être inscrit. Seule cette pièce peut servir.
    EnAttente,
    /// Sa pièce a été dépensée, sans que sa continuation soit visible (déjà dépensée à son tour,
    /// ou paiement concurrent, gel, regonflement) : l'issue ne se lit pas sur les pièces.
    Inconnu,
}

pub fn sort_de(e: &EnCours, pieces: &[Piece]) -> Sort {
    if pieces.iter().any(|p| p.outpoint.transaction_id.to_string() == e.txid) {
        Sort::Inscrit
    } else if pieces.iter().any(|p| cle(p) == e.entree) {
        Sort::EnAttente
    } else {
        Sort::Inconnu
    }
}

/// Fichier des paiements en cours du coffre courant.
pub fn chemin_en_cours() -> String {
    format!("{}.en-cours.json", state_path())
}

pub fn en_cours_lire(chemin: &str) -> Vec<EnCours> {
    fs::read_to_string(chemin).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Lecture stricte, avant de signer un paiement : un fichier absent veut dire « rien en cours » ; un
/// fichier présent mais illisible ou corrompu est une erreur. Sinon un paiement signé pour cette
/// demande serait oublié et un second paiement signé (fail-closed).
pub fn en_cours_lire_strict(chemin: &str) -> Res<Vec<EnCours>> {
    match fs::read_to_string(chemin) {
        Ok(t) => serde_json::from_str(&t).map_err(|_| crate::langue::tr("registre des paiements en cours illisible : aucun paiement n'est signé", "pending payments registry unreadable: no payment is signed").into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(_) => Err(crate::langue::tr("registre des paiements en cours illisible : aucun paiement n'est signé", "pending payments registry unreadable: no payment is signed").into()),
    }
}

/// Mode serveur MCP (clé d'idempotence fournie) : un paiement signé reste noté même après son
/// succès ou une issue inconnue, pour qu'une reprise avec la même clé ne signe jamais un second
/// paiement (le serveur peut s'arrêter entre le succès et son propre journal).
fn mode_demande() -> bool {
    std::env::var("PLAFOND_DEMANDE").is_ok_and(|k| !k.is_empty())
}

fn en_cours_ecrire(chemin: &str, v: &[EnCours]) -> Res<()> {
    if v.is_empty() {
        let _ = fs::remove_file(chemin);
        return Ok(());
    }
    let tmp = format!("{chemin}.tmp");
    crate::mcp::ecrire_prive(std::path::Path::new(&tmp), serde_json::to_string_pretty(v)?.as_bytes())?;
    fs::rename(&tmp, chemin)?;
    Ok(())
}

/// Note un paiement AVANT de le remettre au réseau ou au vendeur (un arrêt brutal entre les deux
/// ne doit pas le faire oublier). Une demande n'a qu'un paiement en cours ; 20 demandes au plus.
/// Paiements gardés au registre (les plus anciens sortent en premier).
pub const EN_COURS_MAX: usize = 1000;

pub fn en_cours_noter(chemin: &str, e: EnCours) -> Res<()> {
    let mut v = en_cours_lire_strict(chemin)?;
    v.retain(|x| x.requete != e.requete);
    v.push(e);
    let n = v.len();
    if n > EN_COURS_MAX {
        v.drain(..n - EN_COURS_MAX);
    }
    en_cours_ecrire(chemin, &v)
}

pub fn en_cours_oublier(chemin: &str, requete: &str) {
    let mut v = en_cours_lire(chemin);
    let n = v.len();
    v.retain(|x| x.requete != requete);
    if v.len() != n {
        let _ = en_cours_ecrire(chemin, &v);
    }
}

pub fn en_cours_de(tx: &Transaction, requete: String) -> Res<EnCours> {
    let i = tx.inputs.first().ok_or_else(|| crate::langue::tr("transaction sans entrée", "transaction without input"))?.previous_outpoint;
    Ok(EnCours { requete, txid: tx.id().to_string(), entree: format!("{}:{}", i.transaction_id, i.index), tx: hex::encode(borsh::to_vec(tx)?) })
}

/// Demande d'un paiement direct : destination et montant.
pub fn requete_payer(dest: &ScriptPublicKey, montant: u64) -> String {
    requete_payer_pour(dest, montant, std::env::var("PLAFOND_DEMANDE").ok().as_deref())
}

/// La demande, liée à la clé d'idempotence du serveur MCP quand il y en a une : une nouvelle clé ne
/// reprend jamais le paiement signé pour une autre (même destinataire, même montant).
pub fn requete_payer_pour(dest: &ScriptPublicKey, montant: u64, demande: Option<&str>) -> String {
    match demande.filter(|k| !k.is_empty()) {
        Some(k) => format!("payer:{}:{}:{}", hex::encode(dest.script()), montant, k),
        None => format!("payer:{}:{}", hex::encode(dest.script()), montant),
    }
}

/// La plus grosse pièce prête pour `spent` (confirmée, assez âgée, marge comprise).
pub fn piece_prete<'a>(coeur: &Coeur, ps: &'a [Piece], now: u64, spent: u64) -> Option<&'a Piece> {
    ps.iter().filter(|p| p.valeur > spent && p.creation.is_some_and(|cr| cr + coeur.attente(spent as i64) + MARGE <= now)).max_by_key(|p| p.valeur)
}

/// Délai (unités DAA) avant que `spent` soit payable depuis la meilleure pièce ; 0 = maintenant.
pub fn delai(coeur: &Coeur, pieces: &[Piece], now: u64, spent: u64) -> Option<u64> {
    pieces
        .iter()
        .filter(|p| p.valeur > spent)
        .filter_map(|p| p.creation.map(|cr| (cr + coeur.attente(spent as i64) + MARGE).saturating_sub(now)))
        .min()
}

/// Paiement de l'agent. Choisit la plus grosse pièce prête ; si aucune ne l'est, renvoie le délai
/// d'attente, ou attend jusqu'à `attente_max` secondes. `forcer` : démonstration du refus, la
/// transaction annonce tout l'âge réel de la pièce et le réseau tranche.
pub async fn payer(owner_pk: &[u8], agent: &Keypair, montant: u64, dest: ScriptPublicKey, forcer: bool, attente_max: u64) -> Res<String> {
    let coeur = coeur_de(owner_pk, &xonly(agent))?;
    let etat = charger();
    let lignee = lignee_de(etat.as_ref());
    let art = art_de(&coeur, etat.as_ref())?;
    let frais = frais_de_paiement(&coeur, montant);
    let spent = montant + frais;
    // Cœur v0.11 : le réseau refuserait tout autre bénéficiaire ; on le dit avant d'essayer.
    if let Some(d) = coeur.destinataire {
        if crate::sequestre::spk_hash(&dest) != d && !forcer {
            let adr = etat.as_ref().and_then(|e| e.destinataire.clone()).unwrap_or_default();
            return Err(crate::langue::trf(format!("refusé localement : ce coffre ne peut payer que son destinataire imposé ({adr})"), format!("refused locally: this vault can only pay its fixed payee ({adr})")).into());
        }
    }
    if spent as i64 > coeur.capacite && !forcer {
        return Err(crate::langue::trf(format!("refusé localement : {} TKAS (frais compris) dépasse le plafond par achat de {} TKAS", spent as f64 / 1e8, coeur.capacite as f64 / 1e8), format!("refused locally: {} TKAS (fees included) exceeds the per-purchase cap of {} TKAS", spent as f64 / 1e8, coeur.capacite as f64 / 1e8)).into());
    }
    let c = connect_silencieux().await?;
    let requete = requete_payer(&dest, montant);
    let chemin = chemin_en_cours();
    if !forcer {
        if let Some(rec) = en_cours_lire_strict(&chemin)?.into_iter().find(|r| r.requete == requete) {
            let ps = du_coffre(pieces(&c, &art).await?, lignee).0;
            let sort = sort_de(&rec, &ps);
            let r = reprendre(&c, &rec, sort).await;
            // Tant qu'il peut encore être inscrit et que le nœud ne l'a pas pris, il reste noté.
            // Mode serveur MCP : toujours noté (une issue inconnue reste en doute, jamais repayée).
            if !mode_demande() && (r.is_ok() || sort != Sort::EnAttente) {
                en_cours_oublier(&chemin, &requete);
            }
            liberer(&c).await?;
            return r;
        }
    }
    let debut = std::time::Instant::now();
    let (piece, now) = loop {
        let now = virtual_daa(&c).await?;
        // L1 : seules les pièces de la lignée sont le budget (coffre v0.7 : toutes).
        let ps = du_coffre(pieces(&c, &art).await?, lignee).0;
        if forcer {
            let p = ps.iter().filter(|p| p.creation.is_some()).max_by_key(|p| p.valeur).cloned().ok_or_else(|| crate::langue::tr("aucune pièce confirmée dans le coffre", "no confirmed coin in the vault"))?;
            break (p, now);
        }
        if let Some(p) = piece_prete(&coeur, &ps, now, spent) {
            break (p.clone(), now);
        }
        let Some(d) = delai(&coeur, &ps, now, spent) else {
            liberer(&c).await?;
            return Err(crate::langue::tr("refusé localement : aucune pièce du coffre ne couvre ce montant (coffre vide ou gelé)", "refused locally: no vault coin covers this amount (vault empty or frozen)").into());
        };
        if debut.elapsed().as_secs() + d / 10 > attente_max {
            liberer(&c).await?;
            return Err(crate::langue::trf(format!("budget pas encore disponible : prochain paiement de ce montant possible dans {} s", d / 10 + 1), format!("budget not available yet: next payment of this amount possible in {} s", d / 10 + 1)).into());
        }
        tokio::time::sleep(Duration::from_secs((d / 10 + 1).min(30))).await;
    };
    let sequence = forcer.then(|| (now.saturating_sub(piece.creation.unwrap_or(now))).min(u32::MAX as u64));
    // Agent compromis simulé : l'outil ne bride rien (capacité levée côté construction), la
    // transaction part telle quelle et c'est le script, exécuté par le réseau, qui tranche.
    // C × (R + 1) ≤ 2^63 − 1 (garde R59 de `Coeur::verifier`) : la plus grande capacité que l'outil accepte.
    let permissif = Coeur { capacite: i64::MAX / (coeur.periode.max(1) + 1), ..coeur.clone() };
    // Coffre à lignée : le VRAI script du coffre, sans contrôle local (voir `build_pay_sans_controle`).
    let tx = match (forcer, lignee) {
        (true, Some(x)) => crate::lignee::build_pay_sans_controle(&coeur, (piece.outpoint, piece.valeur), x, dest, montant, frais, agent, sequence)?,
        _ => tx_payer(if forcer { &permissif } else { &coeur }, &art, lignee, &piece, dest, montant, frais, agent, sequence)?,
    };
    let entree = UtxoEntry::new(piece.valeur, vault_spk(&art), piece.creation.unwrap_or(0), false, lignee);
    if let Some(m) = masse::masses(&tx, std::slice::from_ref(&entree)) {
        if !m.standard() && !masse::FORCER.load(std::sync::atomic::Ordering::Relaxed) {
            liberer(&c).await?;
            return Err(format!(
                "paiement non diffusable : masse de stockage {} g > {} g (KIP-9). Paiement minimal ≈ 0,02 KAS ; une pièce sous ≈ 0,08 KAS ne peut plus payer.",
                m.storage,
                masse::MAX_STANDARD_MASS
            )
            .into());
        }
    }
    // Noté avant l'envoi : si la réponse du nœud se perd, la demande suivante identique saura
    // qu'un paiement signé existe déjà (jamais pour la démonstration du refus).
    if !forcer {
        en_cours_noter(&chemin, en_cours_de(&tx, requete.clone())?)?;
    }
    let r = c.submit_transaction(garde_diffusion(&tx)?, false).await;
    liberer(&c).await?;
    match r {
        // Revue de sécurité M5 : l'identifiant annoncé est celui calculé ici, et le nœud doit répondre le même.
        Ok(id) if id != tx.id() => Err(format!("ISSUE INCONNUE à l'envoi : le nœud annonce la transaction {id}, différente de celle signée {} (gardée : relancer la même demande constatera son inscription, sans signer de second paiement)", tx.id()).into()),
        Ok(_) => {
            if !mode_demande() {
                en_cours_oublier(&chemin, &requete);
            }
            Ok(tx.id().to_string())
        }
        Err(err) if forcer => Err(crate::langue::trf(format!("REFUSÉ par le réseau : {err}"), format!("REFUSED by the network: {err}")).into()),
        // Seul un refus qui nomme CETTE transaction est un refus du réseau. Toute autre erreur (connexion
        // perdue, délai, réponse inattendue) peut suivre une diffusion réussie : issue inconnue, jamais
        // annoncée comme un refus (sinon une nouvelle demande pourrait payer une seconde fois).
        Err(err) if !refus_de(&err.to_string(), &tx.id().to_string()) => Err(format!(
            "ISSUE INCONNUE à l'envoi : {err} (transaction {} gardée : relancer la même demande la rediffusera ou constatera son inscription, sans signer de second paiement)",
            tx.id()
        )
        .into()),
        Err(err) => Err(format!(
            "REFUSÉ par le réseau : {err} (transaction {} gardée : relancer la même demande la rediffusera ou constatera son inscription, sans signer de second paiement)",
            tx.id()
        )
        .into()),
    }
}

/// Le nœud a-t-il refusé CETTE transaction ? (erreur RpcError::RejectedTransaction, qui la nomme.)
pub fn refus_de(erreur: &str, txid: &str) -> bool {
    erreur.contains(&format!("Rejected transaction {txid}"))
}

/// Une demande identique à un paiement resté sans issue connue : on n'en signe pas un autre.
async fn reprendre(c: &KaspaRpcClient, rec: &EnCours, sort: Sort) -> Res<String> {
    match sort {
        Sort::Inscrit => {
            println!("Le paiement {} de cette demande, annoncé sans succès, a bien été inscrit : pas de second paiement.", rec.txid);
            Ok(rec.txid.clone())
        }
        Sort::EnAttente => {
            let tx: Transaction = borsh::from_slice(&hex::decode(&rec.tx)?).map_err(|_| crate::langue::tr("paiement en cours illisible", "pending payment unreadable"))?;
            match c.submit_transaction(garde_diffusion(&tx)?, false).await {
                Ok(_) => Ok(rec.txid.clone()),
                Err(err) => Err(format!(
                    "EN ATTENTE : le paiement {} déjà signé pour cette demande peut encore être inscrit (sa pièce n'est pas dépensée) ; rediffusé, le nœud répond : {err}. Aucun second paiement n'est signé.",
                    rec.txid
                )
                .into()),
            }
        }
        Sort::Inconnu => Err(format!(
            "ISSUE INCONNUE : la pièce du paiement {} de cette demande a été dépensée, sans que l'on puisse lire par quoi. Vérifier {} avant de payer de nouveau (la demande suivante paiera).",
            rec.txid,
            explorer(&rec.txid)
        )
        .into()),
    }
}

/// Frais d'un paiement de l'agent. D'ordinaire `FEE` ; pour un coffre à destinataire imposé (cœur
/// v0.11), au plus le quart du montant, que le contrat exige (un petit paiement paie donc moins de
/// frais : le minimum de relais d'un paiement, ~300 000 sompi, reste sous le quart du plus petit
/// paiement standard, ~2 000 000 sompi).
pub fn frais_de_paiement(coeur: &Coeur, montant: u64) -> u64 {
    if coeur.destinataire.is_some() { FEE.min(montant / crate::coeur::RAPPORT_FRAIS) } else { FEE }
}

/// Transaction de paiement de l'agent, selon la version du coffre : avec lignée (v0.9.2, le reste
/// garde la lignée) ou sans (v0.7).
#[allow(clippy::too_many_arguments)]
pub fn tx_payer(
    coeur: &Coeur,
    art: &SilAbiArtifact,
    lignee: Option<Hash>,
    piece: &Piece,
    dest: ScriptPublicKey,
    montant: u64,
    frais: u64,
    agent: &Keypair,
    sequence: Option<u64>,
) -> Res<Transaction> {
    match lignee {
        Some(x) => crate::lignee::build_pay(coeur, (piece.outpoint, piece.valeur), x, dest, montant, frais, agent, sequence),
        None => coeur::build_pay(coeur, art, piece.outpoint, piece.valeur, dest, montant, frais, agent, sequence),
    }
}

/// Pièces rapatriées par lot : au-delà, la transaction dépasserait la masse standard (mesuré par
/// `gel_par_lots_sous_la_masse_standard`).
pub const LOT_GEL: usize = 40;

/// Pièces à rapatrier, en lots, plus grosses d'abord. Une pièce sous le plancher KIP-9 ne peut pas
/// servir à un paiement (sa sortie serait trop lourde) : elle est sans danger et n'est pas rapatriée,
/// sinon des centaines de pièces minuscules déposées par un tiers (R53) rendraient le gel impossible.
pub fn lots(pieces: &[Piece]) -> Vec<Vec<Piece>> {
    let mut utiles: Vec<Piece> = pieces.iter().filter(|p| p.creation.is_some() && p.valeur >= coeur_plancher()).cloned().collect();
    utiles.sort_by(|a, b| b.valeur.cmp(&a.valeur));
    utiles.chunks(LOT_GEL).map(|c| c.to_vec()).collect()
}

/// Transaction de gel d'un lot : ses pièces vers l'adresse de retour `dest`.
/// v0.7 : une sortie par pièce (entrée i -> sortie i, exigé par le contrat), au plus `capacite` de
/// frais par pièce. v0.6 (`coeur.retour == None`) : une seule sortie, comme avant.
pub fn tx_gel(coeur: &Coeur, art: &SilAbiArtifact, lot: &[Piece], owner: &Keypair, dest: &Address, frais: u64) -> Res<(Transaction, Vec<UtxoEntry>)> {
    let total: u64 = lot.iter().map(|p| p.valeur).sum();
    let entries: Vec<UtxoEntry> = lot.iter().map(|p| UtxoEntry::new(p.valeur, vault_spk(art), p.creation.unwrap_or(0), false, None)).collect();
    let inputs = lot.iter().map(|p| TransactionInput::new_with_compute_budget(p.outpoint, vec![], 0, coeur::CB_OWNER)).collect();
    let spk = pay_to_address_script(dest);
    let sorties = if coeur.retour.is_some() {
        // Au plus `capacite` par pièce (règle du contrat) et au plus un tiers de la pièce : une
        // sortie trop réduite alourdirait la masse de stockage (KIP-9) plus qu'elle ne paierait.
        let par_piece = frais.div_ceil(lot.len().max(1) as u64);
        lot.iter().map(|p| TransactionOutput::new(p.valeur - par_piece.min(coeur.capacite.max(0) as u64).min(p.valeur / 3), spk.clone())).collect()
    } else {
        vec![TransactionOutput::new(total.checked_sub(frais).ok_or_else(|| crate::langue::tr("lot trop petit pour les frais du gel", "batch too small for the freeze fees"))?, spk)]
    };
    let mut tx = Transaction::new(1, inputs, sorties, 0, Default::default(), 0, vec![]);
    for i in 0..tx.inputs.len() {
        let s = sign(&tx, &entries, i, owner);
        tx.inputs[i].signature_script = vault_sigscript(art, "ownerControl", &[s.into()])?;
    }
    tx.finalize();
    Ok((tx, entries))
}

/// Frais minimaux du réseau : 100 sompi par gramme de la plus grande des trois masses.
const SOMPI_PAR_GRAMME: u64 = 100;

/// Transactions de gel d'un lot, frais ajustés à la masse réelle (v0.7 : une sortie par pièce).
/// `tentative` (1, 2, …) multiplie le minimum du réseau pour passer devant un paiement en attente.
/// Si le lot dépasse la masse standard (sorties proches du plancher KIP-9), il est coupé en deux.
/// Coffre v0.6 : une seule sortie, frais forfaitaires comme avant.
pub fn gel_txs(coeur: &Coeur, art: &SilAbiArtifact, lot: &[Piece], owner: &Keypair, dest: &Address, tentative: u64) -> Res<Vec<Transaction>> {
    if lot.is_empty() {
        return Ok(vec![]);
    }
    if coeur.retour.is_none() {
        let total: u64 = lot.iter().map(|p| p.valeur).sum();
        let frais = (2 * FEE * lot.len() as u64 * tentative).min(total / 2);
        return Ok(vec![tx_gel(coeur, art, lot, owner, dest, frais)?.0]);
    }
    // Point fixe : les frais changent la masse de stockage, qui change les frais.
    let mut frais = 0u64;
    let mut essai = None;
    for _ in 0..4 {
        let (tx, entries) = tx_gel(coeur, art, lot, owner, dest, frais)?;
        let m = masse::masses(&tx, &entries).ok_or_else(|| crate::langue::tr("masse du gel incalculable", "freeze mass cannot be computed"))?;
        let besoin = m.compute.max(m.storage).max(m.transient) * SOMPI_PAR_GRAMME * (1 + tentative);
        essai = Some((tx, m));
        if besoin <= frais {
            break;
        }
        frais = besoin;
    }
    let (tx, m) = essai.expect("au moins un essai");
    if m.standard() {
        return Ok(vec![tx]);
    }
    if lot.len() == 1 {
        return Err(crate::langue::tr("pièce impossible à geler seule : masse au-delà de la limite du réseau", "coin cannot be frozen alone: mass above the network limit").into());
    }
    let (a, b) = lot.split_at(lot.len() / 2);
    let mut txs = gel_txs(coeur, art, a, owner, dest, tentative)?;
    txs.extend(gel_txs(coeur, art, b, owner, dest, tentative)?);
    Ok(txs)
}

/// Durée (unités DAA, ≈ 10 s) pendant laquelle l'adresse du coffre doit rester vide avant que le
/// gel soit annoncé terminé (R58). Les blocs parallèles peuvent être réordonnés pendant quelques
/// secondes : un paiement de l'agent placé dans un bloc concurrent peut finalement passer avant le
/// gel et laisser une continuation dans le coffre.
pub const GEL_STABLE: u64 = 100;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum EtatGel {
    /// Des pièces utilisables sont dans le coffre : il faut les rapatrier.
    ARapatrier,
    /// Rien à rapatrier pour l'instant, mais ce n'est pas encore sûr (continuation non confirmée,
    /// ou adresse vide depuis trop peu de temps).
    EnAttente,
    /// L'adresse est restée vide pendant `GEL_STABLE` : le gel est terminé.
    Stable,
}

/// Décide quand un gel est vraiment terminé, à partir des lectures successives du nœud.
#[derive(Default, Debug)]
pub struct SuiviGel {
    vide_depuis: Option<u64>,
}

impl SuiviGel {
    pub fn observer(&mut self, pieces: &[Piece], now: u64) -> EtatGel {
        if !lots(pieces).is_empty() {
            self.vide_depuis = None;
            return EtatGel::ARapatrier;
        }
        if pieces.iter().any(|p| p.creation.is_none() && p.valeur >= coeur_plancher()) {
            self.vide_depuis = None;
            return EtatGel::EnAttente;
        }
        match self.vide_depuis {
            // Première lecture vide, ou horloge qui recule (réorganisation) : le compte repart.
            None => self.vide_depuis = Some(now),
            Some(d) if now < d => self.vide_depuis = Some(now),
            Some(d) if now - d >= GEL_STABLE => return EtatGel::Stable,
            Some(_) => {}
        }
        EtatGel::EnAttente
    }
}

/// Gel prioritaire : le propriétaire rapatrie TOUTES les pièces de l'adresse (`ownerControl`).
/// Un paiement de l'agent en attente sur une pièce est remplacé (frais plus élevés) ; s'il passe
/// quand même, sa continuation est une nouvelle pièce, rapatriée au tour suivant. Le gel n'est
/// annoncé terminé qu'une fois l'adresse restée vide pendant `GEL_STABLE` (R58).
pub async fn geler(owner: &Keypair, agent: &Keypair) -> Res<String> {
    if lignee_de(charger().as_ref()).is_some() {
        return crate::coffre092::fermer(owner, agent).await;
    }
    let coeur = coeur_de(&xonly(owner), &agent_pk(agent))?;
    let art = coeur.artifact()?;
    let c = connect().await?;
    let proprio = adresse_retour(charger().as_ref(), &xonly(owner))?;
    let mut ids = vec![];
    let mut suivi = SuiviGel::default();
    let mut tentative = 0u64;
    let mut stable = false;
    let debut = std::time::Instant::now();
    while debut.elapsed().as_secs() < 600 {
        let ps = pieces(&c, &art).await?;
        let now = virtual_daa(&c).await?;
        match suivi.observer(&ps, now) {
            EtatGel::Stable => {
                stable = true;
                break;
            }
            EtatGel::EnAttente => {
                // Coffre vide dès la première lecture et rien d'envoyé : inutile d'attendre.
                if ids.is_empty() && tentative == 0 && ps.iter().all(|p| p.valeur < coeur_plancher()) {
                    stable = true;
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
                continue;
            }
            EtatGel::ARapatrier => {}
        }
        if tentative >= 8 {
            break; // huit tentatives : on rend la main, le propriétaire relance
        }
        tentative += 1;
        let txs: Vec<Transaction> =
            lots(&ps).iter().map(|lot| gel_txs(&coeur, &art, lot, owner, &proprio, tentative)).collect::<Res<Vec<_>>>()?.concat();
        for tx in &txs {
            let id = tx.id();
            let envoi = match c.submit_transaction(garde_diffusion(tx)?, false).await {
                Ok(_) => Ok(()),
                Err(err) => {
                    println!("tentative {tentative} : {err} ; remplacement du paiement en attente");
                    c.submit_transaction_replacement(garde_diffusion(tx)?).await.map(|_| ()).map_err(|e| e.to_string())
                }
            };
            if let Err(err) = envoi {
                println!("tentative {tentative} refusée : {err}");
                continue;
            }
            for _ in 0..30 {
                if c.get_utxos_by_addresses(vec![proprio.clone()]).await?.iter().any(|u| u.outpoint.transaction_id == id) {
                    let rendu: u64 = tx.outputs.iter().map(|o| o.value).sum();
                    println!("{} pièce(s) rapatriée(s) vers {proprio} : {} TKAS, {}", tx.inputs.len(), rendu as f64 / 1e8, explorer(&id.to_string()));
                    ids.push(id.to_string());
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
    let reste = lots(&pieces(&c, &art).await?).concat();
    liberer(&c).await?;
    if !reste.is_empty() {
        return Err(crate::langue::trf(format!("gel incomplet : {} pièce(s) utilisables encore dans le coffre, relancer", reste.len()), format!("incomplete freeze: {} coin(s) still usable in the vault, run again", reste.len())).into());
    }
    if !stable {
        return Err(crate::langue::tr("gel envoyé mais pas encore confirmé de façon stable : relancer pour vérifier", "freeze sent but not yet stably confirmed: run again to check").into());
    }
    if ids.is_empty() {
        // Rien à rapatrier et coffre stable : déjà gelé (par exemple par un gel précédent qui a
        // gagné une course). L'état local n'a plus rien à suivre ; le garder ferait afficher
        // l'argent rapatrié comme une perte.
        let _ = fs::remove_file(state_path());
        return Err(crate::langue::tr("coffre déjà vide", "vault already empty").into());
    }
    let _ = fs::remove_file(state_path());
    Ok(ids.join(","))
}

/// Ce que le moteur de risque et la console lisent : les pièces et l'instant, sur le nœud.
pub struct Vue {
    /// Lignée du coffre (v0.9.2) ; `None` : coffre v0.7 ou v0.6.
    pub lignee: Option<Hash>,
    /// Pièces à l'adresse du coffre qui ne portent pas sa lignée (envoyées par un tiers) : elles ne
    /// comptent ni dans le solde ni dans le budget ; seul le propriétaire peut les rapatrier.
    pub hors_lignee: Vec<Piece>,
    pub coeur: Coeur,
    pub adresse: String,
    pub pieces: Vec<Piece>,
    pub now: u64,
    pub etat: Option<EtatCoeur>,
}

impl Vue {
    pub fn solde(&self) -> u64 {
        self.pieces.iter().map(|p| p.valeur).sum()
    }
    /// Pièce non confirmée : âge 0. C'est une borne sûre, pas une approximation : elle ne peut être
    /// dépensée qu'après son inscription, et son âge ne courra qu'à partir de là.
    fn age(&self, p: &Piece) -> u64 {
        p.creation.map(|cr| self.now.saturating_sub(cr)).unwrap_or(0)
    }
    pub fn immediate(&self) -> u64 {
        self.pieces.iter().map(|p| self.coeur.immediate(p.valeur, self.age(p))).sum()
    }
    pub fn fenetre(&self, d: u64) -> u64 {
        self.pieces.iter().map(|p| self.coeur.fenetre(p.valeur, self.age(p), d)).sum()
    }
    /// Apports du propriétaire depuis la création, et perte nette depuis la création.
    pub fn apports(&self) -> u64 {
        // Un retrait partiel est de l'argent repris par le propriétaire : il se déduit des apports.
        self.etat.as_ref().map(|e| e.apports.iter().map(|a| a.sompi).sum::<u64>().saturating_sub(e.retraits.iter().map(|a| a.sompi).sum())).unwrap_or(0)
    }
    /// Paramètres publics du coffre, lignée comprise : ce qu'un vendeur reçoit pour le reconnaître.
    pub fn publics(&self) -> coeur::Publics {
        coeur::Publics { lignee: self.lignee.map(|x| x.to_string()), destinataire: self.etat.as_ref().and_then(|e| e.destinataire.clone()), ..self.coeur.publics() }
    }
    /// Le script du coffre, selon sa version.
    pub fn art(&self) -> Res<SilAbiArtifact> {
        art_de(&self.coeur, self.etat.as_ref())
    }
    /// Courbe promise à la création : perte nette maximale à l'instant `t` (spec v0.6, §1b).
    pub fn courbe(&self, t: u64) -> u64 {
        let Some(e) = &self.etat else { return 0 };
        e.apports.iter().filter(|a| a.daa <= t).map(|a| self.coeur.fenetre(a.sompi, 0, t - a.daa)).sum()
    }
}

pub async fn vue(c: &KaspaRpcClient, owner_pk: &[u8], agent_pk: &[u8]) -> Res<Vue> {
    let coeur = coeur_de(owner_pk, agent_pk)?;
    let etat = charger();
    let lignee = lignee_de(etat.as_ref());
    let art = art_de(&coeur, etat.as_ref())?;
    let (pieces, hors_lignee) = du_coffre(pieces(c, &art).await?, lignee);
    let now = virtual_daa(c).await?;
    Ok(Vue { lignee, hors_lignee, adresse: adresse(&art)?.to_string(), coeur, pieces, now, etat })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn coeur(c: i64, r: i64) -> Coeur {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        Coeur { owner: xonly(&k(1)), agent: xonly(&k(2)), capacite: c, periode: r, retour: Some(empreinte_retour(&address(&k(11)))), destinataire: None }
    }

    fn etat_a_lignee(destinataire: Option<String>) -> EtatCoeur {
        EtatCoeur { lignee: Some(hex::encode([7u8; 32])), genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION_V092.into(), retour: None, capacite: 50_000_000, periode: 36_000, agent: String::new(), cree_daa: 0, apports: vec![], vues: vec![], achats: vec![], destinataire }
    }

    /// Red team v0.10, T3 et T9. Le destinataire imposé d'un coffre fait partie de son adresse :
    /// s'il est illisible dans le fichier d'état, ou porté par un coffre sans lignée (v0.7, v0.6,
    /// dont le script ne connaît pas de destinataire), l'outil s'arrête. Il ne se replie jamais
    /// sur « coffre libre » (autre script, autre adresse, et plus de contrôle local), et n'affiche
    /// jamais « destinataire imposé » pour un script qui ne l'impose pas.
    #[test]
    fn destinataire_illisible_ou_incoherent_jamais_libre() {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let (o, a) = (xonly(&k(1)), xonly(&k(2)));
        let dest = address(&k(8));
        let empreinte = crate::sequestre::spk_hash(&pay_to_address_script(&dest));
        // Témoins : un état sain, avec et sans destinataire.
        assert_eq!(coeur_selon(Some(&etat_a_lignee(Some(dest.to_string()))), &o, &a).unwrap().destinataire, Some(empreinte));
        assert_eq!(coeur_selon(Some(&etat_a_lignee(None)), &o, &a).unwrap().destinataire, None);
        assert_eq!(coeur_selon(None, &o, &a).unwrap().destinataire, None);
        // Illisible, d'un autre réseau, ou pas sous sa forme exacte : erreur, jamais « libre ».
        let mainnet = Address::new(Prefix::Mainnet, Version::PubKey, &xonly(&k(8))).to_string();
        for mauvais in [String::new(), "   ".into(), "kaspatest:pasuneadresse".into(), mainnet, format!(" {dest}"), format!("{dest}\n"), dest.to_string().to_uppercase()] {
            let r = coeur_selon(Some(&etat_a_lignee(Some(mauvais.clone()))), &o, &a);
            assert!(r.is_err(), "destinataire « {mauvais} » dans le fichier d'état : lu comme {:?}", r.map(|c| c.destinataire));
        }
        // Un coffre sans lignée n'a pas de destinataire imposé : son script paie qui l'agent veut.
        for version in [VERSION, VERSION_V06] {
            let e = EtatCoeur { version: version.into(), lignee: None, ..etat_a_lignee(Some(dest.to_string())) };
            assert!(coeur_selon(Some(&e), &o, &a).is_err(), "destinataire annoncé sur un coffre {version} : le script ne l'impose pas");
        }
        assert!(coeur_selon(Some(&EtatCoeur { lignee: None, ..etat_a_lignee(Some(dest.to_string())) }), &o, &a).is_err(), "destinataire sans lignée");
    }

    /// Red team v0.10, T10. Un destinataire imposé tenu par la clé de l'agent ne protège de rien :
    /// qui vole cette clé se paie lui-même, et la fiche annoncerait pourtant « destinataire imposé ».
    /// L'outil refuse d'en créer un, sous les trois formes d'adresse de cette clé (Schnorr, ECDSA
    /// paire et impaire), comme il refuse l'adresse de retour. Les autres adresses restent permises.
    #[test]
    fn destinataire_tenu_par_l_agent_refuse_a_la_creation() {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let (agent, retour) = (xonly(&k(2)), address(&k(11)));
        let ecdsa = |parite: u8| Address::new(Prefix::Testnet, Version::PubKeyECDSA, &[&[parite][..], &agent[..]].concat());
        assert!(controler_destinataire(&address(&k(8)), &retour, &agent).is_ok(), "un fournisseur");
        assert!(controler_destinataire(&address(&k(1)), &retour, &agent).is_ok(), "l'adresse du propriétaire, si ce n'est pas l'adresse de retour");
        assert!(controler_destinataire(&Address::new(Prefix::Testnet, Version::ScriptHash, &[9u8; 32]), &retour, &agent).is_ok(), "une adresse script");
        assert!(controler_destinataire(&retour, &retour, &agent).is_err(), "l'adresse de retour");
        assert!(controler_destinataire(&address(&k(2)), &retour, &agent).is_err(), "l'adresse de l'agent");
        assert!(controler_destinataire(&ecdsa(2), &retour, &agent).is_err() && controler_destinataire(&ecdsa(3), &retour, &agent).is_err(), "la clé de l'agent sous forme ECDSA");
        assert_eq!(destinataire_sans_effet(&address(&k(2)), &agent, None), Some("une adresse de la clé de l'agent"));
        assert_eq!(destinataire_sans_effet(&retour, &agent, Some(&empreinte_retour(&retour))), Some("l'adresse de retour du coffre"));
        assert_eq!(destinataire_sans_effet(&address(&k(8)), &agent, Some(&empreinte_retour(&retour))), None);
    }

    /// Red team v0.10, T4. PLAFOND_COEUR=v0.7 (essais de comparaison) et un destinataire imposé :
    /// le cœur v0.7 ne sait pas l'imposer. Créer quand même le coffre donnerait un coffre LIBRE à
    /// qui en a demandé un bridé : refusé.
    #[test]
    fn destinataire_demande_jamais_ignore_a_la_creation() {
        assert!(version_a_creer(Some("v0.7"), Some("kaspatest:x")).is_err(), "cœur v0.7 et destinataire imposé : refusé");
        assert_eq!(version_a_creer(Some("v0.7"), None).unwrap(), VERSION);
        assert_eq!(version_a_creer(None, Some("kaspatest:x")).unwrap(), VERSION_V011);
        assert_eq!(version_a_creer(None, None).unwrap(), VERSION_V092);
        assert_eq!(version_a_creer(Some("autre"), None).unwrap(), VERSION_V092);
    }

    /// Red team v0.10, T6. `deployer` : un argument en trop n'est jamais ignoré. Oublier le drapeau
    /// (`deployer <retour> <destinataire>`) créerait un coffre libre sans le dire.
    #[test]
    fn deployer_refuse_les_arguments_en_trop() {
        let a = |v: &[&str]| args_deployer(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&[]).unwrap(), (None, None));
        assert_eq!(a(&["kaspatest:r"]).unwrap(), (Some("kaspatest:r".into()), None));
        assert_eq!(a(&["kaspatest:r", "--destinataire", "kaspatest:d"]).unwrap(), (Some("kaspatest:r".into()), Some("kaspatest:d".into())));
        assert_eq!(a(&["--destinataire", "kaspatest:d", "kaspatest:r"]).unwrap(), (Some("kaspatest:r".into()), Some("kaspatest:d".into())));
        assert_eq!(a(&["--destinataire", "kaspatest:d"]).unwrap(), (None, Some("kaspatest:d".into())));
        assert!(a(&["--destinataire"]).is_err(), "drapeau sans adresse");
        assert!(a(&["kaspatest:r", "kaspatest:d"]).is_err(), "drapeau oublié : la seconde adresse n'est pas ignorée");
        assert!(a(&["--destinataire", "kaspatest:d", "--destinataire", "kaspatest:e"]).is_err(), "deux destinataires");
        assert!(a(&["--destinataire", "--autre"]).is_err() && a(&["--destinatair", "kaspatest:d"]).is_err() && a(&["kaspatest:r", "--vers"]).is_err(), "drapeau inconnu ou pris pour une adresse");
    }

    #[test]
    fn delai_avant_paiement() {
        let c = coeur(50_000_000, 288_000);
        let op = TransactionOutpoint::new(TransactionId::from_bytes([1; 32]), 0);
        let ps = vec![
            Piece { lignee: None, outpoint: op, valeur: 1_000_000_000, creation: Some(1_000) },
            Piece { lignee: None, outpoint: op, valeur: 10_000, creation: Some(0) }, // trop petite
            Piece { lignee: None, outpoint: op, valeur: 1_000_000_000, creation: None }, // non confirmée
        ];
        let spent = 5_000_000;
        let attente = c.attente(spent as i64);
        assert_eq!(delai(&c, &ps, 1_000, spent), Some(attente + MARGE));
        assert_eq!(delai(&c, &ps, 1_000 + attente + MARGE, spent), Some(0));
        assert_eq!(delai(&c, &ps[1..], 5_000_000, spent), None, "aucune pièce utilisable");
    }

    /// R53 : un tiers dépose des centaines de pièces minuscules. Le gel les ignore (elles ne peuvent
    /// pas payer) et rapatrie les vraies pièces par lots, chacun sous la masse standard.
    #[test]
    fn gel_par_lots_sous_la_masse_standard() {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let c = coeur(50_000_000, 288_000);
        let art = c.artifact().unwrap();
        let dest = address(&k(11));
        let p = |i: u32, v: u64| Piece { lignee: None, outpoint: TransactionOutpoint::new(TransactionId::from_bytes([7; 32]), i), valeur: v, creation: Some(1) };
        let mut ps: Vec<Piece> = (0..500).map(|i| p(i, 5_000)).collect(); // poussière
        ps.extend((500..600).map(|i| p(i, coeur_plancher()))); // 100 pièces juste au plancher
        ps.push(p(600, 3_000_000_000));
        let l = lots(&ps);
        assert_eq!(l.iter().map(|x| x.len()).sum::<usize>(), 101, "la poussière est ignorée");
        assert_eq!(l[0][0].valeur, 3_000_000_000, "plus grosses pièces d'abord");
        let entrees = |tx: &Transaction| -> Vec<UtxoEntry> {
            tx.inputs.iter().map(|i| UtxoEntry::new(ps.iter().find(|p| p.outpoint == i.previous_outpoint).unwrap().valeur, vault_spk(&art), 1, false, None)).collect()
        };
        // Toutes les tentatives d'escalade (R58) restent diffusables, quitte à couper le lot.
        for tentative in 1..=8u64 {
            for lot in &l {
                for tx in gel_txs(&c, &art, lot, &k(1), &dest, tentative).unwrap() {
                    let m = masse::masses(&tx, &entrees(&tx)).unwrap();
                    if tentative == 1 {
                        eprintln!("lot de {} pièces : calcul {} g, stockage {} g", tx.inputs.len(), m.compute, m.storage);
                    }
                    assert!(m.standard(), "tentative {tentative} : lot de {} pièces non diffusable", tx.inputs.len());
                    assert_eq!(tx.inputs.len(), tx.outputs.len(), "une sortie par pièce");
                    assert!(tx.outputs.iter().all(|o| o.script_public_key == pay_to_address_script(&dest)), "tout va à l'adresse de retour");
                }
            }
        }
    }

    #[test]
    fn achats_reconnus_sans_lignee() {
        let op = |t: u8, i: u32| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), i);
        let depot = TransactionId::from_bytes([1; 32]).to_string();
        let mut e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }, Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }], vues: vec![], achats: vec![], destinataire: None };
        let p = |t: u8, i: u32, v: u64| Piece { lignee: None, outpoint: op(t, i), valeur: v, creation: Some(1) };
        assert!(suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10));
        assert!(e.achats.is_empty(), "première lecture : aucun achat");
        assert!(!suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 11), "rien n'a changé");
        // L'agent dépense 300 (frais compris) depuis la pièce 1:1 ; continuation 2:1 de 700.
        assert!(suivre(&mut e, &[p(1, 0, 1_000), p(2, 1, 700)], 20));
        assert_eq!(e.achats.iter().map(|a| (a.txid.clone(), a.sompi, a.daa)).collect::<Vec<_>>(), vec![(TransactionId::from_bytes([2; 32]).to_string(), 300, 20)]);
        // Le propriétaire recharge (txid déclaré comme apport) : pas un achat.
        e.apports.push(Apport { txid: TransactionId::from_bytes([3; 32]).to_string(), sompi: 500, daa: 30 });
        suivre(&mut e, &[p(1, 0, 1_000), p(2, 1, 700), p(3, 0, 500)], 30);
        assert_eq!(e.achats.len(), 1);
    }

    /// R57 : l'outil note la date d'un apport AVANT de l'envoyer (score virtuel lu sur le nœud).
    /// Le bloc qui inscrit la pièce peut porter un score un peu plus petit (mineur en retard de
    /// quelques blocs sur notre nœud, ou réorganisation). L'âge de la pièce court alors depuis
    /// plus tôt que la courbe affichée : l'agent peut dépenser quelques sompi de plus que la
    /// « courbe promise ». La courbe doit partir de la date d'inscription réelle, lue sur le nœud.
    #[test]
    fn r57_courbe_recalee_sur_l_inscription_reelle() {
        let c = coeur(200_000_000, 864_000);
        let depot = TransactionId::from_bytes([1; 32]);
        let (note, inscrit) = (1_000u64, 997u64); // noté par l'outil ; réellement inscrit
        let mut e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: String::new(), cree_daa: note,
            apports: vec![Apport { txid: depot.to_string(), sompi: 1_000_000_000, daa: note }], vues: vec![], achats: vec![], destinataire: None };
        let pieces = vec![Piece { lignee: None, outpoint: TransactionOutpoint::new(depot, 0), valeur: 1_000_000_000, creation: Some(inscrit) }];
        // L'agent paie 0,5 TKAS dès que le réseau le permet : à inscription + attente.
        let spent = 50_000_000u64;
        let x = inscrit + c.attente(spent as i64);
        assert!(c.immediate(1_000_000_000, x - inscrit) >= spent, "le réseau accepte ce paiement à l'instant x");
        assert!(suivre(&mut e, &pieces, inscrit + 10), "la première lecture recale l'apport");
        assert_eq!((e.apports[0].daa, e.cree_daa), (inscrit, inscrit));
        let v = Vue { lignee: None, hors_lignee: vec![], coeur: c, adresse: String::new(), pieces, now: x, etat: Some(e.clone()) };
        assert!(v.courbe(x) >= spent, "courbe promise {} < perte possible {spent}", v.courbe(x));
        // Jamais dans l'autre sens : une inscription plus tardive que la note ne resserre pas la courbe.
        let tard = vec![Piece { lignee: None, outpoint: TransactionOutpoint::new(depot, 0), valeur: 1_000_000_000, creation: Some(2_000) }];
        suivre(&mut e, &tard, 2_010);
        assert_eq!(e.apports[0].daa, inscrit);
    }

    /// R58 : le gel ne doit être annoncé « terminé » qu'une fois stable. Les blocs parallèles du
    /// réseau peuvent être réordonnés pendant quelques secondes : un paiement de l'agent sur la
    /// même pièce, placé dans un bloc concurrent, peut finalement passer AVANT le gel et l'annuler.
    /// Sa continuation reste alors dans le coffre. L'ancienne règle (terminé dès que l'adresse
    /// paraît vide, fichier local supprimé) déclarait le coffre gelé alors qu'il ne l'était pas.
    #[test]
    fn r58_gel_confirme_seulement_s_il_est_stable() {
        let op = |t: u8| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), 1);
        let grosse = Piece { lignee: None, outpoint: op(1), valeur: 1_000_000_000, creation: Some(500) };
        let mut suivi = SuiviGel::default();
        assert_eq!(suivi.observer(std::slice::from_ref(&grosse), 1_000), EtatGel::ARapatrier);
        // Le gel est inscrit (vu du nœud) : l'adresse paraît vide. Pas encore terminé.
        assert_eq!(suivi.observer(&[], 1_003), EtatGel::EnAttente, "l'ancienne règle disait « terminé » ici");
        assert_eq!(suivi.observer(&[], 1_003 + GEL_STABLE - 1), EtatGel::EnAttente);
        // Réordonnancement : le paiement de l'agent l'emporte, sa continuation apparaît.
        let continuation = Piece { lignee: None, outpoint: op(2), valeur: 950_000_000, creation: Some(1_002) };
        assert_eq!(suivi.observer(std::slice::from_ref(&continuation), 1_010), EtatGel::ARapatrier, "le gel reprend");
        // Nouveau gel inscrit ; il faut de nouveau toute la durée de stabilité, à partir de là.
        assert_eq!(suivi.observer(&[], 1_020), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 1_020 + GEL_STABLE - 1), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 1_020 + GEL_STABLE), EtatGel::Stable);

        // Une continuation pas encore confirmée fait attendre, et remet le compteur à zéro.
        let mut suivi = SuiviGel::default();
        let en_vol = Piece { lignee: None, outpoint: op(3), valeur: 950_000_000, creation: None };
        assert_eq!(suivi.observer(&[], 2_000), EtatGel::EnAttente);
        assert_eq!(suivi.observer(std::slice::from_ref(&en_vol), 2_050), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 2_000 + GEL_STABLE), EtatGel::EnAttente, "le compteur est reparti de zéro");
        // L'horloge recule (réorganisation) : le compteur repart aussi.
        let mut suivi = SuiviGel::default();
        assert_eq!(suivi.observer(&[], 3_000), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 2_990), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 2_990 + GEL_STABLE - 1), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 2_990 + GEL_STABLE), EtatGel::Stable);
        // La poussière sous le plancher (R53) n'empêche pas de conclure.
        let poussiere = Piece { lignee: None, outpoint: op(4), valeur: 5_000, creation: Some(1) };
        let mut suivi = SuiviGel::default();
        assert_eq!(suivi.observer(std::slice::from_ref(&poussiere), 10), EtatGel::EnAttente);
        assert_eq!(suivi.observer(std::slice::from_ref(&poussiere), 10 + GEL_STABLE), EtatGel::Stable);
    }

    /// Cible 7 : `suivre` face aux dépôts de tiers et aux continuations simultanées. L'affichage
    /// des achats est une aide, pas une mesure de sécurité : il peut être brouillé par quelqu'un
    /// qui dépose de l'argent dans le coffre au même moment (à ses frais, sompi pour sompi), mais
    /// jamais dans un sens qui cache une perte nette. Comportement constaté, figé ici.
    #[test]
    fn suivre_face_aux_depots_de_tiers() {
        let op = |t: u8, i: u32| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), i);
        let depot = TransactionId::from_bytes([1; 32]).to_string();
        let neuf = || EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }, Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }], vues: vec![], achats: vec![], destinataire: None };
        let p = |t: u8, i: u32, v: u64| Piece { lignee: None, outpoint: op(t, i), valeur: v, creation: Some(1) };
        let total = |e: &EtatCoeur| e.achats.iter().map(|a| a.sompi).sum::<u64>();
        let perte_nette = |e: &EtatCoeur, ps: &[Piece]| e.apports.iter().map(|a| a.sompi).sum::<u64>().saturating_sub(ps.iter().map(|p| p.valeur).sum());

        // (a) Dépôt d'un tiers seul : pas un achat.
        let mut e = neuf();
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000), p(9, 0, 5)], 20);
        assert!(e.achats.is_empty());

        // (b) Deux paiements entre deux lectures (une continuation par pièce) : un seul achat
        // affiché, du bon total.
        let mut e = neuf();
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        let apres = [p(2, 1, 700), p(3, 1, 900)];
        suivre(&mut e, &apres, 20);
        assert_eq!((e.achats.len(), total(&e)), (1, 400));
        assert_eq!(total(&e), perte_nette(&e, &apres));

        // (c) Paiement de 300 et, au même moment, dépôt de 5 par un tiers : l'achat affiché vaut
        // 295 (la perte NETTE, exacte) et peut porter l'identifiant du dépôt au lieu du paiement.
        let mut e = neuf();
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        let apres = [p(1, 0, 1_000), p(2, 1, 700), p(9, 0, 5)];
        suivre(&mut e, &apres, 20);
        assert_eq!((e.achats.len(), total(&e)), (1, 295));
        assert_eq!(total(&e), perte_nette(&e, &apres));
        assert_eq!(e.achats[0].txid, TransactionId::from_bytes([9; 32]).to_string(), "identifiant brouillé (limite connue)");

        // (d) Paiement de 300 masqué par un dépôt simultané de 300 ou plus : aucun achat affiché,
        // mais la perte nette du propriétaire est bien nulle (le tiers a payé à sa place).
        let mut e = neuf();
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        let apres = [p(1, 0, 1_000), p(2, 1, 700), p(9, 0, 300)];
        suivre(&mut e, &apres, 20);
        assert!(e.achats.is_empty());
        assert_eq!(perte_nette(&e, &apres), 0);

        // (f) W11 : une pièce remplacée par une pièce de même valeur (âge remis à zéro, frais payés
        // par une autre pièce), par une transaction inconnue de l'outil : signalée, pas un achat.
        let mut e = neuf();
        e.capacite = 100;
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        suivre(&mut e, &[p(1, 0, 1_000), p(7, 0, 1_000)], 20);
        assert!(e.achats.is_empty());
        assert_eq!(e.ages_remis, vec![TransactionId::from_bytes([7; 32]).to_string()]);
        // Même chose avec un dépôt symbolique (moins que la capacité) : signalée aussi.
        suivre(&mut e, &[p(1, 0, 1_000), p(8, 0, 1_099)], 30);
        assert_eq!(e.ages_remis.len(), 2);
        // Un vrai rechargement hors outil (au moins la capacité), un paiement, une reprise connue
        // ou un versement connu : pas d'alerte.
        suivre(&mut e, &[p(1, 0, 1_000), p(9, 0, 1_199)], 40);
        suivre(&mut e, &[p(1, 0, 1_000), p(10, 1, 1_150)], 50);
        e.versements.push(TransactionId::from_bytes([11; 32]).to_string());
        suivre(&mut e, &[p(1, 0, 1_000), p(11, 0, 1_150)], 60);
        e.retraits.push(Apport { txid: TransactionId::from_bytes([12; 32]).to_string(), sompi: 0, daa: 0 });
        suivre(&mut e, &[p(1, 0, 1_000), p(12, 0, 1_150)], 70);
        assert_eq!(e.ages_remis.len(), 2, "{:?}", e.ages_remis);

        // (e) Dans tous les cas, ce qui compte pour la sécurité ne dépend pas de `suivre` : la
        // perte nette affichée (apports − solde) et l'exposition viennent des pièces lues sur le nœud.
    }

    /// R62 (corrigée) : « Ajouter des fonds » créait une pièce de plus, et chaque pièce a son propre
    /// rythme : après n rechargements, un agent compromis pouvait sortir (k + n)·(C + C·P/R) par
    /// période, plus que le budget affiché dans les règles du mandat. Désormais le rechargement
    /// regonfle la pièce la plus jeune : le nombre de pièces, donc le maximum par période, ne change
    /// pas. Voir spec/red-team/rapport-2026-11-26.md.
    #[test]
    fn r62_budget_par_periode_tenu_apres_rechargement() {
        // 4 TKAS par heure, 0,5 au plus par achat : 4 pièces de 1 TKAS.
        let r = crate::Regles::calculer_k(400_000_000, 36_000, 50_000_000, Some(4)).unwrap();
        let c = coeur(r.capacite, r.recharge_daa);
        let op = |i: u32| TransactionOutpoint::new(TransactionId::from_bytes([1; 32]), i);
        let now = 10 * r.periode_daa as u64;
        // Pièces d'âges différents ; la 2 a payé récemment (continuation jeune).
        let mut pieces: Vec<Piece> =
            decouper(r.depot, r.pieces).iter().enumerate().map(|(i, v)| Piece { lignee: None, outpoint: op(i as u32), valeur: *v, creation: Some(0) }).collect();
        pieces[2] = Piece { lignee: None, outpoint: op(9), valeur: 60_000_000, creation: Some(now - 100) };
        let vue = |pieces: Vec<Piece>| Vue { lignee: None, hors_lignee: vec![], coeur: c.clone(), adresse: String::new(), pieces, now, etat: None };
        assert!(vue(pieces.clone()).fenetre(r.periode_daa as u64) <= r.budget as u64, "avant rechargement : le budget tient");

        // Le propriétaire ajoute 4 TKAS : la pièce la plus jeune est regonflée, pas de cinquième pièce.
        let choix = choisir_recharge(&c, &pieces, r.pieces as usize, now);
        assert_eq!(choix, Recharge::Regonfler(op(9), 60_000_000), "la plus jeune est regonflée");
        let Recharge::Regonfler(o, v) = choix else { unreachable!() };
        let mut apres: Vec<Piece> = pieces.iter().filter(|p| p.outpoint != o).cloned().collect();
        apres.push(Piece { lignee: None, outpoint: op(20), valeur: v + 400_000_000, creation: Some(now) });
        assert_eq!(apres.len(), r.pieces as usize);
        // Le maximum sur une période, mesuré à toute date après le rechargement, reste sous le budget.
        for d in [0, 1, 10_000, r.periode_daa as u64, 5 * r.periode_daa as u64] {
            let v = Vue { lignee: None, hors_lignee: vec![], coeur: c.clone(), adresse: String::new(), pieces: apres.clone(), now: now + d, etat: None };
            let pire = v.fenetre(r.periode_daa as u64);
            assert!(pire <= r.budget as u64, "{d} après : {pire} sompi possibles sur une période, budget {}", r.budget);
        }
        // Recharger encore et encore ne change rien au nombre de pièces.
        let mut ps = apres;
        for n in 0..5u32 {
            let Recharge::Regonfler(o, v) = choisir_recharge(&c, &ps, r.pieces as usize, now + 1 + n as u64) else { panic!("regonfler attendu") };
            ps.retain(|p| p.outpoint != o);
            ps.push(Piece { lignee: None, outpoint: op(30 + n), valeur: v + 100_000_000, creation: Some(now + 1 + n as u64) });
            assert_eq!(ps.len(), r.pieces as usize);
        }
    }

    /// Coffre vidé par les achats (pièces sous le plancher) : le rechargement recrée une pièce,
    /// jusqu'au nombre d'origine seulement. Pièce en attente de confirmation : on attend.
    #[test]
    fn r62_recharge_recree_seulement_les_pieces_manquantes() {
        let c = coeur(50_000_000, 36_000);
        let op = |i: u32| TransactionOutpoint::new(TransactionId::from_bytes([2; 32]), i);
        let p = |i: u32, v: u64, cr: Option<u64>| Piece { lignee: None, outpoint: op(i), valeur: v, creation: cr };
        let poussiere = p(0, 5_000, Some(1));
        assert_eq!(choisir_recharge(&c, &[poussiere.clone()], 4, 100), Recharge::Nouvelle);
        assert_eq!(choisir_recharge(&c, &[], 1, 100), Recharge::Nouvelle);
        let pleines: Vec<Piece> = (1..=4).map(|i| p(i, 100_000_000, Some(i as u64))).collect();
        assert!(matches!(choisir_recharge(&c, &pleines, 4, 100), Recharge::Regonfler(..)));
        let en_vol: Vec<Piece> = (1..=4).map(|i| p(i, 100_000_000, None)).collect();
        assert_eq!(choisir_recharge(&c, &en_vol, 4, 100), Recharge::Attendre);
        // Un tiers qui dépose une grosse pièce n'ouvre pas de place pour une pièce de plus.
        let mut avec_tiers = pleines.clone();
        avec_tiers.push(p(9, 900_000_000, Some(50)));
        assert!(matches!(choisir_recharge(&c, &avec_tiers, 4, 100), Recharge::Regonfler(..)));
    }

    /// La transaction de regonflement est acceptée par le vrai moteur de script (entrée 0 :
    /// `ownerControl`), reste sous la masse standard, et ne crée qu'une pièce du coffre.
    #[test]
    fn r62_regonflement_accepte_par_le_script_et_diffusable() {
        use kaspa_consensus_core::hashing::sighash::SigHashReusedValuesUnsync;
        use kaspa_consensus_core::tx::{PopulatedTransaction, VerifiableTransaction};
        use kaspa_txscript::caches::Cache;
        use kaspa_txscript::covenants::CovenantsContext;
        use kaspa_txscript::{EngineCtx, EngineFlags, TxScriptEngine};
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let c = coeur(50_000_000, 36_000);
        let art = c.artifact().unwrap();
        let owner = k(1);
        let piece = (TransactionOutpoint::new(TransactionId::from_bytes([4; 32]), 1), 60_000_000u64);
        let e_p = UtxoEntry::new(1_000_000_000, pay_to_address_script(&address(&owner)), 1, false, None);
        let i_p = TransactionInput::new_with_compute_budget(TransactionOutpoint::new(TransactionId::from_bytes([5; 32]), 0), vec![], 0, CB_P2PK);
        let montant = 400_000_000;
        let (tx, entries) = tx_regonfler(&art, piece, (vec![e_p], vec![i_p], 1_000_000_000), montant, &owner).unwrap();
        assert_eq!(tx.outputs.iter().filter(|o| o.script_public_key == vault_spk(&art)).count(), 1, "une seule pièce du coffre");
        assert_eq!(tx.outputs[0].value, piece.1 + montant);
        assert!(masse::masses(&tx, &entries).unwrap().standard());
        let verifier = |tx: &Transaction| -> bool {
            let populated = PopulatedTransaction::new(tx, entries.clone());
            let cov = CovenantsContext::from_tx(&populated).unwrap();
            let cache = Cache::new(10);
            let reused = SigHashReusedValuesUnsync::new();
            (0..tx.inputs.len()).all(|i| {
                let input = populated.inputs()[i].clone();
                let mut vm = TxScriptEngine::from_transaction_input(
                    &populated,
                    &input,
                    i,
                    populated.utxo(i).unwrap(),
                    EngineCtx::new(&cache).with_reused(&reused).with_covenants_ctx(&cov),
                    EngineFlags::default(),
                );
                vm.execute().is_ok()
            })
        };
        assert!(verifier(&tx), "regonflement refusé par le script");
        // Signée par l'agent au lieu du propriétaire : refusée.
        let (faux, _) = tx_regonfler(&art, piece, (entries[1..].to_vec(), tx.inputs[1..].iter().map(|i| TransactionInput::new_with_compute_budget(i.previous_outpoint, vec![], 0, CB_P2PK)).collect(), 1_000_000_000), montant, &k(2)).unwrap();
        assert!(!verifier(&faux), "seul le propriétaire peut regonfler");
    }

    /// `suivre` : un regonflement n'est pas un achat (la pièce regonflée disparaît, sa valeur
    /// revient dans la pièce de l'apport).
    #[test]
    fn r62_regonflement_n_est_pas_un_achat() {
        let op = |t: u8, i: u32| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), i);
        let depot = TransactionId::from_bytes([1; 32]).to_string();
        let mut e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }, Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }], vues: vec![], achats: vec![], destinataire: None };
        assert_eq!(pieces_du_mandat(&e), 2);
        let p = |t: u8, i: u32, v: u64| Piece { lignee: None, outpoint: op(t, i), valeur: v, creation: Some(1) };
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        // Regonflement de 1:1 avec 500 : nouvelle pièce 3:0 de 1 500.
        e.apports.push(Apport { txid: TransactionId::from_bytes([3; 32]).to_string(), sompi: 500, daa: 20 });
        assert_eq!(pieces_du_mandat(&e), 2, "un apport ne change pas le nombre de pièces du mandat");
        suivre(&mut e, &[p(1, 0, 1_000), p(3, 0, 1_500)], 20);
        assert!(e.achats.is_empty(), "un regonflement n'est pas un achat : {:?}", e.achats);
        // Un vrai achat juste après est toujours reconnu.
        suivre(&mut e, &[p(1, 0, 1_000), p(4, 1, 1_200)], 30);
        assert_eq!(e.achats.iter().map(|a| a.sompi).sum::<u64>(), 300);
        // Regonflement et achat entre deux lectures : seul l'achat compte.
        e.apports.push(Apport { txid: TransactionId::from_bytes([5; 32]).to_string(), sompi: 200, daa: 40 });
        suivre(&mut e, &[p(6, 1, 900), p(5, 0, 1_400)], 40);
        assert_eq!(e.achats.iter().map(|a| a.sompi).sum::<u64>(), 400, "achat de 100 sur 1:0, regonflement ignoré");
    }

    /// `suivre` : une reprise du propriétaire (retrait partiel vers l'adresse de retour) n'est pas
    /// un achat de l'agent (essai testnet du 28 nov. 2026 : elle apparaissait dans « Derniers achats »).
    /// Un achat entre les deux mêmes lectures reste compté, jamais caché.
    #[test]
    fn reprise_n_est_pas_un_achat() {
        let op = |t: u8, i: u32| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), i);
        let depot = TransactionId::from_bytes([1; 32]).to_string();
        let mut e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }, Apport { txid: depot.clone(), sompi: 1_000, daa: 0 }], vues: vec![], achats: vec![], destinataire: None };
        let p = |t: u8, i: u32, v: u64| Piece { lignee: None, outpoint: op(t, i), valeur: v, creation: Some(1) };
        suivre(&mut e, &[p(1, 0, 1_000), p(1, 1, 1_000)], 10);
        // Reprise de 300 sur 1:1 (frais 5) : continuation 2:0 de 695.
        e.retraits.push(Apport { txid: TransactionId::from_bytes([2; 32]).to_string(), sompi: 300, daa: 20 });
        suivre(&mut e, &[p(1, 0, 1_000), p(2, 0, 695)], 20);
        assert!(e.achats.is_empty(), "une reprise n'est pas un achat : {:?}", e.achats);
        // Reprise de 100 (3:0) et achat de 200 (4:0) entre deux lectures : l'achat reste visible.
        e.retraits.push(Apport { txid: TransactionId::from_bytes([3; 32]).to_string(), sompi: 100, daa: 30 });
        suivre(&mut e, &[p(3, 0, 595), p(4, 0, 800)], 30);
        assert_eq!(e.achats.len(), 1);
        assert_eq!(e.achats[0].txid, TransactionId::from_bytes([4; 32]).to_string());
        assert!(e.achats[0].sompi >= 200, "l'achat n'est jamais minoré : {:?}", e.achats);
    }

    /// La courbe promise (somme des apports) reste une borne de la perte possible après un
    /// regonflement : la pièce regonflée garde sa courbe, l'apport commence la sienne à sa date.
    #[test]
    fn r62_courbe_promise_tenue_apres_regonflement() {
        let c = coeur(50_000_000, 36_000);
        let op = |t: u8| TransactionOutpoint::new(TransactionId::from_bytes([t; 32]), 0);
        let etat = |apports: Vec<Apport>| EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: String::new(), cree_daa: 0, apports, vues: vec![], achats: vec![], destinataire: None };
        let v0 = 200_000_000u64;
        let mut apports = vec![Apport { txid: String::new(), sompi: v0, daa: 0 }];
        // L'agent dépense au maximum jusqu'à t_r, puis la pièce est regonflée de m.
        let t_r = 100_000u64;
        let perdu_avant = c.fenetre(v0, 0, t_r);
        let m = 300_000_000u64;
        apports.push(Apport { txid: String::new(), sompi: m, daa: t_r });
        let v = Vue { lignee: None, hors_lignee: vec![], coeur: c.clone(), adresse: String::new(), pieces: vec![Piece { lignee: None, outpoint: op(1), valeur: v0 - perdu_avant + m, creation: Some(t_r) }], now: t_r, etat: Some(etat(apports)) };
        for d in [0u64, 1, 1_000, 36_000, 500_000, 10_000_000] {
            let possible = perdu_avant + c.fenetre(v0 - perdu_avant + m, 0, d);
            assert!(v.courbe(t_r + d) >= possible, "courbe {} < perte possible {possible} à {d}", v.courbe(t_r + d));
        }
    }

    /// Adresse de retour saisie : une adresse du réseau de test valide ; sinon refus clair.
    #[test]
    fn retour_adresse_saisie_validee() {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let bonne = address(&k(11)).to_string();
        assert_eq!(valider_retour(&format!("  {bonne} ")).unwrap().to_string(), bonne, "espaces tolérés");
        assert!(valider_retour("kaspatest:pas-une-adresse").is_err());
        assert!(valider_retour("").is_err());
        let principale = Address::new(Prefix::Mainnet, Version::PubKey, &xonly(&k(11))).to_string();
        assert!(valider_retour(&principale).is_err(), "adresse du réseau principal refusée sur le testnet");
        // Par défaut (rien d'enregistré) : l'adresse du propriétaire.
        assert_eq!(adresse_retour(None, &xonly(&k(1))).unwrap(), address(&k(1)));
    }

    /// Plusieurs pièces : k achats d'affilée, et la courbe promise est celle du budget total.
    #[test]
    fn plusieurs_pieces_rafale_et_budget_tenus() {
        // Une pièce par défaut ; quatre sur demande explicite ; cinq, ou plus que le budget ne permet : refusé.
        assert_eq!(crate::Regles::calculer(4_000_000_000, crate::JOUR_DAA, 200_000_000).unwrap().pieces, 1);
        assert!(crate::Regles::calculer_k(4_000_000_000, crate::JOUR_DAA, 200_000_000, Some(5)).is_err() && crate::Regles::calculer_k(4_000_000_000, crate::JOUR_DAA, 200_000_000, Some(0)).is_err());
        assert!(crate::Regles::calculer_k(400_000_000, crate::JOUR_DAA, 200_000_000, Some(2)).is_err(), "deux pièces exigent un budget de quatre plafonds");
        let r = crate::Regles::calculer_k(4_000_000_000, crate::JOUR_DAA, 200_000_000, Some(4)).unwrap(); // 40/jour, 2 par achat
        assert_eq!(r.pieces, crate::PIECES_MAX);
        assert!(r.maximum_sur(r.periode_daa) <= r.budget, "jamais plus que le budget sur la période");
        let c = coeur(r.capacite, r.recharge_daa);
        let op = TransactionOutpoint::new(TransactionId::from_bytes([1; 32]), 0);
        let parts = decouper(r.depot, r.pieces);
        assert_eq!(parts.iter().sum::<u64>(), r.depot);
        let pieces: Vec<Piece> = parts.iter().map(|v| Piece { lignee: None, outpoint: op, valeur: *v, creation: Some(0) }).collect();
        let etat = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: String::new(), cree_daa: 0,
            apports: parts.iter().map(|v| Apport { txid: String::new(), sompi: *v, daa: 0 }).collect(), vues: vec![], achats: vec![], destinataire: None };
        let v = Vue { lignee: None, hors_lignee: vec![], coeur: c, adresse: String::new(), pieces, now: r.recharge_daa as u64, etat: Some(etat) };
        // Au bout d'une période de recharge, k achats au plafond sont possibles d'affilée.
        assert_eq!(v.immediate(), r.pieces as u64 * r.capacite as u64);
        // La courbe promise sur la période ne dépasse pas le budget.
        assert!(v.courbe(r.periode_daa as u64) <= r.budget as u64);
    }

    #[test]
    fn vue_courbe_et_risque() {
        let c = coeur(50_000_000, 288_000);
        let op = TransactionOutpoint::new(TransactionId::from_bytes([1; 32]), 0);
        let etat = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![], version: VERSION.into(), retour: None, capacite: c.capacite, periode: c.periode, agent: String::new(), cree_daa: 0,
            apports: vec![Apport { txid: String::new(), sompi: 2_000_000_000, daa: 0 }], vues: vec![], achats: vec![], destinataire: None };
        let v = Vue { lignee: None, hors_lignee: vec![], coeur: c, adresse: String::new(), pieces: vec![Piece { lignee: None, outpoint: op, valeur: 2_000_000_000, creation: Some(0) }], now: 0, etat: Some(etat) };
        assert_eq!(v.immediate(), 0, "un mandat neuf démarre à zéro");
        assert_eq!(v.courbe(0), 0);
        assert_eq!(v.courbe(288_000), 50_000_000, "une capacité au bout d'une période");
        assert_eq!(v.courbe(crate::JOUR_DAA as u64), 150_000_000);
        assert_eq!(v.courbe(u64::MAX / 2), 2_000_000_000, "jamais plus que le capital");
        assert_eq!(v.fenetre(crate::JOUR_DAA as u64), 150_000_000);
    }
}

/// Chaos réseau : le suivi local de l'outil (`suivre`, `SuiviGel`) face aux réorganisations.
/// Le modèle de consensus (pièces rejouées, verrou recompté, courbe tenue sur l'historique final)
/// est dans `coeur::tests::reorganisation_sous_la_courbe` ; ici, on vérifie que l'outil, qui ne
/// voit que des lectures successives du nœud, ne finit pas dans un état faux.
#[cfg(test)]
mod chaos_reseau {
    use super::*;
    use proptest::prelude::*;

    fn txid(n: u32) -> TransactionId {
        let mut b = [0xAAu8; 32];
        b[..4].copy_from_slice(&n.to_le_bytes());
        TransactionId::from_bytes(b)
    }
    fn op(n: u32, i: u32) -> TransactionOutpoint {
        TransactionOutpoint::new(txid(n), i)
    }

    /// Une transaction telle qu'elle peut être rejouée sur une autre branche (mêmes octets).
    #[derive(Clone, Debug)]
    enum Tx {
        /// Paiement de l'agent : dépense `entree`, laisse la continuation `id:1` de valeur `reste`.
        Pay { id: u32, entree: TransactionOutpoint, reste: u64 },
        /// Dépôt du propriétaire (apport noté par l'outil) : pièce `id:0`.
        Depot { id: u32, valeur: u64 },
    }

    /// L'état d'une branche, tel qu'un nœud qui la suit le renverrait.
    #[derive(Clone, Debug, Default)]
    struct Ch {
        pieces: Vec<Piece>,
        t: u64,
        /// Dépense réelle de l'agent sur cette branche (frais compris), depuis le début.
        perte: u64,
    }

    impl Ch {
        fn inscrire(&mut self, tx: &Tx) -> bool {
            match tx {
                Tx::Depot { id, valeur } => {
                    if self.pieces.iter().any(|p| p.outpoint == op(*id, 0)) {
                        return false;
                    }
                    self.pieces.push(Piece { lignee: None, outpoint: op(*id, 0), valeur: *valeur, creation: Some(self.t) });
                    true
                }
                Tx::Pay { id, entree, reste } => {
                    let Some(i) = self.pieces.iter().position(|p| p.outpoint == *entree) else { return false };
                    let p = self.pieces.remove(i);
                    self.perte += p.valeur - reste;
                    self.pieces.push(Piece { lignee: None, outpoint: op(*id, 1), valeur: *reste, creation: Some(self.t) });
                    true
                }
            }
        }
    }

    #[derive(Clone, Debug)]
    enum Geste {
        Payer { i: usize, part: u16 },
        Deposer { valeur: u64 },
    }

    fn geste(depots: bool) -> impl Strategy<Value = Geste> {
        let payer = (any::<usize>(), 1u16..u16::MAX).prop_map(|(i, part)| Geste::Payer { i, part });
        let deposer = (1_000u64..5_000_000_000).prop_map(|valeur| Geste::Deposer { valeur });
        if depots { prop_oneof![4 => payer, 1 => deposer].boxed() } else { payer.boxed() }
    }

    /// Fabrique la transaction du geste dans l'état de la branche ; un dépôt est noté comme apport
    /// au moment de sa fabrication (l'outil le note avant l'envoi).
    fn fabriquer(ch: &Ch, g: &Geste, prochain: &mut u32, e: &mut EtatCoeur) -> Option<Tx> {
        *prochain += 1;
        match g {
            Geste::Deposer { valeur } => {
                e.apports.push(Apport { txid: txid(*prochain).to_string(), sompi: *valeur, daa: ch.t });
                Some(Tx::Depot { id: *prochain, valeur: *valeur })
            }
            Geste::Payer { i, part } => {
                let utiles: Vec<&Piece> = ch.pieces.iter().filter(|p| p.valeur >= 2).collect();
                let p = utiles.get(i % utiles.len().max(1))?;
                let spent = (p.valeur as u128 * *part as u128 / 65_536).max(1) as u64;
                Some(Tx::Pay { id: *prochain, entree: p.outpoint, reste: p.valeur - spent.min(p.valeur - 1) })
            }
        }
    }

    fn etat_initial(valeurs: &[u64]) -> EtatCoeur {
        EtatCoeur {
            lignee: None, genese: None, sas_max_frais: None, attestation: None, retraits: vec![], versements: vec![], ages_remis: vec![],
            version: VERSION.into(), retour: None, capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
            apports: valeurs.iter().map(|v| Apport { txid: txid(0).to_string(), sompi: *v, daa: 0 }).collect(), vues: vec![], achats: vec![],
 destinataire: None,
        }
    }

    fn total(e: &EtatCoeur) -> u64 {
        e.achats.iter().map(|a| a.sompi).sum()
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 512, ..ProptestConfig::default() })]

        /// Tronc commun, branche A (abandonnée : paiements de l'agent), branche B (finale) qui repart
        /// de la fourche : elle rejoue tout ou partie des paiements de A, y intercale des paiements
        /// concurrents (doubles dépenses des mêmes pièces) et des dépôts, puis continue.
        /// `suivre` est appelé à chaque lecture du nœud.
        ///  - Lectures serrées (une par transaction, et une à la fourche) : les achats reconnus
        ///    valent EXACTEMENT la dépense de la branche finale, et aucune transaction n'est
        ///    comptée deux fois.
        ///  - Lectures espacées : l'écart entre les achats reconnus et la dépense finale ne
        ///    dépasse jamais, dans un sens ou dans l'autre, ce que la branche abandonnée avait
        ///    dépensé (sans réorganisation, le compte est exact).
        #[test]
        fn reorganisation_suivi_des_achats(
            valeurs in prop::collection::vec(1_000_000u64..5_000_000_000, 1..4),
            commun in prop::collection::vec(geste(true), 0..6),
            suite_a in prop::collection::vec(geste(false), 1..8),
            rejeu in prop::collection::vec((prop::bool::weighted(0.6), prop::option::weighted(0.3, geste(false))), 8),
            suite_b in prop::collection::vec(geste(true), 0..8),
            serre in any::<bool>(),
            lectures in prop::collection::vec(any::<bool>(), 40),
        ) {
            let mut e = etat_initial(&valeurs);
            let mut tronc = Ch { t: 100, ..Default::default() };
            for (i, v) in valeurs.iter().enumerate() {
                tronc.pieces.push(Piece { lignee: None, outpoint: op(0, i as u32), valeur: *v, creation: Some(100) });
            }
            let mut prochain = 0u32;
            // Lecture après chaque dépôt, même en lectures espacées : un dépôt puis un paiement
            // de la pièce déposée entre deux lectures échappe à `suivre` (limite indépendante des
            // réorganisations, constatée par ce modèle : voir `depot_et_paiement_entre_deux_lectures`).
            let mut lire = |e: &mut EtatCoeur, ch: &Ch, k: usize| {
                let depot_frais = ch.pieces.iter().any(|p| p.outpoint.index == 0 && !e.vues.iter().any(|v| v.0 == cle(p)) && p.outpoint.transaction_id != txid(0));
                if serre || depot_frais || lectures[k % lectures.len()] {
                    suivre(e, &ch.pieces, ch.t);
                }
            };
            suivre(&mut e, &tronc.pieces, tronc.t);
            for (k, g) in commun.iter().enumerate() {
                tronc.t += 10;
                if let Some(tx) = fabriquer(&tronc, g, &mut prochain, &mut e) {
                    tronc.inscrire(&tx);
                }
                lire(&mut e, &tronc, k);
            }
            suivre(&mut e, &tronc.pieces, tronc.t);
            prop_assert_eq!(total(&e), tronc.perte);
            // Branche A : ce que le nœud a d'abord montré.
            let mut a = tronc.clone();
            let mut diffusees = vec![];
            for (k, g) in suite_a.iter().enumerate() {
                a.t += 10;
                if let Some(tx) = fabriquer(&a, g, &mut prochain, &mut e) {
                    if a.inscrire(&tx) {
                        diffusees.push(tx);
                    }
                }
                lire(&mut e, &a, 10 + k);
            }
            suivre(&mut e, &a.pieces, a.t);
            prop_assert_eq!(total(&e), a.perte, "branche A, lue jusqu'au bout");
            // Réorganisation : B repart de la fourche, horloge comprise.
            let mut b = tronc.clone();
            if serre {
                suivre(&mut e, &b.pieces, b.t);
                prop_assert_eq!(total(&e), b.perte, "à la fourche, les achats de A sont défaits");
            }
            for (k, (tx, (rejouer, intrus))) in diffusees.iter().zip(&rejeu).enumerate() {
                b.t += 7;
                if let Some(g) = intrus {
                    if let Some(autre) = fabriquer(&b, g, &mut prochain, &mut e) {
                        b.inscrire(&autre);
                    }
                    lire(&mut e, &b, 20 + k);
                }
                if *rejouer {
                    b.inscrire(tx);
                }
                lire(&mut e, &b, 30 + k);
            }
            for (k, g) in suite_b.iter().enumerate() {
                b.t += 10;
                if let Some(tx) = fabriquer(&b, g, &mut prochain, &mut e) {
                    b.inscrire(&tx);
                }
                lire(&mut e, &b, k);
            }
            suivre(&mut e, &b.pieces, b.t);
            let t = total(&e);
            if serre {
                prop_assert_eq!(t, b.perte, "achats reconnus = dépense réelle de la branche finale");
                let mut ids: Vec<&String> = e.achats.iter().map(|x| &x.txid).collect();
                ids.sort();
                let n = ids.len();
                ids.dedup();
                prop_assert_eq!(ids.len(), n, "une transaction comptée deux fois : {:?}", e.achats);
            } else {
                // Lectures espacées : une réorganisation peut rester invisible (aucune pièce déjà vue
                // ne réapparaît, par exemple quand la pièce intermédiaire d'une chaîne de paiements
                // revient). L'écart est alors borné par ce que la branche abandonnée avait dépensé.
                let abandonnee = a.perte - tronc.perte;
                prop_assert!(t + abandonnee >= b.perte, "achats {} trop petits : dépense finale {}, abandonnée {}", t, b.perte, abandonnee);
                prop_assert!(t <= b.perte + abandonnee, "achats {} trop grands : dépense finale {}, abandonnée {}", t, b.perte, abandonnee);
            }
        }
    }

    /// Cas choisis à la main : ce que fait `suivre` à chaque étape d'une réorganisation.
    #[test]
    fn reorganisation_suivi_cas_choisis() {
        let p = |n: u32, i: u32, v: u64| Piece { lignee: None, outpoint: op(n, i), valeur: v, creation: Some(1) };
        let ids = |e: &EtatCoeur| e.achats.iter().map(|a| (a.txid.clone(), a.sompi)).collect::<Vec<_>>();

        // (1) Paiement 1 (300) confirmé et vu, puis défait ; un paiement concurrent 2 (100) de la
        // même pièce est inscrit à la place. Un seul achat reste : le paiement 2.
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700)], 20);
        assert_eq!(ids(&e), vec![(txid(1).to_string(), 300)]);
        suivre(&mut e, &[p(0, 0, 1_000)], 15); // réorganisation : la pièce réapparaît, l'horloge recule
        assert!(e.achats.is_empty(), "l'achat défait n'est plus compté : {:?}", e.achats);
        suivre(&mut e, &[p(2, 1, 900)], 25);
        assert_eq!(ids(&e), vec![(txid(2).to_string(), 100)]);

        // (2) Le même paiement est ré-inscrit après la réorganisation : compté une fois.
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700)], 20);
        suivre(&mut e, &[p(0, 0, 1_000)], 15);
        suivre(&mut e, &[p(1, 1, 700)], 30);
        assert_eq!(ids(&e), vec![(txid(1).to_string(), 300)], "ancien comportement : compté deux fois");

        // (3) Deux paiements enchaînés défaits ensemble (la suite dépensait la continuation).
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700)], 20);
        suivre(&mut e, &[p(2, 1, 600)], 30);
        assert_eq!(total(&e), 400);
        suivre(&mut e, &[p(0, 0, 1_000)], 12);
        assert!(e.achats.is_empty());

        // (4) Réorganisation et paiement concurrent entre deux lectures (la pièce ne réapparaît
        // jamais aux yeux de l'outil) : le total est exact quand le concurrent dépense plus ;
        // quand il dépense moins, le total garde l'ancien chiffre (trop grand, jamais trop petit).
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700)], 20);
        suivre(&mut e, &[p(2, 1, 500)], 30);
        assert_eq!(total(&e), 500, "exact : 1 000 − 500");
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700)], 20);
        suivre(&mut e, &[p(2, 1, 900)], 30);
        assert_eq!(total(&e), 300, "limite : la dépense réelle est 100, l'affichage reste à 300");

        // (5) Deux paiements de pièces différentes entre deux lectures forment un seul achat ; si
        // un seul est défait, l'achat est recompté pour ce qui reste vrai.
        let mut e = etat_initial(&[1_000, 1_000]);
        suivre(&mut e, &[p(0, 0, 1_000), p(0, 1, 1_000)], 10);
        suivre(&mut e, &[p(1, 1, 700), p(2, 1, 800)], 20);
        assert_eq!(total(&e), 500);
        suivre(&mut e, &[p(0, 0, 1_000), p(2, 1, 800)], 15);
        assert_eq!(ids(&e), vec![(txid(2).to_string(), 200)], "seul le paiement 2 reste");
    }

    /// Limite constatée par le modèle (sans réorganisation) : un dépôt du propriétaire, puis un
    /// paiement de l'agent depuis la pièce déposée, entre deux lectures. La pièce déposée n'a jamais
    /// été vue : sa disparition n'est pas comptée, la continuation passe pour un revenu. L'achat
    /// n'apparaît pas dans la liste. La perte nette affichée (apports − solde) reste exacte.
    #[test]
    fn depot_et_paiement_entre_deux_lectures() {
        let p = |n: u32, i: u32, v: u64| Piece { lignee: None, outpoint: op(n, i), valeur: v, creation: Some(1) };
        let mut e = etat_initial(&[1_000]);
        suivre(&mut e, &[p(0, 0, 1_000)], 10);
        e.apports.push(Apport { txid: txid(1).to_string(), sompi: 500, daa: 15 });
        suivre(&mut e, &[p(0, 0, 1_000), p(2, 1, 400)], 20);
        assert_eq!(total(&e), 0, "achat de 100 non listé (limite connue)");
        let nette = e.apports.iter().map(|a| a.sompi).sum::<u64>() - 1_400;
        assert_eq!(nette, 100, "la perte nette, elle, est exacte");
    }

    /// Double paiement après un échec apparent (chaos réseau, point 2). Un coffre à deux pièces
    /// égales et prêtes ; l'agent paie 0,1 TKAS au vendeur V, la diffusion « échoue » (délai
    /// dépassé, ou refus d'un nœud alors qu'un autre l'a relayé). L'agent relance la même demande.
    #[test]
    fn une_nouvelle_cle_ne_reprend_pas_le_paiement_d_une_autre() {
        let v = pay_to_address_script(&address(&Keypair::from_seckey_slice(secp256k1::SECP256K1, &[9; 32]).unwrap()));
        let (a, b) = (requete_payer_pour(&v, 10_000_000, Some("c-1")), requete_payer_pour(&v, 10_000_000, Some("c-2")));
        assert_ne!(a, b, "two MCP keys, same payee and amount: two different requests");
        assert_eq!(a, requete_payer_pour(&v, 10_000_000, Some("c-1")), "the same key resumes its own payment");
        assert_eq!(requete_payer_pour(&v, 10_000_000, None), requete_payer_pour(&v, 10_000_000, Some("")), "command line: unchanged");
    }

    #[test]
    fn double_paiement_apres_echec_apparent() {
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        let c = super::tests::coeur(200_000_000, 864_000);
        let art = c.artifact().unwrap();
        let v = pay_to_address_script(&address(&k(9)));
        let montant = 10_000_000u64;
        let spent = montant + FEE;
        let a = Piece { lignee: None, outpoint: op(1, 0), valeur: 1_000_000_000, creation: Some(0) };
        let b = Piece { lignee: None, outpoint: op(1, 1), valeur: 1_000_000_000, creation: Some(0) };
        let now = 2_000_000u64;
        let choisie = piece_prete(&c, &[a.clone(), b.clone()], now, spent).unwrap().clone();
        let autre = if choisie.outpoint == a.outpoint { b.clone() } else { a.clone() };
        // Même pièce, même demande : la transaction reconstruite est la même (même identifiant) ;
        // deux signatures sur une même pièce ne peuvent jamais être inscrites toutes les deux.
        let tx1 = tx_payer(&c, &art, None, &choisie, v.clone(), montant, FEE, &k(2), None).unwrap();
        let bis = tx_payer(&c, &art, None, &choisie, v.clone(), montant, FEE, &k(2), None).unwrap();
        assert_eq!(tx1.id(), bis.id());
        let rec = en_cours_de(&tx1, requete_payer(&v, montant)).unwrap();
        assert_eq!(rec.entree, cle(&choisie));
        let relu: Transaction = borsh::from_slice(&hex::decode(&rec.tx).unwrap()).unwrap();
        assert_eq!(relu.id(), tx1.id(), "la transaction gardée se rediffuse à l'identique");

        // (a) Le paiement 1 était en fait inscrit (réponse perdue). Sans mémoire, la relance
        // choisit l'autre pièce, encore prête : un second paiement au même vendeur. C'était le
        // comportement de `payer` et de l'agent x402 avant la correction.
        let continuation = Piece { lignee: None, outpoint: TransactionOutpoint::new(tx1.id(), 1), valeur: tx1.outputs[1].value, creation: Some(now + 5) };
        let apres = [autre.clone(), continuation];
        assert_eq!(piece_prete(&c, &apres, now + 10, spent).map(|p| p.outpoint), Some(autre.outpoint), "sans mémoire : second paiement possible");
        assert_eq!(sort_de(&rec, &apres), Sort::Inscrit, "avec mémoire : reconnu payé, rien de signé");

        // (b) Le paiement 1 est encore en vol (au mempool, ou retombé après un refus d'un nœud) :
        // sa pièce est toujours là. Le choix parmi des pièces égales dépend de l'ordre renvoyé par
        // le nœud : la relance peut prendre l'autre pièce, et les deux paiements passer.
        assert_ne!(
            piece_prete(&c, &[a.clone(), b.clone()], now, spent).map(|p| p.outpoint),
            piece_prete(&c, &[b.clone(), a.clone()], now, spent).map(|p| p.outpoint),
            "deux pièces égales : la pièce choisie dépend de l'ordre de lecture"
        );
        assert_eq!(sort_de(&rec, &[b.clone(), a.clone()]), Sort::EnAttente, "avec mémoire : même transaction rediffusée");

        // (c) Sa pièce a été dépensée sans continuation visible (paiement concurrent après une
        // réorganisation, gel, regonflement) : issue inconnue, signalée une fois.
        assert_eq!(sort_de(&rec, &[autre.clone()]), Sort::Inconnu);

        // Registre sur disque : une entrée par demande, remplacée, bornée, oubliée.
        let dir = std::env::temp_dir().join(format!("plafond-en-cours-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("etat.json.en-cours.json").to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&f);
        en_cours_noter(&f, rec.clone()).unwrap();
        en_cours_noter(&f, EnCours { txid: "autre".into(), ..rec.clone() }).unwrap();
        assert_eq!(en_cours_lire(&f).len(), 1, "une seule entrée par demande");
        for i in 0..EN_COURS_MAX + 10 {
            en_cours_noter(&f, EnCours { requete: format!("r{i}"), ..rec.clone() }).unwrap();
        }
        let v20 = en_cours_lire(&f);
        assert_eq!(v20.len(), EN_COURS_MAX);
        assert!(!v20.iter().any(|x| x.requete == rec.requete), "les plus anciennes sortent d'abord");
        for x in &v20 {
            en_cours_oublier(&f, &x.requete);
        }
        assert!(!std::path::Path::new(&f).exists(), "registre vide : fichier retiré");
        // Revue de sécurité : registre corrompu = refus de signer (fail-closed), jamais « rien en cours ».
        std::fs::write(&f, "{corrompu").unwrap();
        assert!(en_cours_lire_strict(&f).is_err());
        assert!(en_cours_noter(&f, rec.clone()).is_err());
        let _ = std::fs::remove_file(&f);
        assert!(en_cours_lire_strict(&f).unwrap().is_empty(), "absent : rien en cours");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Gel et réorganisation (R58) : `SuiviGel` reprend dès qu'une pièce utilisable réapparaît,
    /// même après avoir conclu. `geler` s'arrête, lui, à la première conclusion stable : une
    /// réorganisation plus profonde que `GEL_STABLE` après cette conclusion n'est pas couverte
    /// (limite documentée dans le rapport chaos réseau).
    #[test]
    fn gel_et_reorganisation_profonde() {
        let piece = Piece { lignee: None, outpoint: op(1, 1), valeur: 1_000_000_000, creation: Some(500) };
        let mut suivi = SuiviGel::default();
        assert_eq!(suivi.observer(std::slice::from_ref(&piece), 1_000), EtatGel::ARapatrier);
        assert_eq!(suivi.observer(&[], 1_005), EtatGel::EnAttente);
        assert_eq!(suivi.observer(&[], 1_005 + GEL_STABLE), EtatGel::Stable);
        // Réorganisation de plus de GEL_STABLE : le gel est défait, la pièce revient.
        assert_eq!(suivi.observer(std::slice::from_ref(&piece), 1_004), EtatGel::ARapatrier, "le suivi, lui, ne reste pas sur « terminé »");
    }

    /// Revue de sécurité M1 : seul un refus qui nomme CETTE transaction est un refus du réseau ; une erreur de
    /// connexion à l'envoi est une issue inconnue.
    #[test]
    fn revue_refus_seulement_s_il_nomme_la_transaction() {
        let t = "ab".repeat(32);
        assert!(refus_de(&format!("Rejected transaction {t}: failed to verify the signature"), &t));
        assert!(!refus_de(&format!("Rejected transaction {}: x", "cd".repeat(32)), &t), "autre transaction");
        assert!(!refus_de("WebSocket disconnected", &t));
        assert!(!refus_de("RPC request timeout", &t));
    }

}
