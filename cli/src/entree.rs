//! Sas d'entrée des serveurs HTTP locaux (console, routeur, passerelle).
//!
//! Ces serveurs traitent les requêtes UNE PAR UNE (deux achats ne lisent jamais le même état de
//! coffre en même temps). Cette boucle unique ne doit donc jamais attendre un client :
//!  - un corps annoncé (`Content-Length`) mais jamais envoyé, ou envoyé au compte-gouttes, figerait
//!    tout le monde, arrêt d'urgence compris, y compris pour un appelant sans clé ni jeton (la
//!    bibliothèque HTTP finit de lire le corps quand elle libère la requête) ;
//!  - un client qui demande une grosse réponse et ne la lit pas bloquerait l'écriture.
//!
//! Ici, tout ce qui dépend du client se passe hors de la boucle : le corps est lu en entier, borné,
//! dans un fil à part, AVANT que la requête n'entre dans la file ; la réponse est écrite dans un fil
//! à part. Un corps plus gros que la borne est refusé (413) sans être gardé en mémoire.
//!
//! Corps annoncé gigantesque puis connexion coupée (P1b) : la bibliothèque HTTP allouait, en libérant
//! la requête, un tampon de la taille du reste annoncé ; corrigé dans sa copie `cli/vendor/tiny_http`.
//! Limite restante (P18) : la bibliothèque ouvre un fil par connexion, sans plafond, et ce sas un fil
//! par corps en attente. Devant la passerelle, un proxy qui limite les connexions s'en charge.

use std::collections::VecDeque;
use std::io::Read;
use std::net::SocketAddr;
use std::sync::mpsc;

type Recue = (tiny_http::Request, Vec<u8>);

enum Message {
    Requete(tiny_http::Request, Vec<u8>),
    Fin,
}

/// Requêtes déjà reçues quand une boucle rend la main à la suivante sur le même serveur (la porte
/// de la console, puis la console ouverte) : la suivante les reprend, rien n'est perdu.
static RESTES: std::sync::Mutex<Vec<(Option<SocketAddr>, tiny_http::Request, Vec<u8>)>> = std::sync::Mutex::new(Vec::new());

fn entete(req: &tiny_http::Request, nom: &'static str) -> bool {
    req.headers().iter().any(|h| h.field.equiv(nom))
}

/// Le corps est-il déjà en mémoire (la bibliothèque lit elle-même, avant de remettre la requête, les
/// corps de 1024 octets au plus) ? Sinon, le lire attend le client.
fn corps_immediat(req: &tiny_http::Request) -> bool {
    let bascule = req.headers().iter().any(|h| h.field.equiv("Connection") && h.value.as_str().to_ascii_lowercase().contains("upgrade"));
    !bascule && !entete(req, "Transfer-Encoding") && !entete(req, "Expect") && req.body_length().is_none_or(|n| n <= 1024)
}

fn refus(statut: u16, texte: &str) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    crate::routeur::reponse(statut, serde_json::json!({ "erreur": texte }))
}

/// Lit le corps dans un fil à part (il peut attendre le client aussi longtemps qu'il veut : la
/// boucle n'en sait rien), puis remet la requête complète à la boucle.
fn lire_a_part(mut req: tiny_http::Request, max: usize, tx: mpsc::Sender<Message>) {
    let travail = move || {
        let annonce = if entete(&req, "Transfer-Encoding") { None } else { req.body_length() };
        if annonce.is_some_and(|n| n > max) {
            // Trop gros : jamais gardé en mémoire. Ce que le client envoie est lu par petits morceaux
            // et jeté, pour que la libération de la requête n'ait plus rien (ou presque) à lire.
            let mut tampon = [0u8; 8192];
            while matches!(req.as_reader().read(&mut tampon), Ok(n) if n > 0) {}
            let _ = req.respond(refus(413, "corps de requête trop gros"));
            return;
        }
        let mut corps = Vec::new();
        let lu = req.as_reader().take(max as u64 + 1).read_to_end(&mut corps);
        if lu.is_err() || corps.len() > max {
            let _ = req.respond(refus(413, "corps de requête trop gros ou illisible"));
        } else if annonce.is_some_and(|n| corps.len() < n) {
            // connexion coupée avant la fin du corps : rien à traiter, rien à répondre
        } else {
            let _ = tx.send(Message::Requete(req, corps));
        }
    };
    let _ = std::thread::Builder::new().name("corps".into()).spawn(travail);
}

/// Écrit la réponse dans un fil à part : un client qui ne lit pas n'arrête pas la boucle.
pub fn repondre<R: Read + Send + 'static>(req: tiny_http::Request, rep: tiny_http::Response<R>) {
    let _ = std::thread::Builder::new().name("reponse".into()).spawn(move || {
        let _ = req.respond(rep);
    });
}

/// Boucle d'un serveur : `traiter` reçoit chaque requête avec son corps déjà lu (`max` octets au
/// plus), une à la fois. Les requêtes `prioritaire`s passent avant celles qui attendent (arrêt
/// d'urgence de la passerelle). `traiter` répond avec `repondre` ; s'il rend `Some`, la boucle
/// s'arrête et rend cette valeur. Elle s'arrête aussi quand le serveur est débloqué (`unblock`).
pub fn boucle<T>(serveur: &tiny_http::Server, max: usize, prioritaire: impl Fn(&tiny_http::Request) -> bool, mut traiter: impl FnMut(tiny_http::Request, Vec<u8>) -> Option<T>) -> Option<T> {
    let adresse = serveur.server_addr().to_ip();
    let mut file: VecDeque<Recue> = VecDeque::new();
    {
        let mut restes = RESTES.lock().unwrap_or_else(|e| e.into_inner());
        let (miens, autres): (Vec<_>, Vec<_>) = restes.drain(..).partition(|(a, _, _)| *a == adresse);
        *restes = autres;
        file.extend(miens.into_iter().map(|(_, r, c)| (r, c)));
    }
    let (tx, rx) = mpsc::channel::<Message>();
    std::thread::scope(|s| {
        s.spawn(move || {
            while let Ok(mut req) = serveur.recv() {
                if corps_immediat(&req) {
                    let mut corps = Vec::new();
                    let _ = req.as_reader().take(1024).read_to_end(&mut corps);
                    let _ = tx.send(Message::Requete(req, corps));
                } else {
                    lire_a_part(req, max, tx.clone());
                }
            }
            let _ = tx.send(Message::Fin);
        });
        let (mut fini, mut resultat) = (false, None);
        loop {
            // attendre s'il n'y a rien à faire, puis prendre tout ce qui est déjà arrivé
            if !fini && (file.is_empty() || resultat.is_some()) {
                match rx.recv() {
                    Ok(Message::Requete(r, c)) => file.push_back((r, c)),
                    Ok(Message::Fin) | Err(_) => fini = true,
                }
            }
            while !fini {
                match rx.try_recv() {
                    Ok(Message::Requete(r, c)) => file.push_back((r, c)),
                    Ok(Message::Fin) | Err(mpsc::TryRecvError::Disconnected) => fini = true,
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            if resultat.is_some() {
                if fini {
                    break;
                }
                continue;
            }
            let i = file.iter().position(|(r, _)| prioritaire(r)).unwrap_or(0);
            match file.remove(i) {
                Some((req, corps)) => {
                    // Langue de la page qui envoie la requête (console) : les messages de la réponse la suivent.
                    let langue = req.headers().iter().find(|h| h.field.equiv("X-Langue")).map(|h| h.value.as_str().to_string());
                    if let Some(t) = crate::langue::pour_la_requete(langue.as_deref(), || traiter(req, corps)) {
                        resultat = Some(t);
                        serveur.unblock(); // l'accueil s'arrête ; ce qu'il a déjà reçu est gardé pour la boucle suivante
                    }
                }
                None if fini => break,
                None => {}
            }
        }
        if resultat.is_some() && !file.is_empty() {
            RESTES.lock().unwrap_or_else(|e| e.into_inner()).extend(file.drain(..).map(|(r, c)| (adresse, r, c)));
        }
        resultat
    })
}

/// Aucune requête prioritaire.
pub fn sans_priorite(_: &tiny_http::Request) -> bool {
    false
}
