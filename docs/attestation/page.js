// Page de vérification d'une attestation de plafond : interface seulement. Les règles sont dans verif.js.
// Tout ce qui vient du fichier est affiché comme du texte (textContent), jamais interprété.
import * as V from './verif.js';

const EXEMPLE = 'https://raw.githubusercontent.com/lamaz-dev/plafond/testnet-journal/testnet/agent-public/attestation.json';

const T = {
  fr: {
    titre: 'Vérifier une attestation de plafond',
    chapeau: "Une attestation indique la perte maximale de chaque budget donné à des agents IA. Cette page la vérifie elle-même, sans faire confiance à celui qui vous l'a envoyée : elle recalcule chaque budget et relit son état sur deux nœuds indépendants du réseau public.",
    etape1: "1. L'attestation", exemple: "Exemple : l'agent public", ou_coller: 'Ou collez son contenu :',
    etape2: '2. Les nœuds interrogés', n_publics: 'Deux nœuds publics, choisis au hasard', n_miens: 'Mes nœuds (adresses wRPC, encodage JSON)',
    n_note: 'Les deux nœuds doivent voir exactement les mêmes pièces. Pour ne dépendre de personne, indiquez votre propre nœud.',
    verifier: 'Vérifier',
    pied: "Cette page ne contacte que les nœuds choisis (et, pour les nœuds publics, un annuaire qui les désigne). Elle n'envoie votre attestation nulle part. Le même contrôle existe en ligne de commande :",
    spec: 'Spécification ouverte du format', testnet: "Réseau de test : les montants n'ont pas de valeur.",
    lecture: 'Lecture de l’attestation…', connexion: 'Connexion aux nœuds…', lecture_budget: 'Lecture du budget {i} sur {n}…',
    illisible: 'Attestation illisible : ce n’est pas un fichier JSON valide.', vide: 'Aucune attestation : choisissez un fichier ou collez son contenu.',
    format: 'Format inconnu : {f} (cette page connaît attestation-plafond-v0).', exemple_ko: "L'exemple n'a pas pu être chargé : {e}",
    deux_noeuds: 'Indiquez deux nœuds différents.', noeuds_ko: 'Impossible de joindre deux nœuds : {e}',
    ok_tete: 'ATTESTATION VÉRIFIÉE : {n} budget(s), relus sur le réseau.',
    dep_tete: 'ATTENTION : au moins un budget peut aujourd’hui perdre PLUS que déclaré. Ce sont les chiffres constatés qui comptent.',
    ko_tete: 'ATTESTATION INCOMPLÈTE : {k} budget(s) sur {n} n’ont pas pu être vérifiés. Ne comptez que les budgets vérifiés.',
    total: 'Perte maximale constatée, budgets vérifiés', imm: 'tout de suite', fen: 'sur 30 jours', vie: 'sur toute leur vie', vie1: 'sur toute sa vie',
    conforme: 'CONFORME', depasse: 'DÉPASSE LA DÉCLARATION', refuse: 'NON VÉRIFIÉ',
    declare: 'Déclaré', constate: 'Constaté', vivantes: '{n} pièce(s) vivante(s)',
    proprio: 'Clé du propriétaire (à comparer avec celle que vous connaissez par un autre canal)', adr: 'Budget', noeuds: 'Nœuds lus',
    non_couvert: 'Ce que l’attestation ne couvre pas (déclaré par l’émetteur)', emise: 'Émise le {d} · nom des budgets choisi par l’émetteur, non vérifiable',
    unite: 'Montants en KAS du réseau de test (borne exacte dans cette unité).',
    extensions: 'Autres indicateurs déclarés par l’émetteur (non vérifiés par cette page) :',
  },
  en: {
    titre: 'Verify a spend-cap attestation',
    chapeau: 'An attestation states the maximum loss of each budget given to AI agents. This page checks it by itself, without trusting whoever sent it: it recomputes every budget and re-reads its state on two independent nodes of the public network.',
    etape1: '1. The attestation', exemple: 'Example: the public agent', ou_coller: 'Or paste its content:',
    etape2: '2. Nodes queried', n_publics: 'Two public nodes, picked at random', n_miens: 'My nodes (wRPC addresses, JSON encoding)',
    n_note: 'Both nodes must see exactly the same coins. To depend on no one, enter your own node.',
    verifier: 'Verify',
    pied: 'This page only contacts the chosen nodes (and, for public nodes, a directory that points to them). It sends your attestation nowhere. The same check exists on the command line:',
    spec: 'Open specification of the format', testnet: 'Test network: amounts have no value.',
    lecture: 'Reading the attestation…', connexion: 'Connecting to nodes…', lecture_budget: 'Reading budget {i} of {n}…',
    illisible: 'Unreadable attestation: not a valid JSON file.', vide: 'No attestation: choose a file or paste its content.',
    format: 'Unknown format: {f} (this page knows attestation-plafond-v0).', exemple_ko: 'The example could not be loaded: {e}',
    deux_noeuds: 'Enter two different nodes.', noeuds_ko: 'Could not reach two nodes: {e}',
    ok_tete: 'ATTESTATION VERIFIED: {n} budget(s), re-read on the network.',
    dep_tete: 'WARNING: at least one budget can now lose MORE than declared. The observed figures are the ones that count.',
    ko_tete: 'INCOMPLETE ATTESTATION: {k} of {n} budget(s) could not be verified. Only count the verified budgets.',
    total: 'Observed maximum loss, verified budgets', imm: 'right now', fen: 'over 30 days', vie: 'over their whole life', vie1: 'over its whole life',
    conforme: 'CONFORMING', depasse: 'EXCEEDS DECLARATION', refuse: 'NOT VERIFIED',
    declare: 'Declared', constate: 'Observed', vivantes: '{n} live coin(s)',
    proprio: 'Owner key (compare with the one you know through another channel)', adr: 'Budget', noeuds: 'Nodes read',
    non_couvert: 'What the attestation does not cover (stated by the issuer)', emise: 'Issued on {d} · budget names chosen by the issuer, not verifiable',
    unite: 'Amounts in test-network KAS (the bound is exact in this unit).',
    extensions: 'Other figures declared by the issuer (not verified by this page):',
  },
};
// Raisons de refus et notes (rédigées en français dans verif.js) : traduction pour l'interface anglaise.
const EN = [
  [/version de coffre inconnue/, 'unknown vault version'],
  [/lignée annoncée n'est pas celle/, 'the stated lineage is not the one of the stated creation'],
  [/adresse du coffre ne correspond pas/, 'the vault address does not match its parameters'],
  [/adresse de dépôt annoncée/, 'the stated deposit address is not this vault’s'],
  [/pas signée par la clé du propriétaire/, 'the sheet is not signed by the vault owner’s key'],
  [/dépôt minimal annoncé/, 'stated minimum deposit is below what the contract requires'],
  [/ne voient pas les mêmes pièces/, 'the two nodes do not see the same coins (one is lying or lagging): retry, or choose other nodes'],
  [/il en faut au moins/, 'fewer than two independent nodes were read'],
  [/portent la lignée alors que la création/, 'more live coins carry the lineage than the creation opened'],
  [/montant illisible/, 'unreadable amount in the declaration'], [/fenêtre inconnue/, 'unknown window'],
  [/création invalide/, 'invalid creation (1 to 4 coins)'], [/hexadécimal invalide|32 octets/, 'malformed key or hash'],
  [/La création n'est pas relue/, 'The creation is not re-read by this page: it remains proven by the lineage identifier, which commits to all its outputs.'],
  [/valeurs inégales/, 'Unusual creation: coins of unequal value (harmless for the bound).'],
  [/autre\(s\) pièce\(s\) à la même adresse/, 'Other coins at the same address are not part of this budget: they do not count.'],
  [/Budget fermé/, 'Closed budget: it can no longer lose anything.'],
  [/a baissé/, 'The budget has spent or returned money since issuance: its maximum loss went down.'],
];
let L = 'fr';
const t = (k, a = {}) => (T[L][k] || T.fr[k] || k).replace(/\{(\w+)\}/g, (_, x) => a[x] ?? '');
const tr = (s) => { if (L === 'fr') return s; const m = EN.find(([r]) => r.test(s)); return m ? m[1] : s; };
const $ = (id) => document.getElementById(id);
const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt !== undefined) e.textContent = txt; return e; };

function langue(l) {
  L = T[l] ? l : 'fr';
  document.documentElement.lang = L;
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  $('langue').value = L;
  try { localStorage.setItem('plafond-langue', L); } catch {}
  if (dernier) afficher(...dernier);
}

const kas = (s) => {
  s = BigInt(s); const e = s / 100000000n, f = s % 100000000n;
  const ent = e.toString().replace(/\B(?=(\d{3})+$)/g, L === 'fr' ? '\u202f' : ',');
  return (f === 0n ? ent : `${ent}${L === 'fr' ? ',' : '.'}${f.toString().padStart(8, '0').replace(/0+$/, '')}`) + ' KAS';
};

let dernier = null;
function afficher(att, verdicts) {
  dernier = [att, verdicts];
  const r = $('resultat'); r.replaceChildren();
  const refus = verdicts.filter((v) => v.etat === 'refuse').length;
  const dep = verdicts.some((v) => v.etat === 'depasse');
  const tete = refus ? ['v-ko', t('ko_tete', { k: refus, n: verdicts.length })] : dep ? ['v-att', t('dep_tete')] : ['v-ok', t('ok_tete', { n: verdicts.length })];
  r.append(el('div', 'verdict ' + tete[0], tete[1]));
  if (refus && dep) r.append(el('div', 'verdict v-att', t('dep_tete')));
  const tot = [0n, 0n, 0n];
  verdicts.forEach((v) => { if (v.constate) v.constate.forEach((x, i) => { tot[i] += x; }); });
  const ct = el('div', 'carte'); ct.append(el('h2', '', t('total')));
  const ch = el('div', 'chiffres');
  [['imm', tot[0]], ['fen', tot[1]], ['vie', tot[2]]].forEach(([k, x]) => { const d = el('div'); d.append(el('b', '', kas(x)), el('span', '', t(k))); ch.append(d); });
  ct.append(ch, el('p', 'note', t('unite')));
  if (att.emise_le) ct.append(el('p', 'note', t('emise', { d: new Date(Number(att.emise_le) * 1000).toLocaleString(L === 'fr' ? 'fr-FR' : 'en-GB') })));
  r.append(ct);
  att.budgets.forEach((b, i) => {
    const v = verdicts[i], c = el('div', 'carte');
    const h = el('h2', '', String(b.nom || '—'));
    h.append(el('span', 'badge ' + ({ conforme: 'b-ok', depasse: 'b-dep', refuse: 'b-ko' }[v.etat]), t(v.etat)));
    c.append(h);
    if (v.etat === 'refuse') c.append(el('p', 'err', tr(v.raison)));
    else {
      c.append(el('p', 'note', t('vivantes', { n: v.vivantes })));
      const lignes = v.etat === 'depasse' ? [['declare', v.declare], ['constate', v.constate]] : [['constate', v.constate]];
      lignes.forEach(([k, x]) => {
        c.append(el('p', 'note', t(k)));
        const g = el('div', 'chiffres');
        [['imm', x[0]], ['fen', x[1]], ['vie1', x[2]]].forEach(([kk, y]) => { const d = el('div'); d.append(el('b', '', kas(y)), el('span', '', t(kk))); g.append(d); });
        c.append(g);
      });
      c.append(el('p', 'note', t('adr')), el('div', 'mono', v.adresse), el('p', 'note', t('proprio')), el('div', 'mono', v.proprietaire), el('p', 'note', t('noeuds')), el('div', 'mono', v.noeuds.join('  ·  ')));
      if (v.notes.length) { const u = el('ul', 'note'); v.notes.forEach((n) => u.append(el('li', '', tr(n)))); c.append(u); }
      if (b.extensions && typeof b.extensions === 'object') {
        c.append(el('p', 'note', t('extensions')));
        const u = el('ul', 'note'); Object.entries(b.extensions).forEach(([k, x]) => u.append(el('li', 'mono', `${k} : ${typeof x === 'string' ? x : JSON.stringify(x)}`))); c.append(u);
      }
    }
    r.append(c);
  });
  if (Array.isArray(att.non_couvert) && att.non_couvert.length) {
    const c = el('div', 'carte'); c.append(el('h2', '', t('non_couvert')));
    const u = el('ul'); att.non_couvert.forEach((n) => u.append(el('li', 'note', String(n)))); c.append(u); r.append(c);
  }
}

async function noeuds() {
  if (document.querySelector('input[name=noeuds]:checked').value === 'miens') {
    const a = $('n1').value.trim(), b = $('n2').value.trim();
    if (!a || !b || a === b) throw new Error(t('deux_noeuds'));
    return Promise.all([V.noeud(a), V.noeud(b)]);
  }
  const ouverts = [], erreurs = [];
  for (const u of await V.noeudsPublics()) {
    if (ouverts.length === 2) break;
    try { ouverts.push(await V.noeud(u)); } catch (e) { erreurs.push(e.message); }
  }
  if (ouverts.length < 2) { ouverts.forEach((n) => n.fermer()); throw new Error(erreurs.join(' ; ') || '2'); }
  return ouverts;
}

async function verifier() {
  const etat = $('etat'), bouton = $('verifier');
  $('resultat').replaceChildren(); dernier = null;
  const txt = $('texte').value.trim();
  if (!txt) { etat.textContent = t('vide'); return; }
  let att; try { att = JSON.parse(txt); } catch { etat.textContent = t('illisible'); return; }
  if (!att || att.format !== V.FORMAT || !Array.isArray(att.budgets)) { etat.textContent = t('format', { f: String(att && att.format) }); return; }
  bouton.disabled = true; etat.textContent = t('connexion');
  let ns = [];
  try {
    try { ns = await noeuds(); } catch (e) { etat.textContent = t('noeuds_ko', { e: e.message }); return; }
    const verdicts = [];
    for (const [i, b] of att.budgets.entries()) {
      etat.textContent = t('lecture_budget', { i: i + 1, n: att.budgets.length });
      let adr;
      try { adr = V.verifierFiche(b.fiche).adresse; } catch (e) { verdicts.push({ etat: 'refuse', raison: e.message }); continue; }
      try {
        const lectures = await Promise.all(ns.map(async (n) => ({ noeud: n.url, pieces: await V.lirePieces(n, adr) })));
        verdicts.push(V.verdict(b, lectures, BigInt(att.fenetre_daa)));
      } catch (e) { verdicts.push({ etat: 'refuse', raison: e.message }); }
    }
    etat.textContent = '';
    afficher(att, verdicts);
  } finally { ns.forEach((n) => n.fermer()); bouton.disabled = false; }
}

$('langue').onchange = (e) => langue(e.target.value);
document.querySelectorAll('input[name=noeuds]').forEach((r) => { r.onchange = () => { $('mes-noeuds').hidden = r.value !== 'miens' || !r.checked; }; });
$('fichier').onchange = async (e) => { const f = e.target.files[0]; if (f) $('texte').value = await f.text(); };
$('exemple').onclick = async () => {
  try { const r = await fetch(EXEMPLE, { cache: 'no-store' }); if (!r.ok) throw new Error(`HTTP ${r.status}`); $('texte').value = await r.text(); $('etat').textContent = ''; }
  catch (e) { $('etat').textContent = t('exemple_ko', { e: e.message }); }
};
$('verifier').onclick = verifier;
let pref = 'fr'; try { pref = localStorage.getItem('plafond-langue') || (navigator.language || 'fr').slice(0, 2); } catch {}
langue(new URLSearchParams(location.search).get('lang') || pref);
