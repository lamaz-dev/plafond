//! Tests de la console (séparés de console.rs pour la lisibilité).
use super::*;

#[test]
fn mode_essai_puis_protege_garde_la_meme_cle() {
    let _v = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let d = std::env::temp_dir().join(format!("plafond-essai-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let dossier = d.to_string_lossy().into_owned();
    assert!(mode_essai(&dossier), "premier lancement : mode essai");
    let owner = cle::cle_du_coffret(&coffret_essai(&dossier).unwrap()).unwrap();
    assert_eq!(cle::cle_du_coffret(&coffret_essai(&dossier).unwrap()).unwrap().secret_bytes(), owner.secret_bytes(), "relu, pas recréé");
    *ESSAI.lock().unwrap() = Some(dossier.clone());
    let mdp = "un mot de passe assez long";
    proteger_essai(mdp).unwrap();
    assert!(!chemin_essai(&dossier).exists(), "la version en clair est effacée");
    assert!(!mode_essai(&dossier), "ensuite : parcours avec mot de passe");
    assert!(!est_essai());
    let rouvert = cle::dechiffrer(&cle::lire(&fichiers_compte(&dossier).cle).unwrap(), mdp).unwrap();
    assert_eq!(rouvert.secret_bytes(), owner.secret_bytes(), "mêmes adresses, mêmes clés d'agent");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn portefeuille_de_retour_de_test_cree_une_fois_et_chiffre() {
    let d = std::env::temp_dir().join(format!("plafond-retour-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let proprio = cle::nouvelle().unwrap();
    let env = cle::Enveloppe::du_proprietaire(&proprio);
    let dossier = d.to_string_lossy().into_owned();
    let a = portefeuille_retour_test(&dossier, &env).unwrap();
    assert!(a.starts_with("kaspatest:"));
    assert_ne!(a, address(&proprio).to_string(), "l'adresse de retour de test n'est pas la trésorerie");
    assert_eq!(portefeuille_retour_test(&dossier, &env).unwrap(), a, "relu, pas recréé");
    let texte = fs::read_to_string(d.join("retour-test.key")).unwrap();
    assert!(texte.trim_start().starts_with('{'), "clé chiffrée, jamais en clair");
    let _ = fs::remove_dir_all(&d);
}

/// Protections de la console, sans réseau : hôte, jeton, origine, confirmation.
#[test]
fn protections_de_la_console() {
    use std::sync::Arc;
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = serveur.server_addr().to_ip().unwrap().port();
    let (s2, h) = (serveur.clone(), rt.handle().clone());
    let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
    let fil = std::thread::spawn(move || servir(&s2, &Session::fixe("jeton-de-test"), h, k(1), k(2), None, None));
    let base = format!("http://127.0.0.1:{port}");
    let statut = |r: Result<ureq::Response, ureq::Error>| match r {
        Ok(r) => r.status(),
        Err(ureq::Error::Status(c, _)) => c,
        Err(e) => panic!("{e}"),
    };
    // la page s'affiche sans jeton (elle l'obtient ensuite en échangeant le ticket du lien)
    assert_eq!(statut(ureq::get(&format!("{base}/")).call()), 200);
    // API sans jeton ou avec un mauvais jeton : refusée
    assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).call()), 401);
    assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).set("X-Jeton", "faux").call()), 401);
    // DNS rebinding : un autre nom d'hôte est refusé, même avec le bon jeton
    assert_eq!(statut(ureq::get(&format!("{base}/api/tableau")).set("Host", "attaquant.example").set("X-Jeton", "jeton-de-test").call()), 421);
    // action depuis une autre origine (CSRF) : refusée
    assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").set("Origin", "https://attaquant.example").send_string("{\"confirmation\":\"GELER\"}")), 403);
    // gel sans la confirmation explicite : refusé
    assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").send_string("{}")), 400);
    assert_eq!(statut(ureq::post(&format!("{base}/api/creer")).set("X-Jeton", "jeton-de-test").send_string("{\"confirmation\":\"oui\"}")), 400);
    // renvoi des petits dépôts sans la confirmation explicite : refusé
    assert_eq!(statut(ureq::post(&format!("{base}/api/depot/renvoyer-petits")).set("X-Jeton", "jeton-de-test").send_string("{}")), 400);
    // montant d'alimentation hors bornes : refusé avant toute transaction
    assert_eq!(statut(ureq::post(&format!("{base}/api/alimenter")).set("X-Jeton", "jeton-de-test").send_string("{\"montant_sompi\":1}")), 400);
    serveur.unblock();
    fil.join().unwrap();
}

/// Compte créé puis rouvert depuis la page : verrouillé tant qu'on n'est pas connecté, mot de passe
/// vérifié, fichiers de clé lisibles par le seul utilisateur, et même clé du propriétaire à la réouverture.
#[test]
fn compte_cree_puis_rouvert_depuis_la_page() {
    let dossier = std::env::temp_dir().join(format!("plafond-compte-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    let fichiers = fichiers_compte(&dossier.to_string_lossy());
    let statut = |r: Result<ureq::Response, ureq::Error>| match r {
        Ok(r) => r.status(),
        Err(ureq::Error::Status(c, _)) => c,
        Err(e) => panic!("{e}"),
    };
    let mdp = "un mot de passe assez long";
    let mut cles = Vec::new();
    let mut mandat = None;
    for tour in 0..2 {
        let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
        let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
        let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
        let get = |c: &str| ureq::get(&format!("{base}{c}")).set("X-Jeton", "jeton-de-test").call();
        let post = |c: &str, corps: Value| ureq::post(&format!("{base}{c}")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string());
        let etat: Value = serde_json::from_str(&get("/api/compte/etat").unwrap().into_string().unwrap()).unwrap();
        assert_eq!(etat["existe"], json!(tour == 1), "tour {tour}");
        // tant que le compte est fermé, le reste de l'API est verrouillé, et le jeton reste exigé
        assert_eq!(statut(get("/api/tableau")), 423);
        assert_eq!(statut(ureq::get(&format!("{base}/api/compte/etat")).call()), 401);
        if tour == 0 {
            assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }))), 404, "aucun compte à ouvrir");
            assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": "court", "confirmation": "court" }))), 400);
            assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": "un autre mot de passe" }))), 400);
            assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }))), 200);
        } else {
            assert_eq!(statut(post("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }))), 409, "jamais d'écrasement");
            assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": "mauvais mot de passe" }))), 403);
            assert_eq!(statut(post("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }))), 200);
        }
        let (owner, agent, enveloppe) = fil.join().unwrap().unwrap();
        assert_ne!(owner.x_only_public_key(), agent.publique.x_only_public_key());
        assert_eq!(agent.cle.public_key(), agent.publique, "clé de l'agent principal lisible avec le mot de passe");
        cles.push((owner.x_only_public_key(), agent.publique.x_only_public_key()));
        if tour == 1 {
            mandat = Some(agents::nouveau(&fichiers.etat, "Recherche", None, Some(&enveloppe)).unwrap());
        }
    }
    assert_eq!(cles[0], cles[1], "même compte à la réouverture");
    let mandat = mandat.unwrap();
    let cle_mandat = agents::cle_privee(&mandat, None, Some(&cle::Enveloppe::du_proprietaire(&cle::dechiffrer(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap()))).unwrap();
    // mot de passe oublié : la phrase recrée la même clé ; l'ancien fichier est mis de côté, pas effacé
    let phrase = cle::phrase(&cle::ouvrir_tout(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap().1.unwrap()).unwrap();
    let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
    let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
    let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
    let post = |corps: Value| ureq::post(&format!("{base}/api/compte/restaurer")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string());
    let nouveau = "un tout nouveau mot de passe";
    assert_eq!(statut(post(json!({ "phrase": "abandon ".repeat(24), "mot_de_passe": nouveau, "confirmation": nouveau }))), 403, "phrase invalide");
    assert_eq!(statut(post(json!({ "phrase": phrase.as_str(), "mot_de_passe": nouveau, "confirmation": nouveau }))), 200);
    let (owner, agent, enveloppe) = fil.join().unwrap().unwrap();
    assert_eq!((owner.x_only_public_key(), agent.publique.x_only_public_key()), cles[0], "même propriétaire et même agent");
    // les clés d'agent sont chiffrées par la clé du propriétaire, que la phrase recrée : elles restent
    // lisibles sous le NOUVEAU mot de passe (agent principal et mandat pas encore connecté)
    assert_eq!(agent.cle.public_key(), agent.publique, "clé privée de l'agent principal illisible après restauration");
    assert_eq!(agents::cle_privee(&mandat, Some(nouveau), Some(&enveloppe)).unwrap().secret_bytes(), cle_mandat.secret_bytes(), "clé du mandat illisible après restauration");
    assert!(cle::ouvrir_tout(&cle::lire(&fichiers.cle).unwrap(), nouveau).is_ok(), "nouveau mot de passe actif");
    assert!(fs::read_dir(&dossier).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains(".ancien-")), "ancien fichier conservé");
    for f in [&fichiers.cle, &fichiers.agent] {
        let f = std::path::Path::new(f);
        assert!(crate::prive::est_prive(f).unwrap(), "{} : {}", f.display(), crate::prive::droits(f));
    }
    let _ = fs::remove_dir_all(&dossier);
}

/// Actions sensibles : mot de passe puis double authentification ; verrouillage après 5 échecs ;
/// le gel, lui, n'exige aucun mot de passe (il ne peut que rapatrier les fonds au propriétaire).
#[test]
fn actions_sensibles_mot_de_passe_double_auth_et_verrouillage() {
    let mdp = "le bon mot de passe";
    let mut c = cle::nouveau_coffret().unwrap();
    let owner = cle::cle_du_coffret(&c).unwrap();
    let chemin = std::env::temp_dir().join(format!("cle-console-{}.json", std::process::id()));
    let ch = chemin.to_str().unwrap();
    let _ = std::fs::remove_file(ch);
    cle::ecrire(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
    let mut g = Garde::neuve();
    assert!(g.ouvrir(None, &owner, &json!({}), true).is_err(), "mode test : rien à exporter");
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), true).ok().unwrap().1.is_some());
    let autre = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[9; 32]).unwrap();
    assert!(g.ouvrir(Some(ch), &autre, &json!({ "mot_de_passe": mdp }), true).is_err(), "fichier d'un autre propriétaire");
    // double authentification active : le code est exigé, et ne sert qu'une fois
    let secret = vec![3u8; 20];
    c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
    cle::remplacer(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
    let mut g = Garde::neuve();
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), true).is_err(), "code manquant");
    let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": code }), true).is_ok());
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": code }), true).is_err(), "rejeu refusé");
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false).is_ok(), "confirmation de sauvegarde : mot de passe seul");
    let mut g = Garde::neuve();
    for _ in 0..5 {
        assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": "mauvais" }), false).is_err());
    }
    assert!(g.verrou.is_some(), "verrouillé après 5 échecs");
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false).is_err(), "même le bon mot de passe attend une minute");
    for f in [ch.to_string(), format!("{ch}.precedent")] {
        let _ = std::fs::remove_file(f);
    }
}

/// Console de test avec un vrai fichier de clé (double authentification active ou non).
/// Renvoie (base, serveur, fil, phrase, secret de double authentification, chemin du fichier).
#[cfg(test)]
/// Le dossier d'état par défaut est global au processus et `servir` le lit à son démarrage, où il
/// chiffre aussitôt les clés d'agent en clair qu'il y trouve avec la clé de SON propriétaire. Les
/// tests tournent en parallèle : ce verrou empêche une console de test de démarrer sur le dossier
/// d'un autre test (ou sur le dossier de travail du développeur).
static VERROU_ETAT: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Console de test sur un dossier d'état vide, à elle seule.
fn console_avec_cle(nom: &str, double_auth_active: bool) -> (String, std::sync::Arc<tiny_http::Server>, std::thread::JoinHandle<()>, Vec<String>, Vec<u8>, String) {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let vide = std::env::temp_dir().join(format!("plafond-etat-vide-{nom}-{}", std::process::id())).join("etat-coffre.json");
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(vide.to_string_lossy().into_owned());
    let console = demarrer_console_avec_cle(nom, double_auth_active);
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    console
}

/// Démarre la console et attend sa première réponse : `servir` a alors lu le dossier d'état par
/// défaut. À appeler en tenant `VERROU_ETAT`.
fn demarrer_console_avec_cle(nom: &str, double_auth_active: bool) -> (String, std::sync::Arc<tiny_http::Server>, std::thread::JoinHandle<()>, Vec<String>, Vec<u8>, String) {
    use std::sync::Arc;
    let mdp = "le bon mot de passe";
    let mut c = cle::nouveau_coffret().unwrap();
    let owner = cle::cle_du_coffret(&c).unwrap();
    let secret = vec![5u8; 20];
    if double_auth_active {
        c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
    }
    let phrase: Vec<String> = cle::phrase(&c).unwrap().split(' ').map(String::from).collect();
    let chemin = std::env::temp_dir().join(format!("cle-{nom}-{}.json", std::process::id()));
    let ch = chemin.to_str().unwrap().to_string();
    let _ = std::fs::remove_file(&ch);
    cle::ecrire(&ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
    let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = serveur.server_addr().to_ip().unwrap().port();
    let (s2, ch2) = (serveur.clone(), ch.clone());
    let fil = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        servir(&s2, &Session::fixe("jeton-de-test"), rt.handle().clone(), owner, Keypair::from_seckey_slice(secp256k1::SECP256K1, &[2; 32]).unwrap(), Some(ch2), None);
    });
    let base = format!("http://127.0.0.1:{port}");
    let _ = ureq::get(&format!("{base}/")).call();
    (base, serveur, fil, phrase, secret, ch)
}

#[cfg(test)]
fn poster(base: &str, chemin: &str, corps: Value) -> (u16, Value) {
    match ureq::post(&format!("{base}{chemin}")).set("X-Jeton", "jeton-de-test").send_string(&corps.to_string()) {
        Ok(r) => (r.status(), r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)),
        Err(ureq::Error::Status(c, r)) => (c, r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)),
        Err(e) => panic!("{e}"),
    }
}

/// R65 : avec la double authentification active, le mot de passe seul ne doit pas suffire à
/// sortir le fichier de clé chiffré (ce fichier + le mot de passe = la phrase et le secret de
/// double authentification, hors ligne : la double authentification serait contournée).
#[test]
fn r65_fichier_de_cle_chiffre_exige_la_double_authentification() {
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, _, secret, ch) = console_avec_cle("r65", true);
    let (statut, corps) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp }));
    assert_eq!(statut, 403, "mot de passe seul : le fichier chiffré ne sort pas ({corps})");
    assert!(corps["fichier"].is_null());
    let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    let (statut, corps) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp, "code": code }));
    assert_eq!(statut, 200, "mot de passe + code : sauvegarde permise ({corps})");
    assert!(corps["fichier"]["chiffre"].is_string());
    // la page demande bien le code pour cette action
    assert!(PAGE.contains("api(\"/api/cle-chiffree\",{mot_de_passe:mdp,code})"), "la page doit envoyer le code");
    serveur.unblock();
    fil.join().unwrap();
    let _ = std::fs::remove_file(ch);
}

/// R72 : préparer un kit de connexion, c'est sortir la clé privée d'un agent (kit + code dans la
/// même réponse). Le lien de session seul ne doit pas y suffire : mot de passe du propriétaire, et
/// code à 6 chiffres si la double authentification est active, comme pour exporter une clé.
#[test]
fn r72_kit_de_connexion_exige_le_mot_de_passe() {
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, _, secret, ch) = console_avec_cle("r72", true);
    for corps in [json!({}), json!({ "mot_de_passe": "un mauvais mot de passe" }), json!({ "mot_de_passe": mdp })] {
        let (statut, rep) = poster(&base, "/api/connecter/preparer", corps);
        assert_eq!(statut, 403, "sans identification complète, pas de kit : {rep}");
        assert!(rep["kit"].is_null() && rep["code"].is_null());
    }
    // identification complète : la garde est passée (l'agent de test n'a simplement rien à remettre)
    let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    let (statut, rep) = poster(&base, "/api/connecter/preparer", json!({ "mot_de_passe": mdp, "code": code }));
    assert_eq!(statut, 409, "{rep}");
    assert!(PAGE.contains("api(\"/api/connecter/preparer\",{agent:etat.agent,mot_de_passe:mdp,code})"), "la page doit demander le mot de passe");
    serveur.unblock();
    fil.join().unwrap();
    let _ = std::fs::remove_file(ch);
}

/// Petits dépôts (sous ~0,0105 KAS) : leur renvoi assisté dépense une pièce de la trésorerie,
/// il est donc protégé comme un envoi : confirmation explicite, mot de passe ET code si la double
/// authentification est active, et refus clair quand il n'y a pas de coffre à adresse de dépôt.
/// (Refus sans petit dépôt et refus si la trésorerie ne peut pas payer les frais :
/// `coffre092::tests::petits_depots_selection_et_controle`, même contrôle que cette route.)
#[test]
fn renvoi_des_petits_depots_protege() {
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, _, secret, ch) = console_avec_cle("petits", true);
    let route = "/api/depot/renvoyer-petits";
    let (statut, rep) = poster(&base, route, json!({ "mot_de_passe": mdp }));
    assert_eq!(statut, 400, "sans confirmation : refus ({rep})");
    let (statut, _) = poster(&base, route, json!({ "confirmation": "RENVOYER" }));
    assert_eq!(statut, 400, "la confirmation d'une autre action ne vaut pas");
    let (statut, _) = poster(&base, route, json!({ "confirmation": "RENVOYER_PETITS", "agent": "inconnu", "mot_de_passe": mdp }));
    assert_eq!(statut, 404);
    for corps in [json!({ "confirmation": "RENVOYER_PETITS" }), json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": "un mauvais mot de passe" }), json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": mdp })] {
        let (statut, rep) = poster(&base, route, corps);
        assert_eq!(statut, 403, "sans identification complète, rien ne part : {rep}");
        assert!(rep["transactions"].is_null());
    }
    let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    let (statut, rep) = poster(&base, route, json!({ "confirmation": "RENVOYER_PETITS", "mot_de_passe": mdp, "code": code }));
    assert_eq!(statut, 409, "identification complète, mais aucun coffre : refus clair ({rep})");
    assert!(rep["erreur"].as_str().unwrap_or("").contains("pas de coffre"), "{rep}");
    assert!(PAGE.contains("api(\"/api/depot/renvoyer-petits\",{agent:etat.agent,confirmation:\"RENVOYER_PETITS\",mot_de_passe:mdp,code})"), "la page doit envoyer confirmation, mot de passe et code");
    serveur.unblock();
    fil.join().unwrap();
    let _ = std::fs::remove_file(ch);
}

/// Chaîne complète côté mandataire, par la console réelle (HTTP) : créer un secret, préparer le
/// kit, l'installer côté agent, confirmer, transmettre de nouveaux secrets. À chaque étape : ni la
/// clé privée de l'agent, ni la valeur d'un secret, ni le mot de passe, ni le code de connexion
/// n'apparaissent dans une réponse où ils n'ont rien à faire, ni dans le journal de la console.
#[test]
fn chaine_complete_sans_fuite_de_cle_ni_de_secret() {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let mdp = "le bon mot de passe";
    let d = std::env::temp_dir().join(format!("console-chaine-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let defaut = d.join("etat-coffre.json").to_string_lossy().into_owned();
    let a = agents::nouveau(&defaut, "Recherche", None, None).unwrap();
    let cle_agent = std::fs::read_to_string(&a.cle).unwrap();
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
    let (base, serveur, fil, _, secret_2fa, ch) = demarrer_console_avec_cle("chaine", true);
    // console lancée avec une clé déjà déverrouillée dans le terminal : dès son démarrage, la clé de
    // l'agent, qui était en clair sur le disque, est chiffrée par la clé du propriétaire
    let garde_par_la_console = std::fs::read_to_string(&a.cle).unwrap();
    assert!(garde_par_la_console.contains(cle::KDF_PROPRIETAIRE) && !garde_par_la_console.contains(cle_agent.trim()), "clé de l'agent restée en clair côté console");
    let code_2fa = |decalage: u64| format!("{:06}", double_auth::code(&secret_2fa, double_auth::maintenant() / 30 + decalage));
    let lire = |chemin: &str| -> (u16, String) {
        match ureq::get(&format!("{base}{chemin}")).set("X-Jeton", "jeton-de-test").call() {
            Ok(r) => (r.status(), r.into_string().unwrap()),
            Err(ureq::Error::Status(c, r)) => (c, r.into_string().unwrap()),
            Err(e) => panic!("{e}"),
        }
    };
    let mut reponses = String::new(); // tout ce que la console a répondu, hors le kit lui-même
    // 1. un secret : écriture seule
    let valeur = "sk-test-VALEUR-SECRETE-0123456789";
    let (statut, r) = poster(&base, "/api/secrets", json!({ "agent": a.id, "nom": "OpenAI", "fournisseur": "openai", "valeur": valeur }));
    assert_eq!(statut, 200, "{r}");
    reponses += &r.to_string();
    let (_, liste) = lire(&format!("/api/secrets?agent={}", a.id));
    assert!(liste.contains("OpenAI") && liste.contains("openai"));
    reponses += &liste;
    // 2. le kit : refusé sans identification, puis remis avec son code
    assert_eq!(poster(&base, "/api/connecter/preparer", json!({ "agent": a.id })).0, 403);
    assert_eq!(poster(&base, "/api/connecter/confirmer", json!({ "agent": a.id, "confirmation": "CONNECTER" })).0, 409, "rien à confirmer sans kit préparé");
    let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": a.id, "mot_de_passe": mdp, "code": code_2fa(0) }));
    assert_eq!(statut, 200, "{r}");
    let code_connexion = r["code"].as_str().unwrap().to_string();
    let kit: connexion::Scelle = serde_json::from_value(r["kit"].clone()).unwrap();
    assert!(!r["kit"].to_string().contains(cle_agent.trim()) && !r["kit"].to_string().contains(&code_connexion), "kit scellé : ni clé ni code en clair");
    // 3. côté agent : installation avec le code ; un mauvais code ne donne rien
    let dossier = d.join("serveur-agent").to_string_lossy().into_owned();
    assert!(connexion::installer_demo(&kit, "AAAAA-AAAAA-AAAAA-AAAAA", &dossier).is_err());
    connexion::installer_demo(&kit, &code_connexion, &dossier).unwrap();
    assert_eq!(connexion::verifier(&dossier).unwrap(), vec![("OpenAI".to_string(), true)]);
    // 4. confirmation : la console efface sa copie de la clé et ne peut plus préparer de kit
    assert!(std::path::Path::new(&a.cle).exists(), "la console garde la clé tant que la remise n'est pas confirmée");
    let (statut, r) = poster(&base, "/api/connecter/confirmer", json!({ "agent": a.id, "confirmation": "CONNECTER" }));
    assert_eq!(statut, 200, "{r}");
    reponses += &r.to_string();
    assert!(!std::path::Path::new(&a.cle).exists(), "copie de la console effacée");
    let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": a.id, "mot_de_passe": mdp, "code": code_2fa(1) }));
    assert_eq!(statut, 409, "agent connecté : plus de kit ({r})");
    reponses += &r.to_string();
    // 5. nouveaux secrets pour l'agent connecté : export signé, accepté par l'agent
    let valeur2 = "sk-test-SECONDE-VALEUR-9876543210";
    assert_eq!(poster(&base, "/api/secrets", json!({ "agent": a.id, "nom": "Stripe", "fournisseur": "stripe", "valeur": valeur2 })).0, 200);
    let (statut, export) = lire(&format!("/api/secrets-chiffres?agent={}", a.id));
    assert_eq!(statut, 200);
    reponses += &export;
    let export: Value = serde_json::from_str(&export).unwrap();
    let fichier = d.join("secrets-export.json");
    std::fs::write(&fichier, export["secrets"].to_string()).unwrap();
    assert_eq!(connexion::maj_secrets(&fichier.to_string_lossy(), &dossier).unwrap(), 2);
    assert_eq!(connexion::verifier(&dossier).unwrap().len(), 2);
    // un agent ne lit pas les secrets d'un autre : même fichier, autre clé
    let autre = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[9; 32]).unwrap();
    assert!(secrets::lire_pour_agent(&format!("{dossier}/agent.key"), &autre, "Stripe").is_err());
    reponses += &lire("/api/evenements").1;
    reponses += &lire("/api/securite").1;
    serveur.unblock();
    fil.join().unwrap();
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    // aucune fuite : réponses, journal de la console, fichiers restés côté console
    let journal_console = std::fs::read_to_string(d.join("console-journal.jsonl")).unwrap_or_default();
    let mut cote_console = String::new();
    for f in [d.join("agents.json"), d.join("agents").join(format!("{}.secrets.json", a.id)), d.join("evenements.jsonl")] {
        cote_console += &std::fs::read_to_string(f).unwrap_or_default();
    }
    for (quoi, interdit) in [("clé privée de l'agent", cle_agent.trim()), ("valeur du secret", valeur), ("valeur du second secret", valeur2), ("mot de passe", mdp), ("code de connexion", code_connexion.as_str())] {
        assert!(!reponses.contains(interdit), "{quoi} dans une réponse de la console");
        assert!(!journal_console.contains(interdit), "{quoi} dans le journal de la console");
        assert!(!cote_console.contains(interdit), "{quoi} dans un fichier de la console");
    }
    assert!(journal_console.contains(&a.id), "les actions sont bien journalisées");
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_file(ch);
}

/// Page web malveillante ouverte dans le navigateur du propriétaire : elle ne connaît pas le jeton
/// (jamais envoyé au serveur dans une URL, jamais accepté ailleurs que dans l'en-tête X-Jeton), ne
/// peut pas se faire passer pour la console (Host, Origin), et la console ne lui ouvre aucun accès
/// entre origines (aucun en-tête CORS, pas d'affichage en cadre).
#[test]
fn page_malveillante_sans_prise_sur_la_console() {
    use std::sync::Arc;
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = serveur.server_addr().to_ip().unwrap().port();
    let (s2, h) = (serveur.clone(), rt.handle().clone());
    let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
    let fil = std::thread::spawn(move || servir(&s2, &Session::fixe("jeton-de-test"), h, k(1), k(2), None, None));
    let base = format!("http://127.0.0.1:{port}");
    let statut = |r: Result<ureq::Response, ureq::Error>| match r {
        Ok(r) => r.status(),
        Err(ureq::Error::Status(c, _)) => c,
        Err(e) => panic!("{e}"),
    };
    let geler = "{\"confirmation\":\"GELER\"}";
    // jeton ailleurs que dans l'en-tête : paramètre d'URL, cookie, Authorization : refusé
    assert_eq!(statut(ureq::get(&format!("{base}/api/securite?jeton=jeton-de-test&X-Jeton=jeton-de-test")).call()), 401);
    assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Cookie", "jeton=jeton-de-test; X-Jeton=jeton-de-test").call()), 401);
    assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Authorization", "Bearer jeton-de-test").call()), 401);
    // jeton presque juste (préfixe, suffixe, casse) : refusé
    for j in ["jeton-de-tes", "jeton-de-testX", "x jeton-de-test", "JETON-DE-TEST", ""] {
        assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("X-Jeton", j).call()), 401, "« {j} »");
    }
    // origines qui ne sont pas la console, même avec le bon jeton : action refusée
    for origine in ["null", "http://attaquant.example", &format!("http://127.0.0.1:{}", port + 1), &format!("https://127.0.0.1:{port}"), &format!("http://127.0.0.1:{port}.attaquant.example"), &format!("http://localhost.attaquant.example:{port}")] {
        assert_eq!(statut(ureq::post(&format!("{base}/api/geler")).set("X-Jeton", "jeton-de-test").set("Origin", origine).send_string(geler)), 403, "origine {origine}");
    }
    // noms d'hôte qui ne sont pas la console (DNS rebinding) : refusés avant tout, page comprise
    for hote in ["attaquant.example", &format!("attaquant.example:{port}"), &format!("127.0.0.1.attaquant.example:{port}"), "127.0.0.1", &format!("[::1]:{port}"), &format!("0.0.0.0:{port}")] {
        assert_eq!(statut(ureq::get(&format!("{base}/")).set("Host", hote).call()), 421, "hôte {hote}");
        assert_eq!(statut(ureq::get(&format!("{base}/api/securite")).set("Host", hote).set("X-Jeton", "jeton-de-test").call()), 421, "hôte {hote}");
    }
    // aucune ouverture entre origines : pas d'en-tête CORS, pré-vérification sans effet, pas de cadre
    let r = ureq::get(&format!("{base}/api/securite")).set("X-Jeton", "jeton-de-test").set("Origin", "http://attaquant.example").call().unwrap();
    assert!(r.headers_names().iter().all(|n| !n.to_ascii_lowercase().starts_with("access-control-")), "aucun en-tête CORS");
    assert_eq!(r.header("X-Frame-Options"), Some("DENY"));
    assert_eq!(r.header("Cache-Control"), Some("no-store"));
    let r = ureq::request("OPTIONS", &format!("{base}/api/geler")).set("Origin", "http://attaquant.example").set("Access-Control-Request-Method", "POST").set("Access-Control-Request-Headers", "x-jeton").call();
    match r {
        Ok(r) => panic!("pré-vérification acceptée : {}", r.status()),
        Err(ureq::Error::Status(c, r)) => {
            assert_eq!(c, 401);
            assert!(r.header("Access-Control-Allow-Origin").is_none() && r.header("Access-Control-Allow-Headers").is_none());
        }
        Err(e) => panic!("{e}"),
    }
    // la page elle-même ne contient pas le jeton et interdit tout chargement extérieur
    let page = ureq::get(&format!("{base}/")).call().unwrap();
    assert!(page.header("Content-Security-Policy").is_some_and(|c| c.contains("default-src 'none'") && c.contains("frame-ancestors 'none'") && c.contains("connect-src 'self'")));
    assert!(!page.into_string().unwrap().contains("jeton-de-test"));
    serveur.unblock();
    fil.join().unwrap();
}

/// R73 : le lien remis au navigateur (argument de commande, lisible par les autres utilisateurs
/// de l'ordinateur : `ps`, /proc) ne porte plus le jeton de session, mais un ticket à usage unique.
#[test]
fn r73_lien_remis_au_navigateur_sans_jeton_de_session() {
    let session = Session::nouvelle().unwrap();
    let jeton = session.jeton.lock().unwrap().clone();
    let lien = lien_de_session(PORT, &session).unwrap();
    assert!(!lien.contains(&jeton), "le lien passé en argument de commande contient le jeton de session");
    let ticket = lien.split("#ticket=").nth(1).expect("le lien porte un ticket");
    assert_eq!(ticket.len(), 64, "ticket de 256 bits");
    // le ticket s'échange une fois contre un jeton neuf ; le jeton d'avant l'échange ne vaut plus rien
    let nouveau = session.echanger(ticket).unwrap();
    assert!(nouveau != jeton && !lien.contains(&nouveau));
    assert!(session.jeton_ok(Some(nouveau.clone())) && !session.jeton_ok(Some(jeton)) && !session.jeton_ok(Some(ticket.into())) && !session.jeton_ok(None));
    assert_eq!(session.echanger(ticket), Err(TicketRefuse::DejaServi), "un ticket ne sert qu'une fois");
    assert_eq!(session.echanger(&"0".repeat(64)), Err(TicketRefuse::Inconnu));
    assert_eq!(session.echanger(""), Err(TicketRefuse::Inconnu));
    assert!(session.jeton_ok(Some(nouveau.clone())), "un échange refusé ne ferme pas la session en cours");
    // courte durée : passé deux minutes, le ticket est mort, et le dit
    let t0 = Instant::now();
    let vieux = session.ticket_a(t0).unwrap();
    assert_eq!(session.echanger_a(&vieux, t0 + TICKET_DUREE), Err(TicketRefuse::DejaServi));
    let frais = session.ticket_a(t0).unwrap();
    assert!(session.echanger_a(&frais, t0 + TICKET_DUREE - Duration::from_secs(1)).is_ok());
    // un nouveau lien ferme la session précédente (reprise en main si le lien a été intercepté)
    let suivant = session.echanger(&session.ticket().unwrap()).unwrap();
    assert!(session.jeton_ok(Some(suivant)) && !session.jeton_ok(Some(nouveau)));
    // pas d'accumulation : 8 tickets en attente au plus
    let lot: Vec<String> = (0..10).map(|_| session.ticket().unwrap()).collect();
    assert_eq!(session.echanger(&lot[0]), Err(TicketRefuse::Inconnu));
    assert!(session.echanger(&lot[9]).is_ok());
}

/// R73, de bout en bout par HTTP : la page échange le ticket (en-tête, jamais l'URL), une seule fois,
/// depuis la console seulement ; le ticket n'ouvre rien d'autre ; un second lien ferme la première session.
#[test]
fn r73_ticket_a_usage_unique_par_http() {
    use std::sync::Arc;
    let dossier = std::env::temp_dir().join(format!("plafond-r73-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    let fichiers = fichiers_compte(&dossier.to_string_lossy());
    let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = serveur.server_addr().to_ip().unwrap().port();
    let session = Arc::new(Session::nouvelle().unwrap());
    let (s2, se2) = (serveur.clone(), session.clone());
    let fil = std::thread::spawn(move || porte(&s2, &se2, &fichiers).map_err(|e| e.to_string()));
    let base = format!("http://127.0.0.1:{port}");
    let lire = |r: Result<ureq::Response, ureq::Error>| match r {
        Ok(r) => (r.status(), serde_json::from_str::<Value>(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null)),
        Err(ureq::Error::Status(c, r)) => (c, serde_json::from_str::<Value>(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null)),
        Err(e) => panic!("{e}"),
    };
    let echange = |ticket: &str| ureq::post(&format!("{base}/api/session")).set("X-Ticket", ticket);
    let etat = |jeton: &str| lire(ureq::get(&format!("{base}/api/compte/etat")).set("X-Jeton", jeton).call()).0;
    let ticket = session.ticket().unwrap();
    // le ticket n'est pas un jeton, et il ne passe ni par l'URL ni depuis une autre page ou un autre hôte
    assert_eq!(etat(&ticket), 401);
    assert_eq!(lire(ureq::post(&format!("{base}/api/session?ticket={ticket}&X-Ticket={ticket}")).call()).0, 401);
    assert_eq!(lire(ureq::get(&format!("{base}/api/session")).set("X-Ticket", &ticket).call()).0, 401);
    assert_eq!(lire(echange(&ticket).set("Origin", "http://attaquant.example").call()).0, 403);
    assert_eq!(lire(echange(&ticket).set("Host", "attaquant.example").call()).0, 421);
    // premier échange : le jeton de session ; il ouvre l'API
    let (c, r) = lire(echange(&ticket).call());
    assert_eq!(c, 200);
    let jeton = r["jeton"].as_str().unwrap().to_string();
    assert_eq!(etat(&jeton), 200);
    // second échange du même lien : refusé, avec un message qui dit quoi faire
    let (c, r) = lire(echange(&ticket).call());
    assert_eq!((c, r["motif"].as_str()), (410, Some("deja_servi")));
    assert!(r["erreur"].as_str().unwrap().contains("Entrée") && r["jeton"].is_null());
    assert_eq!(etat(&jeton), 200);
    let (c, r) = lire(echange(&"f".repeat(64)).call());
    assert_eq!((c, r["motif"].as_str()), (401, Some("inconnu")));
    // nouveau lien : nouvelle session, l'ancienne est fermée
    let (c, r) = lire(echange(&session.ticket().unwrap()).call());
    assert_eq!(c, 200);
    assert_eq!(etat(r["jeton"].as_str().unwrap()), 200);
    assert_eq!(etat(&jeton), 401);
    serveur.unblock();
    assert!(fil.join().unwrap().is_err());
    let _ = fs::remove_dir_all(&dossier);
}

/// Clés d'agent côté console : jamais en clair sur le disque quand le compte a un mot de passe,
/// et chiffrées par la clé du propriétaire (format v2). Agent principal chiffré dès la création du
/// compte ; clés d'une version précédente (en clair, ou chiffrées par le mot de passe : agent
/// principal et mandats) migrées à l'ouverture suivante, l'original effacé ; « Connecter l'agent »
/// remet toujours la bonne clé, avec le mot de passe déjà demandé (R72), sans autre question.
#[test]
fn cles_d_agent_chiffrees_sur_le_disque_de_la_console() {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let dossier = std::env::temp_dir().join(format!("plafond-cles-agent-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    let fichiers = fichiers_compte(&dossier.to_string_lossy());
    let defaut = fichiers.etat.clone();
    let mdp = "un mot de passe assez long";
    let ouvrir = |chemin: &str, corps: Value| {
        let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
        let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
        let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map_err(|e| e.to_string()));
        assert_eq!(poster(&base, chemin, corps).0, 200);
        fil.join().unwrap().unwrap()
    };
    let clair = |k: &Keypair| hex::encode(k.secret_bytes());
    let est_v2 = |chemin: &str| {
        let f = fs::read_to_string(chemin).unwrap();
        f.contains(cle::KDF_PROPRIETAIRE) && f.contains(cle::USAGE_AGENT) && !f.contains("argon2id")
    };
    // fichier d'une version précédente : clé d'agent chiffrée par le mot de passe (format v1)
    let ecrire_v1 = |chemin: &str, k: &Keypair, mot: &str| {
        let _ = fs::remove_file(chemin);
        let f = cle::EnveloppeMdp::avec_cout(mot, 19 * 1024, 2, 1).unwrap().chiffrer(k).unwrap();
        crate::prive::ecrire(std::path::Path::new(chemin), serde_json::to_string_pretty(&f).unwrap().as_bytes()).unwrap();
    };
    // 1. création du compte : la clé de l'agent principal est chiffrée d'emblée, en v2
    let (_, principal, enveloppe) = ouvrir("/api/compte/creer", json!({ "mot_de_passe": mdp, "confirmation": mdp }));
    let sur_disque = fs::read_to_string(&fichiers.agent).unwrap();
    assert!(!sur_disque.contains(&clair(&principal.cle)), "clé de l'agent principal en clair dans {}", fichiers.agent);
    assert!(est_v2(&fichiers.agent), "clé de l'agent principal chiffrée par la clé du propriétaire");
    // 2. nouveau mandat pendant la session : clé chiffrée sans redemander le mot de passe
    let a = agents::nouveau(&defaut, "Recherche", None, Some(&enveloppe)).unwrap();
    assert!(est_v2(&a.cle) && crate::prive::est_prive(std::path::Path::new(&a.cle)).unwrap());
    let p = agents::Principal::from(principal.cle);
    assert_eq!(agents::publique(&a, &p).unwrap().serialize().to_vec(), hex::decode(a.publique.as_ref().unwrap()).unwrap());
    assert_ne!(agents::cle(&a, &p).unwrap().public_key(), agents::publique(&a, &p).unwrap(), "les opérations du propriétaire n'ouvrent pas la clé");
    // 3. migration : fichiers d'une version précédente. Agent principal et un mandat en clair, un
    //    mandat chiffré par le mot de passe (v1), un autre par un ANCIEN mot de passe (illisible)
    let (ancien_principal, ancien_mandat) = (cle::nouvelle().unwrap(), cle::nouvelle().unwrap());
    fs::remove_file(&fichiers.agent).unwrap();
    fs::write(&fichiers.agent, clair(&ancien_principal)).unwrap();
    let b = agents::nouveau(&defaut, "Veille", None, None).unwrap();
    fs::remove_file(&b.cle).unwrap();
    fs::write(&b.cle, clair(&ancien_mandat)).unwrap();
    let v1 = agents::nouveau(&defaut, "Ancien format", None, None).unwrap();
    let cle_v1 = agents::cle(&v1, &p).unwrap();
    ecrire_v1(&v1.cle, &cle_v1, mdp);
    let perdu = agents::nouveau(&defaut, "Ancien mot de passe", None, None).unwrap();
    ecrire_v1(&perdu.cle, &agents::cle(&perdu, &p).unwrap(), "un mot de passe oublié");
    let fichier_perdu = fs::read_to_string(&perdu.cle).unwrap();
    // une migration interrompue juste avant le remplacement se termine à la lecture suivante
    let c = agents::nouveau(&defaut, "Interrompu", None, None).unwrap();
    let cle_c = agents::cle(&c, &p).unwrap();
    agents::ecrire_cle(std::path::Path::new(&format!("{}.chiffre", c.cle)), &cle_c, Some(&enveloppe)).unwrap();
    drop(enveloppe);
    // tout est migré à l'ouverture du compte (`porte`) : le mot de passe y est connu
    let (_, principal, enveloppe) = ouvrir("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }));
    assert_eq!(clair(&principal.cle), clair(&ancien_principal), "même agent principal après migration");
    assert!(est_v2(&fichiers.agent) && !fs::read_to_string(&fichiers.agent).unwrap().contains(&clair(&ancien_principal)), "clair de l'agent principal effacé");
    for (agent, cle_attendue) in [(&b, &ancien_mandat), (&c, &cle_c), (&v1, &cle_v1)] {
        assert!(est_v2(&agent.cle) && !fs::read_to_string(&agent.cle).unwrap().contains(&clair(cle_attendue)), "clé du mandat {} pas migrée", agent.nom);
        assert_eq!(clair(&agents::cle_privee(agent, None, Some(&enveloppe)).unwrap()), clair(cle_attendue), "clé du mandat {} changée", agent.nom);
        for suffixe in ["chiffre", "essai"] {
            assert!(!std::path::Path::new(&format!("{}.{suffixe}", agent.cle)).exists(), "pas de fichier intermédiaire laissé");
        }
        assert!(crate::prive::est_prive(std::path::Path::new(&agent.cle)).unwrap());
    }
    // le fichier chiffré sous un ancien mot de passe n'est ni migré ni abîmé ; message clair, pas de kit
    assert_eq!(fs::read_to_string(&perdu.cle).unwrap(), fichier_perdu);
    assert!(agents::cle_privee(&perdu, Some(mdp), Some(&enveloppe)).unwrap_err().to_string().contains("ancien format"));
    // agent principal à l'ancien format (v1) : migré à l'ouverture suivante, même clé
    ecrire_v1(&fichiers.agent, &ancien_principal, mdp);
    drop(enveloppe);
    let (_, principal, enveloppe) = ouvrir("/api/compte/ouvrir", json!({ "mot_de_passe": mdp }));
    assert_eq!(clair(&principal.cle), clair(&ancien_principal), "même agent principal après migration v1");
    assert!(est_v2(&fichiers.agent));
    // la console : une clé en clair apparue entre-temps est chiffrée dès son démarrage (`servir`)
    let d = agents::nouveau(&defaut, "Tardif", None, None).unwrap();
    let cle_d = agents::cle(&d, &p).unwrap();
    let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
    let (s2, ch, owner) = (serveur.clone(), fichiers.cle.clone(), cle::dechiffrer(&cle::lire(&fichiers.cle).unwrap(), mdp).unwrap());
    let fil = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        servir(&s2, &Session::fixe("jeton-de-test"), rt.handle().clone(), owner, principal, Some(ch), Some(enveloppe));
    });
    assert_eq!(poster(&base, "/api/connecter/preparer", json!({ "agent": b.id })).0, 403, "toujours le mot de passe (R72)");
    assert!(est_v2(&d.cle) && !fs::read_to_string(&d.cle).unwrap().contains(&clair(&cle_d)), "clé en clair non chiffrée au démarrage");
    let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": perdu.id, "mot_de_passe": mdp }));
    assert!(statut != 200 && r["erreur"].as_str().unwrap_or("").contains("ancien format"), "{statut} {r}");
    // le kit porte bien la clé d'origine d'un mandat migré (ici depuis l'ancien format v1)
    let (statut, r) = poster(&base, "/api/connecter/preparer", json!({ "agent": v1.id, "mot_de_passe": mdp }));
    assert_eq!(statut, 200, "{r}");
    let kit: connexion::Scelle = serde_json::from_value(r["kit"].clone()).unwrap();
    let installe = dossier.join("serveur-agent").to_string_lossy().into_owned();
    connexion::installer_demo(&kit, r["code"].as_str().unwrap(), &installe).unwrap();
    assert_eq!(fs::read_to_string(format!("{installe}/agent.key")).unwrap().trim(), clair(&cle_v1));
    // aucun fichier de la console ne contient une clé d'agent en clair
    let mut tout = String::new();
    for f in fs::read_dir(&dossier).unwrap().chain(fs::read_dir(dossier.join("agents")).unwrap()).filter_map(|e| e.ok()).filter(|e| e.path().is_file()) {
        tout += &fs::read_to_string(f.path()).unwrap_or_default();
    }
    for k in [&ancien_principal, &ancien_mandat, &cle_c, &cle_v1, &cle_d] {
        assert!(!tout.contains(&clair(k)), "clé d'agent en clair restée sur le disque de la console");
    }
    // un autre propriétaire n'ouvre pas la clé d'un mandat, quel que soit le mot de passe
    let f: cle::Fichier = serde_json::from_str(&fs::read_to_string(&c.cle).unwrap()).unwrap();
    let intrus = cle::Enveloppe::du_proprietaire(&cle::nouvelle().unwrap());
    assert!(cle::ouvrir_cle_agent(&f, Some(mdp), Some(&intrus)).is_err());
    assert!(cle::ouvrir_cle_agent(&f, Some(mdp), None).is_err());
    serveur.unblock();
    fil.join().unwrap();
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let _ = fs::remove_dir_all(&dossier);
}

/// R66 : la confirmation de sauvegarde (mot de passe seul) ne doit pas servir d'oracle pour
/// deviner la phrase mot par mot : trois positions DISTINCTES exigées, échecs comptés.
#[test]
fn r66_confirmation_de_sauvegarde_sans_oracle() {
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, phrase, _, ch) = console_avec_cle("r66", true);
    // un seul mot juste, répété trois fois à la même position : refusé (sinon 2048 essais par mot)
    let (statut, _) = poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [0, 0, 0], "mots": [phrase[0], phrase[0], phrase[0]] }));
    assert_eq!(statut, 400, "positions répétées : refus");
    assert!(!lire_compte(Some(&ch)).sauvegarde_faite);
    // les mauvais essais sont comptés : verrouillage après 5 échecs
    let mut statuts = Vec::new();
    for _ in 0..6 {
        statuts.push(poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [0, 1, 2], "mots": ["zoo", "zoo", "zoo"] })).0);
    }
    assert_eq!(statuts.last(), Some(&429), "essais illimités sur les mots de la phrase : {statuts:?}");
    serveur.unblock();
    fil.join().unwrap();
    for f in [ch.clone(), chemin_compte(&ch)] {
        let _ = std::fs::remove_file(f);
    }
}

/// R66 (suite) : trois positions distinctes et les bons mots : la sauvegarde est confirmée.
#[test]
fn r66_confirmation_de_sauvegarde_legitime() {
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, phrase, _, ch) = console_avec_cle("r66b", false);
    let (statut, corps) = poster(&base, "/api/recuperation/confirmer", json!({ "mot_de_passe": mdp, "positions": [3, 11, 23], "mots": [phrase[3], format!(" {} ", phrase[11].to_uppercase()), phrase[23]] }));
    assert_eq!(statut, 200, "{corps}");
    assert!(lire_compte(Some(&ch)).sauvegarde_faite);
    serveur.unblock();
    fil.join().unwrap();
    for f in [ch.clone(), chemin_compte(&ch)] {
        let _ = std::fs::remove_file(f);
    }
}

/// R67 : les échecs de code à 6 chiffres ne doivent pas être remis à zéro par une action au mot
/// de passe seul (sinon : 4 codes faux, 1 action sans code, 4 codes faux… sans jamais de verrou).
#[test]
fn r67_essais_de_code_non_remis_a_zero_par_le_mot_de_passe_seul() {
    let mdp = "le bon mot de passe";
    let mut c = cle::nouveau_coffret().unwrap();
    let owner = cle::cle_du_coffret(&c).unwrap();
    let secret = vec![6u8; 20];
    c.totp = Some(zeroize::Zeroizing::new(secret.clone()));
    let chemin = std::env::temp_dir().join(format!("cle-r67-{}.json", std::process::id()));
    let ch = chemin.to_str().unwrap();
    let _ = std::fs::remove_file(ch);
    cle::ecrire(ch, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
    let p = double_auth::maintenant() / 30;
    let faux = (0..1_000_000u32).find(|n| (p.saturating_sub(2)..=p + 2).all(|q| double_auth::code(&secret, q) != *n)).unwrap();
    let faux = format!("{faux:06}");
    let mut g = Garde::neuve();
    let mut essais_de_code = 0;
    for _ in 0..3 {
        for _ in 0..4 {
            if g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": faux }), true).is_err() && g.verrou.is_none() {
                essais_de_code += 1;
            }
        }
        let _ = g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp }), false); // action au mot de passe seul
    }
    assert!(g.verrou.is_some(), "12 codes faux sans verrouillage");
    assert!(essais_de_code <= 5, "au plus 5 essais de code avant le verrou, obtenu {essais_de_code}");
    // les verrous successifs s'allongent (essais de code seulement) : 1 min, puis 2 min…
    let premier = g.verrou.unwrap();
    g.verrou = None;
    for _ in 0..5 {
        let _ = g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": faux }), true);
    }
    assert!(g.verrou.is_some_and(|v| v > premier && v.duration_since(Instant::now()) >= Duration::from_secs(100)), "le deuxième verrou dure au moins 2 minutes");
    // un bon code remet les compteurs à zéro
    g.verrou = None;
    let bon = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    assert!(g.ouvrir(Some(ch), &owner, &json!({ "mot_de_passe": mdp, "code": bon }), true).is_ok());
    assert_eq!((g.echecs_code, g.verrous_code), (0, 0));
    let _ = std::fs::remove_file(ch);
}

#[test]
fn mandat_finance_par_budget_fois_duree() {
    let v = |j: i64| json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": j });
    // 20 par jour pendant 30 jours : 600 alloués, perte maximale garantie du mandat = 600
    let (r, d) = regles_mandat(&v(30)).unwrap();
    assert_eq!((r.depot, d), (60_000_000_000, Some(30)));
    assert_eq!(regles_json(&r)["perte_max_mandat_sompi"], 60_000_000_000u64);
    // budget hebdomadaire sur 10 jours : 2 semaines entamées
    let mut w = v(10);
    w["periode_daa"] = json!(7 * crate::JOUR_DAA);
    assert_eq!(regles_mandat(&w).unwrap().0.depot, 4_000_000_000);
    // sans durée : une période, comme avant
    assert_eq!(regles_mandat(&v(0)).unwrap(), (crate::Regles::calculer(2_000_000_000, crate::JOUR_DAA, 200_000_000).unwrap(), None));
    assert!(regles_mandat(&v(400)).is_err());
}

/// Adresse de retour d'un nouveau mandat : chaque situation a ses contrôles, refaits côté serveur.
#[test]
fn adresse_de_retour_selon_la_situation() {
    use kaspa_addresses::{Address, Prefix, Version};
    let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
    let adr = |b: u8| Address::new(Prefix::Testnet, Version::PubKey, &k(b).x_only_public_key().0.serialize()).to_string();
    let (tresorerie, a) = (adr(1), adr(11));
    // Ancien appel, sans situation : vide = trésorerie, sinon adresse validée.
    assert_eq!(retour_du_mandat(&json!({}), &tresorerie).unwrap(), None);
    assert_eq!(retour_du_mandat(&json!({ "retour": a }), &tresorerie).unwrap(), Some(a.clone()));
    // Portefeuille : il faut avoir confirmé l'adresse affichée ; une signature fournie doit être juste.
    assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a }), &tresorerie).is_err());
    assert_eq!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a, "retour_verifiee": true }), &tresorerie).unwrap(), Some(a.clone()));
    assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a, "retour_verifiee": true, "retour_signature": "00" }), &tresorerie).is_err());
    assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": "", "retour_verifiee": true }), &tresorerie).is_err());
    assert!(retour_du_mandat(&json!({ "retour_profil": "portefeuille", "retour": a.replace("kaspatest:", "kaspa:"), "retour_verifiee": true }), &tresorerie).is_err());
    // Plateforme : double saisie identique et avertissement lu.
    let plateforme = |conf: &str, lu: bool| retour_du_mandat(&json!({ "retour_profil": "plateforme", "retour": a, "retour_confirmation": conf, "retour_avertissement_lu": lu }), &tresorerie);
    assert!(plateforme(&adr(12), true).is_err() && plateforme(&a, false).is_err() && plateforme("", true).is_err());
    assert_eq!(plateforme(&a, true).unwrap(), Some(a.clone()));
    // Je n'ai rien : seule l'adresse vérifiée par la ressaisie des 24 mots est acceptée.
    *RETOUR_CONFIRME.lock().unwrap() = None;
    assert!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).is_err());
    *RETOUR_CONFIRME.lock().unwrap() = Some(adr(12));
    assert!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).is_err(), "une autre adresse que celle vérifiée");
    *RETOUR_CONFIRME.lock().unwrap() = Some(a.clone());
    assert_eq!(retour_du_mandat(&json!({ "retour_profil": "nouveau", "retour": a }), &tresorerie).unwrap(), Some(a));
    *RETOUR_CONFIRME.lock().unwrap() = None;
    assert!(retour_du_mandat(&json!({ "retour_profil": "inconnu", "retour": adr(11) }), &tresorerie).is_err());
    // Ordre de l'écran de création : téléphone (recommandé) d'abord, plateforme, puis la
    // création locale présentée comme solution de secours, chacune avec sa raison.
    let pos = |motif: &str| PAGE.find(motif).unwrap_or_else(|| panic!("absent de la page : {motif}"));
    let (a, b, c) = (pos(r#"name="a-profil" value="portefeuille""#), pos(r#"name="a-profil" value="plateforme""#), pos(r#"name="a-profil" value="nouveau""#));
    assert!(a < b && b < c, "ordre des situations : portefeuille, plateforme, nouveau");
    assert_eq!(crate::retour::ORDRE, [crate::retour::Profil::Portefeuille, crate::retour::Profil::Plateforme, crate::retour::Profil::Nouveau]);
    let premier = &PAGE[a..b];
    assert!(premier.contains("Recommandé") && premier.contains("téléphone") && premier.contains("Kaspium") && premier.contains(crate::retour::POURQUOI_TELEPHONE), "le téléphone est recommandé en premier, avec sa raison");
    assert!(PAGE[c..c + 600].contains("Solution de secours") && PAGE[c..c + 600].contains("Plus exposé"), "la création locale est présentée comme un secours");
    assert!(crate::retour::Profil::Portefeuille.titre().starts_with("Recommandé") && crate::retour::Profil::Nouveau.titre().starts_with("Solution de secours"));
    // La phrase de secours n'est jamais écrite : ni la page ni le serveur ne la mettent dans un stockage.
    assert!(!PAGE.contains("localStorage") || !PAGE.contains("rt-phrase\",localStorage"), "la page ne range pas la phrase");
    let source = include_str!("console.rs");
    let generer = &source[source.find("(\"POST\", \"/api/retour/generer\")").unwrap()..source.find("(\"POST\", \"/api/retour/confirmer\")").unwrap()];
    assert!(!generer.contains("fs::") && !generer.contains("enregistrer") && generer.matches("journal(").count() == 1 && !generer[generer.find("journal(").unwrap()..generer.find("json_rep(200").unwrap()].contains("phrase.as"), "la phrase ne va ni sur disque ni au journal");
}

/// Création d'un mandat : le capital bloqué est dit, comparé à la trésorerie, et un montant de
/// départ plus petit (rechargé ensuite) est possible sans toucher au contrat.
#[test]
fn capital_bloque_et_montant_de_depart() {
    let v = |j: i64| json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": j });
    // 20 par jour pendant 30 jours : 600 bloqués
    let (r, _, capital) = regles_mandat_capital(&v(30)).unwrap();
    assert_eq!((r.depot, capital), (60_000_000_000, 60_000_000_000));
    // moins au départ : entre une période de budget et le capital de la durée
    let mut w = v(30);
    w["depot_sompi"] = json!(6_000_000_000u64);
    let (r, d, capital) = regles_mandat_capital(&w).unwrap();
    assert_eq!((r.depot, d, capital), (6_000_000_000, Some(30), 60_000_000_000));
    assert_eq!((r.capacite, r.recharge_daa, r.budget), regles_mandat(&v(30)).map(|(r, _)| (r.capacite, r.recharge_daa, r.budget)).unwrap(), "mêmes règles du contrat, seul le montant de départ change");
    w["depot_sompi"] = json!(1_000_000_000u64);
    assert!(regles_mandat_capital(&w).is_err(), "moins d'une période de budget : refusé");
    w["depot_sompi"] = json!(60_000_000_001u64);
    assert!(regles_mandat_capital(&w).is_err(), "plus que le capital de la durée : refusé");
    w["depot_sompi"] = json!("beaucoup");
    assert!(regles_mandat_capital(&w).is_err());
    // la trésorerie suffit-elle ? (marge de frais comprise)
    assert!(capital_tient(60_000_000_000, 60_000_000_000 + MARGE_FRAIS));
    assert!(!capital_tient(60_000_000_000, 60_000_000_000));
    assert!(!capital_tient(60_000_000_000, 10_000_000_000), "1 000/jour × 30 j avec une petite trésorerie : refusé");
    // proposition qui tient : un nombre entier de jours de budget
    assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 10_000_000_000), Some(8_000_000_000));
    assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 100_000_000_000), Some(60_000_000_000), "jamais plus que le capital");
    assert_eq!(depot_qui_tient(2_000_000_000, 2_000_000_000, 60_000_000_000, 1_000_000_000), None, "même une période ne tient pas");
    // conseil : peu au départ (trois périodes), jamais plus que ce qui tient, jamais moins que le minimum
    assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 100_000_000_000), Some(6_000_000_000));
    assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 5_000_000_000), Some(4_000_000_000));
    assert_eq!(depot_conseille(2_000_000_000, 2_000_000_000, 60_000_000_000, 1_000_000_000), None);
    assert!(refus_capital(60_000_000_000, 10_000_000_000, Some(8_000_000_000)).contains("Ajouter"));
}

/// Mouvements d'un coffre : une reprise vers l'adresse de retour n'est jamais un achat de
/// l'agent ; dépôts versés, ajouts et ouverture ont chacun leur nom.
#[test]
fn mouvements_classes_par_genre() {
    use crate::coffre::{AchatVu, Apport, EtatCoeur};
    let tx = |b: u8| hex::encode([b; 32]);
    let e = EtatCoeur { lignee: None, genese: None, sas_max_frais: None, attestation: None, version: crate::coffre::VERSION.into(), retour: Some("kaspatest:retour".into()), capacite: 1, periode: 1, agent: String::new(), cree_daa: 0,
        apports: vec![Apport { txid: tx(1), sompi: 500, daa: 0 }, Apport { txid: tx(1), sompi: 500, daa: 0 }, Apport { txid: tx(4), sompi: 300, daa: 40 }, Apport { txid: tx(5), sompi: 200, daa: 50 }],
        vues: vec![],
        // ancienne lecture : la reprise 3 avait été notée comme un achat
        achats: vec![AchatVu { txid: tx(2), sompi: 100, daa: 20, ..Default::default() }, AchatVu { txid: tx(3), sompi: 250, daa: 30, ..Default::default() }],
        retraits: vec![Apport { txid: tx(3), sompi: 250, daa: 30 }],
        versements: vec![tx(5)], ages_remis: vec![], destinataire: None };
    let m = mouvements(&e);
    let genre = |t: &str| m.iter().filter(|x| x["txid"] == t).map(|x| x["genre"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(genre(&tx(2)), ["achat"]);
    assert_eq!(genre(&tx(3)), ["reprise"], "la reprise n'apparaît plus comme un achat");
    assert_eq!(genre(&tx(1)), ["ouverture"], "les pièces de la création forment un seul mouvement");
    assert_eq!(m.iter().find(|x| x["txid"] == tx(1)).unwrap()["montant_sompi"], 1_000);
    assert_eq!(genre(&tx(4)), ["apport"]);
    assert_eq!(genre(&tx(5)), ["depot_verse"]);
    assert_eq!(m.iter().find(|x| x["genre"] == "reprise").unwrap()["destinataire"], "kaspatest:retour");
    assert_eq!(m.iter().filter(|x| x["genre"] == "achat").count(), 1);
    assert!(m.windows(2).all(|w| w[0]["instant_daa"].as_u64() >= w[1]["instant_daa"].as_u64()), "plus récents d'abord");
}

/// Fermer est définitif : la fiche dit quand et où tout est revenu, et le coffre ne se rouvre pas.
#[test]
fn coffre_ferme_definitivement() {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let d = std::env::temp_dir().join(format!("console-ferme-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let defaut = d.join("etat-coffre.json").to_string_lossy().into_owned();
    let a = agents::nouveau(&defaut, "Recherche", None, None).unwrap();
    let ouvert = agents::nouveau(&defaut, "Support", None, None).unwrap();
    assert!(fermeture_json(&a, "kaspatest:tresorerie").is_none(), "jamais ouvert : pas fermé");
    // ancienne fermeture, avant le mémo : l'archive laissée par la fermeture suffit
    let archive = format!("{}.ferme-0123456789ab.json", a.etat.trim_end_matches(".json"));
    std::fs::write(&archive, "{}").unwrap();
    let f = fermeture_json(&a, "kaspatest:tresorerie").unwrap();
    assert!(f["le"].as_u64().unwrap() > 0);
    assert_eq!(f["retour"], "kaspatest:tresorerie");
    // fermeture faite par la console : date, adresse de retour, preuves
    noter_fermeture(&defaut, &a, &format!("{},{}", "ab".repeat(32), "pas-une-transaction"), "kaspatest:tresorerie", false);
    let a = agents::charger(&defaut).into_iter().find(|x| x.id == a.id).unwrap();
    let f = fermeture_json(&a, "kaspatest:tresorerie").unwrap();
    assert_eq!(f["transactions"], json!(["ab".repeat(32)]));
    assert!(f["preuves"][0].as_str().unwrap().contains(&"ab".repeat(32)));
    assert_eq!(f["historique"][0]["genre"], "fermeture");
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
    let (base, serveur, fil, _, _, ch) = demarrer_console_avec_cle("ferme", false);
    let (statut, r) = poster(&base, "/api/creer", json!({ "agent": a.id, "confirmation": "CREER" }));
    assert_eq!((statut, r["motif"].as_str()), (409, Some("ferme")), "un coffre fermé ne se rouvre pas : {r}");
    // l'aperçu des règles dit ce qui sera bloqué dès la création, sans réseau
    let (statut, r) = poster(&base, "/api/regles", json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": 7 }));
    assert_eq!(statut, 200, "{r}");
    assert_eq!((r["capital_duree_sompi"].as_u64(), r["depot_minimum_sompi"].as_u64(), r["capital_alloue_sompi"].as_u64()), (Some(14_000_000_000), Some(2_000_000_000), Some(14_000_000_000)));
    let (statut, r) = poster(&base, "/api/regles", json!({ "budget_sompi": 2_000_000_000i64, "periode_daa": crate::JOUR_DAA, "plafond_sompi": 200_000_000i64, "duree_jours": 7, "depot_sompi": 4_000_000_000u64 }));
    assert_eq!((statut, r["capital_alloue_sompi"].as_u64()), (200, Some(4_000_000_000)));
    let _ = ouvert;
    serveur.unblock();
    fil.join().unwrap();
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let _ = std::fs::remove_file(ch);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn page_sans_ressource_externe() {
    // aucune ressource tierce : la politique CSP de la console l'interdirait de toute façon
    for motif in ["<script src", "<link ", "http://", "https://fonts", "cdn."] {
        assert!(!PAGE.contains(motif), "ressource externe dans la page : {motif}");
    }
    // choix produit : l'unité du réseau n'apparaît jamais à l'écran (requêtes et devises)
    // seule exception : la liste des cryptos proposées au paiement (Kaspa y figure comme les autres)
    for ligne in PAGE.lines().filter(|l| l.contains("KAS")) {
        assert!(ligne.contains("const CRYPTOS"), "unité du réseau hors de la liste des cryptos : {ligne}");
    }
    assert_eq!(PAGE.matches("KAS").count(), 1);
}

// ---------------------------------------------------------------------------------------------
// Test d'intrusion de la console, 29 novembre 2026 (spec/red-team/intrusion-console-2026-11-29.md)
// ---------------------------------------------------------------------------------------------

/// Console de test sans fichier de clé (jeton fixe), sur un port libre.
fn console_simple() -> (String, u16, std::sync::Arc<tiny_http::Server>, std::thread::JoinHandle<()>) {
    use std::sync::Arc;
    let serveur = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = serveur.server_addr().to_ip().unwrap().port();
    let s2 = serveur.clone();
    let fil = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let k = |b: u8| Keypair::from_seckey_slice(secp256k1::SECP256K1, &[b; 32]).unwrap();
        servir(&s2, &Session::fixe("jeton-de-test"), rt.handle().clone(), k(1), k(2), None, None)
    });
    (format!("http://127.0.0.1:{port}"), port, serveur, fil)
}

fn page_servie(base: &str, secondes: u64) -> bool {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(secondes)).build().get(&format!("{base}/")).call().is_ok_and(|r| r.status() == 200)
}

/// P1 : une requête qui annonce un corps (Content-Length) sans jamais l'envoyer, SANS jeton, ne doit
/// pas figer la console : l'arrêt d'urgence doit rester joignable.
#[test]
fn p1_corps_annonce_jamais_envoye_ne_fige_pas_la_console() {
    use std::io::Write;
    let (base, port, serveur, fil) = console_simple();
    assert!(page_servie(&base, 5));
    let mut muet = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    muet.write_all(format!("POST /api/geler HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 4096\r\n\r\n").as_bytes()).unwrap();
    std::thread::sleep(Duration::from_millis(400));
    let vivante = page_servie(&base, 4);
    drop(muet);
    serveur.unblock();
    fil.join().unwrap();
    assert!(vivante, "une requête sans jeton, au corps annoncé mais jamais envoyé, fige la console");
}

/// P1 (suite) : corps trop gros refusé sans être gardé ; corps énorme annoncé puis connexion
/// coupée ; client qui demande la page (270 Ko) et ne la lit jamais : la console répond toujours.
#[test]
fn p1_corps_demesure_et_client_qui_ne_lit_pas() {
    use std::io::Write;
    let (base, port, serveur, fil) = console_simple();
    let mut ouverts = Vec::new();
    // vingt clients demandent la page et ne lisent rien
    for _ in 0..20 {
        let mut c = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.write_all(format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").as_bytes()).unwrap();
        ouverts.push(c);
    }
    // corps annoncé de 40 Mo, quelques octets envoyés, puis plus rien ; un autre coupe aussitôt
    for couper in [false, true] {
        let mut c = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.write_all(format!("POST /api/session HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 40000000\r\n\r\n{{\"a\":").as_bytes()).unwrap();
        if !couper {
            ouverts.push(c);
        }
    }
    std::thread::sleep(Duration::from_millis(400));
    let vivante = page_servie(&base, 4);
    // avec le bon jeton : un corps de plus de 16 Kio est refusé (413) ; juste en dessous, il est lu
    let (trop, _) = poster(&base, "/api/regles", json!({ "bourrage": "x".repeat(17_000) }));
    let (lu, rep) = poster(&base, "/api/regles", json!({ "bourrage": "x".repeat(15_000) }));
    drop(ouverts);
    serveur.unblock();
    fil.join().unwrap();
    assert!(vivante, "console figée par des clients muets ou qui ne lisent pas");
    assert_eq!(trop, 413);
    assert_eq!(lu, 400, "corps de 15 Ko lu en entier, puis refusé pour son contenu : {rep}");
}

/// P2 : sur un compte protégé, créer un mandat dont l'adresse de retour est hors de cet ordinateur
/// (puis le fermer) revient à envoyer la trésorerie à cette adresse. Le lien de session seul ne
/// doit pas y suffire : mot de passe et code exigés, comme pour « Envoyer » ; sinon rien n'est créé.
#[test]
fn p2_mandat_a_retour_exterieur_exige_mot_de_passe_et_code() {
    use kaspa_addresses::{Address, Prefix, Version};
    let mdp = "le bon mot de passe";
    let (base, serveur, fil, _, secret, ch) = console_avec_cle("p2", true);
    let registre = std::env::temp_dir().join(format!("plafond-etat-vide-p2-{}", std::process::id())).join("etat-coffre.json");
    let inscrits = || agents::charger(&registre.to_string_lossy()).len();
    let avant = inscrits();
    let k = Keypair::from_seckey_slice(secp256k1::SECP256K1, &[11; 32]).unwrap();
    let voleur = Address::new(Prefix::Testnet, Version::PubKey, &k.x_only_public_key().0.serialize()).to_string();
    let regles = json!({ "nom": "mandat", "confirmation": "CREER", "budget_sompi": 100_000_000u64, "periode_daa": 864_000, "plafond_sompi": 20_000_000 });
    let avec = |extra: Value| {
        let mut m = regles.clone();
        fusion(&mut m, &extra);
        m
    };
    // les trois façons de donner une adresse de retour extérieure, avec le seul jeton de session
    let formes = [
        json!({ "retour": voleur }),
        json!({ "retour_profil": "portefeuille", "retour": voleur, "retour_verifiee": true }),
        json!({ "retour_profil": "plateforme", "retour": voleur, "retour_confirmation": voleur, "retour_avertissement_lu": true }),
    ];
    for f in &formes {
        let (statut, rep) = poster(&base, "/api/agents", avec(f.clone()));
        assert_eq!(statut, 403, "mandat à retour extérieur créé sans mot de passe : {rep}");
        assert!(rep["agent"].is_null());
    }
    let (statut, _) = poster(&base, "/api/agents", avec(json!({ "retour": voleur, "mot_de_passe": "un mauvais mot de passe" })));
    assert_eq!(statut, 403);
    let (statut, rep) = poster(&base, "/api/agents", avec(json!({ "retour": voleur, "mot_de_passe": mdp })));
    assert_eq!(statut, 403, "double authentification active : le mot de passe seul ne suffit pas ({rep})");
    assert_eq!(inscrits(), avant, "un refus n'inscrit aucun mandat");
    // identification complète : le contrôle est passé (le refus suivant vient des règles, volontairement absentes)
    let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
    let (statut, rep) = poster(&base, "/api/agents", json!({ "nom": "mandat", "confirmation": "CREER", "retour": voleur, "mot_de_passe": mdp, "code": code }));
    assert_eq!(statut, 400, "{rep}");
    assert!(rep["erreur"].as_str().unwrap_or("").contains("budget"), "{rep}");
    // retour vers la trésorerie (ou le portefeuille de retour de test, gardé ici) : rien de plus à demander
    let tresorerie = ureq::get(&format!("{base}/api/securite")).set("X-Jeton", "jeton-de-test").call().unwrap().into_string().ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap()["adresse"].as_str().unwrap().to_string();
    assert!(!retour_hors_ordinateur(&json!({}), &tresorerie) && !retour_hors_ordinateur(&json!({ "retour": tresorerie }), &tresorerie));
    assert!(retour_hors_ordinateur(&json!({ "retour": voleur }), &tresorerie));
    *RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(voleur.clone());
    let local = retour_hors_ordinateur(&json!({ "retour": voleur }), &tresorerie);
    *RETOUR_TEST.lock().unwrap_or_else(|e| e.into_inner()) = None;
    assert!(!local, "le portefeuille de retour de test est sur cet ordinateur");
    for corps in [json!({ "nom": "mandat", "confirmation": "CREER" }), json!({ "nom": "mandat", "confirmation": "CREER", "retour": tresorerie })] {
        let (statut, rep) = poster(&base, "/api/agents", corps);
        assert_eq!(statut, 400, "{rep}");
        assert!(rep["erreur"].as_str().unwrap_or("").contains("budget"), "sans adresse extérieure, pas de mot de passe demandé : {rep}");
    }
    // la page demande le mot de passe et l'envoie avec la création
    assert!(PAGE.contains(r#"id="a-mdp""#) && PAGE.contains(r#"id="a-code""#) && PAGE.contains("mot_de_passe:$(\"a-mdp\").value,code:$(\"a-code\").value"));
    serveur.unblock();
    fil.join().unwrap();
    let _ = std::fs::remove_file(ch);
}

/// Injection dans la page : aucune donnée venue d'ailleurs n'est interprétée comme du HTML ou du
/// script. La page n'utilise aucun point d'entrée qui interprète du texte (innerHTML, document.write,
/// eval…) ; les liens vers l'extérieur sont en https et ouverts sans accès à la console (noopener).
#[test]
fn page_sans_point_d_injection() {
    for motif in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function", "srcdoc", "javascript:", "setTimeout(\"", "setInterval(\""] {
        assert!(!PAGE.contains(motif), "point d'injection possible dans la page : {motif}");
    }
    assert!(PAGE.contains(r#"function lien(url,txt){const a=document.createElement("a");if(/^https:\/\//.test(url))a.href=url;a.textContent=txt;a.target="_blank";a.rel="noopener noreferrer";return a}"#), "liens : https seulement, sans accès à la fenêtre de la console");
    // (le troisième « target » est celui de la fonction `lien`, vérifiée juste au-dessus)
    assert_eq!(PAGE.matches("target=\"_blank\"").count(), PAGE.matches("target=\"_blank\" rel=\"noopener").count() + 1, "lien externe sans noopener");
    assert!(explorer("x").starts_with("https://"));
}

// ---------------------------------------------------------------------------------------------
// Suite du test d'intrusion (constats faibles P9 à P22, 29-30 novembre 2026)
// ---------------------------------------------------------------------------------------------

/// P9 : le journal de la console (adresses, montants, identifiants de mandat) va dans le dossier du
/// compte, jamais dans le dossier de lancement, et il n'est lisible que par l'utilisateur, y compris
/// après avoir été raccourci (copie puis renommage) et s'il avait été laissé ouvert avant.
#[test]
fn p9_journal_de_la_console_prive_dans_le_dossier_du_compte() {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let d = std::env::temp_dir().join(format!("plafond-p9-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(d.join("etat-coffre.json").to_string_lossy().into_owned());
    let marque = format!("p9-{}", std::process::id());
    journal(json!({ "essai": marque }));
    let chemin = d.join("console-journal.jsonl");
    let ecrit = fs::read_to_string(&chemin).unwrap_or_default();
    let prive_cree = crate::prive::est_prive(&chemin).unwrap_or(false);
    let droits_cree = crate::prive::droits(&chemin);
    // assez de lignes pour dépasser 1 Mo : le journal est raccourci
    let long = "x".repeat(2000);
    for _ in 0..600 {
        journal(json!({ "bourrage": long }));
    }
    let taille = fs::metadata(&chemin).map(|m| m.len()).unwrap_or(0);
    let prive_raccourci = crate::prive::est_prive(&chemin).unwrap_or(false);
    // un journal laissé lisible par tous (version précédente) est restreint à la ligne suivante
    #[cfg(unix)]
    let restreint = {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&chemin, fs::Permissions::from_mode(0o644));
        journal(json!({ "essai": "après" }));
        crate::prive::est_prive(&chemin).unwrap_or(false)
    };
    #[cfg(not(unix))]
    let restreint = true;
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let _ = fs::remove_dir_all(&d);
    assert!(ecrit.contains(&marque), "le journal n'est pas dans le dossier du compte");
    assert!(prive_cree, "journal créé lisible par les autres : {droits_cree}");
    assert!(taille <= crate::sobriete::JOURNAL_MAX, "journal non raccourci : {taille} octets");
    assert!(prive_raccourci, "journal raccourci devenu lisible par les autres");
    assert!(restreint, "journal laissé lisible par les autres non restreint");
}

/// P11 : la console n'écoute que sur 127.0.0.1. Le nom « localhost » (qui peut désigner [::1], où un
/// autre programme de la machine peut écouter sur le même port) n'est accepté ni comme hôte ni comme
/// origine, ni pour échanger le ticket du lien, ni pour une action.
#[test]
fn p11_localhost_ni_hote_ni_origine() {
    let (base, port, serveur, fil) = console_simple();
    let statut = |r: Result<ureq::Response, ureq::Error>| match r {
        Ok(r) => r.status(),
        Err(ureq::Error::Status(c, _)) => c,
        Err(e) => panic!("{e}"),
    };
    let localhost = format!("localhost:{port}");
    let page = statut(ureq::get(&format!("{base}/")).set("Host", &localhost).call());
    let api = statut(ureq::get(&format!("{base}/api/securite")).set("Host", &localhost).set("X-Jeton", "jeton-de-test").call());
    let origine = format!("http://localhost:{port}");
    let action = statut(ureq::post(&format!("{base}/api/regles")).set("X-Jeton", "jeton-de-test").set("Origin", &origine).send_string("{}"));
    let echange = statut(ureq::post(&format!("{base}/api/session")).set("Origin", &origine).set("X-Ticket", "t").call());
    // la console elle-même reste joignable par son adresse
    let normale = statut(ureq::get(&format!("{base}/")).call());
    serveur.unblock();
    fil.join().unwrap();
    assert_eq!((page, api), (421, 421), "« localhost » accepté comme hôte");
    assert_eq!((action, echange), (403, 403), "« http://localhost » accepté comme origine");
    assert_eq!(normale, 200);
}

/// P12 : le script de la page n'est autorisé que par son empreinte (CSP), sans `'unsafe-inline'` :
/// un script injecté ne s'exécuterait pas. La page n'a qu'un script, sans source extérieure, et
/// aucun gestionnaire d'événement écrit dans le HTML (que l'empreinte n'autoriserait pas).
#[test]
fn p12_script_autorise_par_son_empreinte_seulement() {
    use base64::Engine;
    use sha2::Digest;
    let (base, _, serveur, fil) = console_simple();
    let r = ureq::get(&format!("{base}/")).call().unwrap();
    let csp = r.header("Content-Security-Policy").unwrap_or("").to_string();
    let servie = r.into_string().unwrap();
    serveur.unblock();
    fil.join().unwrap();
    let script_src = csp.split(';').map(str::trim).find(|d| d.starts_with("script-src")).unwrap_or("").to_string();
    assert!(!script_src.contains("unsafe-inline") && !script_src.contains("unsafe-eval"), "scripts en ligne permis : {script_src}");
    assert_eq!(servie.matches("<script").count(), 1, "un seul script dans la page");
    let script = servie.split_once("<script>").unwrap().1.split_once("</script>").unwrap().0.replace("\r\n", "\n");
    let empreinte = base64::engine::general_purpose::STANDARD.encode(sha2::Sha256::digest(script.as_bytes()));
    assert_eq!(script_src, format!("script-src 'sha256-{empreinte}'"), "empreinte du script de la page");
    let html = servie.split_once("<script>").unwrap().0;
    let gestionnaire = attribut_on(html);
    assert!(gestionnaire.is_none(), "gestionnaire d'événement dans le HTML, bloqué par la CSP : {gestionnaire:?}");
}

/// Premier attribut ` onxxx=` trouvé dans un morceau de HTML (sans dépendance d'expression régulière).
fn attribut_on(html: &str) -> Option<String> {
    html.match_indices(" on").map(|(i, _)| &html[i + 1..]).find_map(|r| {
        let nom: String = r.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        (nom.len() > 2 && r[nom.len()..].starts_with('=')).then_some(nom)
    })
}

/// P22 : la page affichait le champ du code d'après `*-compte.json` (indicateur d'affichage, que tout
/// programme de l'utilisateur peut modifier), alors que le serveur exige le code d'après le fichier de
/// clé chiffré. En désaccord, la page cachait un champ exigé. Le serveur fait foi : son refus dit
/// `code_requis`, l'état lu par la page suit le fichier de clé dès qu'un mot de passe est vérifié, et
/// l'indicateur est remis d'accord ; la page montre le champ dès que le serveur l'exige.
#[test]
fn p22_le_fichier_de_cle_fait_foi_pour_la_double_authentification() {
    let mdp = "le bon mot de passe";
    let etat_lu = |base: &str| -> Value { ureq::get(&format!("{base}/api/securite")).set("X-Jeton", "jeton-de-test").call().ok().and_then(|r| r.into_string().ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null) };
    for active in [true, false] {
        let (base, serveur, fil, _, secret, ch) = console_avec_cle(if active { "p22a" } else { "p22b" }, active);
        // indicateur d'affichage en désaccord avec le fichier de clé
        ecrire_compte(&ch, &Compte { sauvegarde_faite: true, double_auth: !active }).unwrap();
        let (statut, rep) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp }));
        let apres = etat_lu(&base);
        let indicateur = lire_compte(Some(&ch)).double_auth;
        let code = format!("{:06}", double_auth::code(&secret, double_auth::maintenant() / 30));
        let (statut_code, _) = poster(&base, "/api/cle-chiffree", json!({ "mot_de_passe": mdp, "code": code }));
        serveur.unblock();
        fil.join().unwrap();
        let _ = fs::remove_file(chemin_compte(&ch));
        let _ = fs::remove_file(&ch);
        if active {
            assert_eq!((statut, rep["code_requis"].as_bool()), (403, Some(true)), "le refus doit dire qu'un code est exigé : {rep}");
            assert_eq!(statut_code, 200);
        } else {
            assert_eq!(statut, 200, "sans double authentification, le mot de passe suffit : {rep}");
        }
        assert_eq!(apres["double_auth"].as_bool(), Some(active), "la page lit l'indicateur, pas le fichier de clé");
        assert_eq!(indicateur, active, "indicateur d'affichage non remis d'accord");
    }
    // à la connexion aussi : un code exigé est signalé, et l'état du compte lu ensuite par la page le dit
    let dossier = std::env::temp_dir().join(format!("plafond-p22-porte-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(&dossier).unwrap();
    let fichiers = fichiers_compte(&dossier.to_string_lossy());
    let mut c = cle::nouveau_coffret().unwrap();
    let secret = vec![6u8; 20];
    c.totp = Some(zeroize::Zeroizing::new(secret));
    cle::ecrire(&fichiers.cle, &cle::chiffrer_coffret(&c, mdp).unwrap()).unwrap();
    ecrire_compte(&fichiers.cle, &Compte { sauvegarde_faite: true, double_auth: false }).unwrap();
    let serveur = std::sync::Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let base = format!("http://127.0.0.1:{}", serveur.server_addr().to_ip().unwrap().port());
    let (s2, f2) = (serveur.clone(), fichiers_compte(&dossier.to_string_lossy()));
    let fil = std::thread::spawn(move || porte(&s2, &Session::fixe("jeton-de-test"), &f2).map(|_| ()).map_err(|e| e.to_string()));
    let etat = || -> Value { serde_json::from_str(&ureq::get(&format!("{base}/api/compte/etat")).set("X-Jeton", "jeton-de-test").call().unwrap().into_string().unwrap()).unwrap() };
    let avant = etat()["double_auth"].as_bool();
    let (statut, rep) = poster(&base, "/api/compte/ouvrir", json!({ "mot_de_passe": mdp }));
    let ensuite = etat()["double_auth"].as_bool();
    serveur.unblock();
    let _ = fil.join();
    let _ = fs::remove_dir_all(&dossier);
    assert_eq!(avant, Some(false), "état de départ du banc d'essai");
    assert_eq!((statut, rep["code_requis"].as_bool()), (403, Some(true)), "{rep}");
    assert_eq!(ensuite, Some(true), "après le mot de passe, l'état du compte doit dire que le code est exigé");
    // la page montre le champ du code dès que le serveur l'exige, dans les trois fenêtres et à la connexion
    for appel in ["codeExige(err,$(\"p-code-bloc\"),$(\"p-code\"),\"p-msg\")", "codeExige(e,$(\"e-code-l\"),$(\"e-code\"),\"e-msg\")", "codeExige(e,$(\"a-code-l\"),$(\"a-code\"),\"a-msg\")", "codeExige(e,blocCode,code,\"s-msg\")"] {
        assert!(PAGE.contains(appel), "la page ne réagit pas au code exigé : {appel}");
    }
    assert_eq!(PAGE.matches("code_demande:\"").count(), 3, "texte traduit en fr, en et ja");
}

/// P21 : remplacer une clé existante exige le mot de passe et, si elle est active, la double
/// authentification. Ajouter une clé nouvelle reste possible avec la seule session.
#[test]
fn p21_remplacer_un_secret_exige_mot_de_passe_et_code() {
    let _verrou = VERROU_ETAT.lock().unwrap_or_else(|e| e.into_inner());
    let mdp = "le bon mot de passe";
    let d = std::env::temp_dir().join(format!("console-p21-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let defaut = d.join("etat-coffre.json").to_string_lossy().into_owned();
    let a = agents::nouveau(&defaut, "Recherche", None, None).unwrap();
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(defaut.clone());
    let (base, serveur, fil, _, secret_2fa, ch) = demarrer_console_avec_cle("p21", true);
    *ETAT_DEFAUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let secret = |corps: Value| poster(&base, "/api/secrets", corps);
    let base_corps = |valeur: &str| json!({ "agent": a.id, "nom": "OpenAI", "fournisseur": "openai", "valeur": valeur });
    // ajout d'une clé nouvelle : session seule
    assert_eq!(secret(base_corps("sk-premiere")).0, 200);
    // remplacement : refusé sans mot de passe, avec un mauvais, puis sans code
    let avec = |mut c: Value, extra: Value| { for (k, v) in extra.as_object().unwrap() { c[k] = v.clone(); } c };
    assert_eq!(secret(base_corps("sk-voleur")).0, 403, "jeton de session seul");
    assert_eq!(secret(avec(base_corps("sk-voleur"), json!({ "nom": " OpenAI " }))).0, 403, "même nom, espaces autour");
    assert_eq!(secret(avec(base_corps("sk-voleur"), json!({ "mot_de_passe": "un mauvais mot de passe" }))).0, 403);
    let (statut, rep) = secret(avec(base_corps("sk-voleur"), json!({ "mot_de_passe": mdp })));
    assert_eq!((statut, rep["code_requis"].as_bool()), (403, Some(true)), "{rep}");
    let code = format!("{:06}", double_auth::code(&secret_2fa, double_auth::maintenant() / 30));
    assert_eq!(secret(avec(base_corps("sk-seconde"), json!({ "mot_de_passe": mdp, "code": code }))).0, 200);
    // un autre nom reste un ajout
    assert_eq!(poster(&base, "/api/secrets", json!({ "agent": a.id, "nom": "Stripe", "fournisseur": "stripe", "valeur": "sk-s" })).0, 200);
    // la page montre les champs au remplacement et les envoie
    assert!(PAGE.contains(r#"id="k-mdp""#) && PAGE.contains(r#"id="k-code""#) && PAGE.contains("mot_de_passe:$(\"k-mdp\").value,code:$(\"k-code\").value"));
    serveur.unblock();
    let _ = fil.join();
    let _ = std::fs::remove_file(&ch);
    let _ = std::fs::remove_dir_all(&d);
}

/// Deux étages, variante A (23 déc. 2026) : le coffre principal n'a qu'un destinataire, un
/// agent ouvert qui partage son coffre de secours ; tout autre choix est refusé avant toute création.
#[test]
fn variante_a_le_principal_n_alimente_qu_un_agent_au_meme_secours() {
    let ag = |id: &str, retour: Option<&str>, role: Option<&str>| agents::Agent {
        id: id.into(), nom: id.into(), regles: None, etat: String::new(), cle: "env".into(), cree_le: 0, publique: None,
        connecte_le: None, echeance: None, retour: retour.map(str::to_string), ferme: None, cours_creation_usd: None,
        role: role.map(str::to_string), alimente: None,
    };
    let secours = "kaspatest:qpsecours";
    let liste = vec![ag("a1", Some(secours), None), ag("a2", Some("kaspatest:qpautre"), None), ag("p0", Some(secours), Some(agents::ROLE_COFFRE_PRINCIPAL))];
    let statut = |r: Result<agents::Agent, tiny_http::Response<std::io::Cursor<Vec<u8>>>>| r.map(|a| a.id).map_err(|e| e.status_code().0);
    assert_eq!(statut(match_alimente(&liste, &json!({ "retour": secours, "alimente": "a1" }))), Ok("a1".into()));
    assert_eq!(statut(match_alimente(&liste, &json!({ "retour": secours }))), Err(400), "sans agent choisi : refusé");
    assert_eq!(statut(match_alimente(&liste, &json!({ "retour": secours, "alimente": "zz" }))), Err(404), "agent inconnu");
    assert_eq!(statut(match_alimente(&liste, &json!({ "retour": secours, "alimente": "a2" }))), Err(409), "coffre de secours différent : refusé");
    assert_eq!(statut(match_alimente(&liste, &json!({ "retour": secours, "alimente": "p0" }))), Err(409), "un principal n'alimente pas un principal");
    // La page n'envoie le choix que pour un coffre principal, et ne propose « Alimenter » que vers son agent.
    assert!(PAGE.contains(r#"{role:"coffre-principal",alimente:$("a-alimente").value}"#));
    assert!(PAGE.contains("principal.alimente===a.id"));
}
