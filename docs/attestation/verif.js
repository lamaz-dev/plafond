// Vérification d'une attestation de plafond (spec/attestation-plafond.md), dans le navigateur ou Node.
// Même règles que `vault-cli attestation-verifier` (cli/src/attestation.rs, cli/src/verification.rs) :
// la fiche de chaque budget est recalculée (script, adresse, lignée, adresse de dépôt, signature du
// propriétaire), ses pièces sont lues sur deux nœuds qui doivent voir exactement la même chose, et les
// trois pertes maximales sont recalculées. Rien n'est envoyé ailleurs qu'aux nœuds choisis.
import { blake2b, schnorr } from './vendor.js';
import { GABARITS } from './gabarits.js';

export const FORMAT = 'attestation-plafond-v0';
export const VERSION_COFFRE = 'coeur-v0.9.2';
export const JOUR_DAA = 864000n;
export const FENETRE_DAA = 30n * JOUR_DAA;
export const QUORUM = 2;

const hexb = (h) => {
  if (typeof h !== 'string' || h.length % 2 || /[^0-9a-f]/i.test(h)) throw new Error('hexadécimal invalide');
  return Uint8Array.from(h.match(/../g) || [], (x) => parseInt(x, 16));
};
const bhex = (b) => Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
const cat = (...a) => { const n = a.reduce((s, x) => s + x.length, 0), o = new Uint8Array(n); let i = 0; for (const x of a) { o.set(x, i); i += x.length; } return o; };
const le = (v, n) => { let x = BigInt(v); const o = new Uint8Array(n); for (let i = 0; i < n; i++) { o[i] = Number(x & 0xffn); x >>= 8n; } return o; };
const h32 = (d, key) => blake2b(d, key ? { dkLen: 32, key } : { dkLen: 32 });

// Entier de script (petit-boutiste minimal, bit de signe), poussé comme le fait le compilateur.
function pousseEntier(n) {
  n = BigInt(n);
  if (n < 0n) throw new Error('réglage négatif');
  if (n === 0n) return Uint8Array.of(0x00);
  if (n <= 16n) return Uint8Array.of(0x50 + Number(n));
  const o = [];
  while (n > 0n) { o.push(Number(n & 0xffn)); n >>= 8n; }
  if (o[o.length - 1] & 0x80) o.push(0);
  return Uint8Array.of(o.length, ...o);
}
const pousse32 = (h) => { const b = hexb(h); if (b.length !== 32) throw new Error('32 octets attendus'); return cat(Uint8Array.of(0x20), b); };

function remplir(gabarit, valeurs) {
  return cat(...gabarit.map((p) => {
    if (typeof p === 'string') return hexb(p);
    const v = valeurs[p.p];
    if (v === undefined) throw new Error('réglage manquant : ' + p.p);
    return typeof v === 'string' ? pousse32(v) : pousseEntier(v);
  }));
}

export function scriptCoffre(c) {
  return remplir(GABARITS.script_coffre, { owner: c.owner, agent: c.agent, capacite: BigInt(c.capacite), periode: BigInt(c.periode), retour: c.retour });
}
export const spkP2sh = (script) => cat(Uint8Array.of(0xaa, 0x20), h32(script), Uint8Array.of(0x87));
export const empreinteSpk = (spk) => h32(cat(Uint8Array.of(0, 0), spk));
export function scriptDepot(c, lignee, maxFrais, spkCoffre) {
  return remplir(GABARITS.script_depot, { coffre_hash: bhex(empreinteSpk(spkCoffre)), lignee, max_frais: BigInt(maxFrais), owner: c.owner, retour: c.retour });
}

// Adresse Kaspa (variante cashaddr, version 8 = script).
const ALPHA = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l';
function polymod(v) {
  const G = [0x98f2bc8e61n, 0x79b76d99e2n, 0xf33e5fb3c4n, 0xae2eabe2a8n, 0x1e4f43e470n];
  let c = 1n;
  for (const d of v) { const c0 = c >> 35n; c = ((c & 0x07ffffffffn) << 5n) ^ BigInt(d); for (let i = 0; i < 5; i++) if ((c0 >> BigInt(i)) & 1n) c ^= G[i]; }
  return c ^ 1n;
}
function en5(b) { const o = []; let acc = 0, bits = 0; for (const x of b) { acc = (acc << 8) | x; bits += 8; while (bits >= 5) { bits -= 5; o.push((acc >> bits) & 31); } } if (bits) o.push((acc << (5 - bits)) & 31); return o; }
export function adresse(spk, prefixe = 'kaspatest') {
  if (spk.length !== 35 || spk[0] !== 0xaa || spk[1] !== 0x20 || spk[34] !== 0x87) throw new Error('script de paiement inattendu');
  const charge = en5(cat(Uint8Array.of(8), spk.slice(2, 34)));
  const pre = Array.from(prefixe, (ch) => ch.charCodeAt(0) & 31);
  const cs = polymod([...pre, 0, ...charge, 0, 0, 0, 0, 0, 0, 0, 0]);
  const c5 = []; for (let i = 7; i >= 0; i--) c5.push(Number((cs >> BigInt(5 * i)) & 31n));
  return prefixe + ':' + [...charge, ...c5].map((d) => ALPHA[d]).join('');
}

export function lignee(spkCoffre, g) {
  if (!Array.isArray(g.valeurs) || g.valeurs.length < 1 || g.valeurs.length > 4) throw new Error('création invalide : de 1 à 4 pièces');
  const parts = [hexb(g.entree_txid), le(g.entree_index, 4), le(g.valeurs.length, 8)];
  g.valeurs.forEach((v, i) => parts.push(le(i, 4), le(v, 8), le(0, 2), le(spkCoffre.length, 8), spkCoffre));
  return bhex(h32(cat(...parts), new TextEncoder().encode('CovenantID')));
}

function messageDepot(coffre, lig, depot) {
  const perso = new Uint8Array(16); perso.set(new TextEncoder().encode('PlafondDepotV1'));
  return blake2b(new TextEncoder().encode(`${coffre}|${lig}|${depot}`), { dkLen: 32, personalization: perso });
}

/// Contrôles hors ligne d'une fiche (comme coffre092::verifier_fiche). Rend ce que la lecture en ligne utilise.
export function verifierFiche(f) {
  if (!f || f.version !== VERSION_COFFRE) throw new Error(`version de coffre inconnue : ${f && f.version}`);
  const c = f.coffre;
  if (!c || !c.retour) throw new Error('fiche incomplète');
  if (!(BigInt(c.capacite) > 0n && BigInt(c.periode) > 0n)) throw new Error('réglages invalides');
  const sc = scriptCoffre(c), spk = spkP2sh(sc);
  const x = lignee(spk, f.genese);
  if (x !== String(f.lignee).toLowerCase()) throw new Error("REFUSÉ : la lignée annoncée n'est pas celle de la création annoncée");
  const adr = adresse(spk);
  if (adr !== f.adresse_coffre) throw new Error("REFUSÉ : l'adresse du coffre ne correspond pas à ses réglages");
  const adrDepot = adresse(spkP2sh(scriptDepot(c, x, f.max_frais_sompi, spk)));
  if (adrDepot !== f.adresse_depot) throw new Error("REFUSÉ : l'adresse de dépôt annoncée n'est pas celle de ce coffre");
  let ok = false;
  try { ok = schnorr.verify(hexb(f.attestation), messageDepot(adr, x, adrDepot), hexb(c.owner)); } catch { ok = false; }
  if (!ok) throw new Error("REFUSÉ : la fiche n'est pas signée par la clé du propriétaire du coffre");
  if (BigInt(f.depot_minimal_sompi) < BigInt(c.capacite)) throw new Error('REFUSÉ : dépôt minimal annoncé inférieur à ce que le contrat exige');
  return { adresse: adr, lignee: x, k: f.genese.valeurs.length, spk: bhex(spk) };
}

/// Bornes (spec §2) : min(V, n·C), min(V, n·(C + C·D/R)), V. Entiers exacts.
export function bornes(n, v, c, r, d = FENETRE_DAA) {
  n = BigInt(n); v = BigInt(v); c = BigInt(c); r = BigInt(r); d = BigInt(d);
  const min = (a, b) => (a < b ? a : b);
  return [min(v, n * c), min(v, n * (c + (c * d) / r)), v];
}

/// Verdict d'un budget à partir des lectures de nœuds [{noeud, pieces:[{outpoint, valeur:BigInt, lignee|null}]}].
export function verdict(b, lectures, fenetre = FENETRE_DAA) {
  let declare;
  try { declare = ['immediate_sompi', 'fenetre_sompi', 'mandat_sompi'].map((k) => { const s = b.perte_max[k]; if (!/^\d+$/.test(s)) throw 0; return BigInt(s); }); }
  catch { return { etat: 'refuse', raison: 'montant illisible dans la déclaration' }; }
  if (BigInt(fenetre) !== FENETRE_DAA) return { etat: 'refuse', raison: 'fenêtre inconnue' };
  let fiche;
  try { fiche = verifierFiche(b.fiche); } catch (e) { return { etat: 'refuse', raison: e.message }; }
  const noeuds = [...new Set(lectures.map((l) => l.noeud))];
  if (noeuds.length < QUORUM) return { etat: 'refuse', raison: `${noeuds.length} nœud(s) lu(s), il en faut au moins ${QUORUM} indépendants` };
  const cle = (l) => l.pieces.map((p) => `${p.outpoint}|${p.valeur}|${p.lignee || ''}`).sort().join(';');
  const ref = cle(lectures[0]);
  const desaccord = lectures.find((l) => cle(l) !== ref);
  if (desaccord) return { etat: 'refuse', raison: `les nœuds ${lectures[0].noeud} et ${desaccord.noeud} ne voient pas les mêmes pièces (l'un d'eux ment ou est en retard) : réessayez, ou choisissez d'autres nœuds` };
  const notes = ['La création n\'est pas relue par cette page : elle reste prouvée par le calcul de l\'identifiant de lignée, qui engage toutes ses sorties.'];
  const vs = b.fiche.genese.valeurs.map(BigInt);
  if (vs.some((v) => v !== vs[0])) notes.push("Création inhabituelle : pièces de valeurs inégales (sans danger pour la borne).");
  const dans = lectures[0].pieces.filter((p) => (p.lignee || '').toLowerCase() === fiche.lignee);
  if (dans.length > fiche.k) return { etat: 'refuse', raison: `${dans.length} pièces vivantes portent la lignée alors que la création n'en a ouvert que ${fiche.k}` };
  const autres = lectures[0].pieces.length - dans.length;
  if (autres > 0) notes.push(`${autres} autre(s) pièce(s) à la même adresse ne font pas partie de ce budget : elles ne comptent pas.`);
  const v = dans.reduce((s, p) => s + p.valeur, 0n);
  const constate = bornes(dans.length, v, b.fiche.coffre.capacite, b.fiche.coffre.periode, fenetre);
  if (dans.length === 0) notes.push('Budget fermé : il ne peut plus rien perdre.');
  const base = { constate, vivantes: dans.length, noeuds, notes, proprietaire: b.fiche.coffre.owner, adresse: fiche.adresse };
  if (constate.some((x, i) => x > declare[i])) return { ...base, etat: 'depasse', declare };
  if (constate.some((x, i) => x !== declare[i])) notes.push("Le budget a dépensé ou rendu de l'argent depuis l'émission : sa perte maximale a baissé.");
  return { ...base, etat: 'conforme' };
}

// ---- Lecture sur un nœud (wRPC, encodage JSON) ----

// Montants : entiers 64 bits, mis entre guillemets avant JSON.parse pour ne rien arrondir.
const proteger = (t) => t.replace(/"(amount|blockDaaScore|index|virtualDaaScore)"\s*:\s*(\d+)/g, '"$1":"$2"');

export function noeud(url, { WebSocketImpl = globalThis.WebSocket, delai = 20000 } = {}) {
  return new Promise((ok, ko) => {
    let ws; try { ws = new WebSocketImpl(url); } catch (e) { return ko(new Error(`${url} : ${e.message}`)); }
    let id = 0; const att = new Map();
    const minuteur = setTimeout(() => { try { ws.close(); } catch {} ko(new Error(`${url} : pas de réponse en ${delai / 1000} s`)); }, delai);
    ws.onerror = () => { clearTimeout(minuteur); ko(new Error(`${url} : connexion impossible`)); };
    ws.onmessage = (ev) => {
      let m; try { m = JSON.parse(proteger(typeof ev.data === 'string' ? ev.data : new TextDecoder().decode(ev.data))); } catch { return; }
      const a = att.get(m.id); if (!a) return; att.delete(m.id);
      m.error ? a.ko(new Error(`${url} : ${m.error.message || JSON.stringify(m.error)}`)) : a.ok(m.params);
    };
    ws.onopen = () => {
      clearTimeout(minuteur);
      const appel = (method, params = {}) => new Promise((o, k) => {
        const i = ++id; att.set(i, { ok: o, ko: k });
        ws.send(JSON.stringify({ id: i, method, params }));
        setTimeout(() => { if (att.delete(i)) k(new Error(`${url} : ${method} sans réponse`)); }, delai);
      });
      ok({ url, appel, fermer: () => { try { ws.close(); } catch {} } });
    };
  });
}

export async function lirePieces(n, adr) {
  const info = await n.appel('getServerInfo');
  if (info && info.networkId && !/testnet-10/.test(info.networkId)) throw new Error(`${n.url} : réseau ${info.networkId}, attendu testnet-10`);
  if (info && info.isSynced === false) throw new Error(`${n.url} : nœud non synchronisé`);
  const r = await n.appel('getUtxosByAddresses', { addresses: [adr] });
  return (r.entries || []).map((e) => ({
    outpoint: `${e.outpoint.transactionId}:${e.outpoint.index}`,
    valeur: BigInt(e.utxoEntry.amount),
    lignee: e.utxoEntry.covenantId || null,
  }));
}

/// Nœuds publics du réseau de test, par les résolveurs publics (ceux qu'utilise l'outil). Les résolveurs
/// ne listent que l'adresse « borsh » des nœuds ; ces mêmes nœuds servent l'encodage JSON à côté.
export const RESOLVEURS = ['eric', 'maxim', 'sean', 'troy'].map((n) => `https://${n}.kaspa.stream`)
  .concat(['john', 'mike', 'paul', 'alex'].map((n) => `https://${n}.kaspa.red`))
  .concat(['jake', 'mark', 'adam', 'liam'].map((n) => `https://${n}.kaspa.green`))
  .concat(['noah', 'ryan', 'jack', 'luke'].map((n) => `https://${n}.kaspa.blue`));
/// Tous les nœuds publics distincts que donnent les résolveurs, interrogés en parallèle (certains ne
/// répondent pas : délai de 6 s), dans un ordre aléatoire.
export async function noeudsPublics(fetchImpl = globalThis.fetch) {
  const urls = await Promise.all(RESOLVEURS.map(async (r) => {
    try {
      const d = await (await fetchImpl(`${r}/v2/kaspa/testnet-10/tls/wrpc/borsh`, { signal: AbortSignal.timeout(6000) })).json();
      return d && typeof d.url === 'string' && /^wss:\/\/[^/]+\/.*\/wrpc\/borsh$/.test(d.url) ? d.url.replace(/\/wrpc\/borsh$/, '/wrpc/json') : null;
    } catch { return null; }
  }));
  const uniques = [...new Set(urls.filter(Boolean))].sort(() => Math.random() - 0.5);
  if (!uniques.length) throw new Error('aucun résolveur public n\'a donné de nœud');
  return uniques;
}
