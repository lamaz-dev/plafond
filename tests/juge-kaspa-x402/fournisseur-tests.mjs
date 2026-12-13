// Tests hors ligne du fournisseur coffre (relecture du relais, 26 nov. 2026) :
// message en double, demandes simultanées, paiement retenu par un vendeur.
// Lancer : node fournisseur-tests.mjs
import assert from "node:assert/strict";
import { FournisseurCoffre } from "./fournisseur-coffre.mjs";

const ADR = "kaspatest:porte-monnaie";
let n = 0;
const attendre = (ms) => new Promise((r) => setTimeout(r, ms));

// Chaîne simulée : les pièces du porte-monnaie ; le coffre y ajoute une pièce à chaque recharge.
function monde({ solde = [], plafond = 100_000_000n, maxParPaiement = 60_000_000n } = {}) {
  const pieces = solde.map((a) => ({ outpoint: { txid: `${(++n).toString(16).padStart(64, "0")}`, index: 0 }, amount: a.toString() }));
  const recharges = [];
  const chaine = {
    async getUtxos() { await attendre(5); return pieces.map((p) => ({ ...p })); },
  };
  const coffre = {
    async recharger(sompi) {
      await attendre(20); // le temps que la recharge soit vue : une course, si elle existe, passe ici
      recharges.push(sompi);
      pieces.push({ outpoint: { txid: `${(++n).toString(16).padStart(64, "0")}`, index: 0 }, amount: sompi.toString() });
    },
  };
  // Signataire simulé : prend les pièces dans l'ordre jusqu'au montant ; chaque appel = une transaction neuve.
  let signatures = 0;
  const signer = async (request, utxos) => {
    await attendre(10);
    signatures++;
    let s = 0n;
    const prises = [];
    for (const u of utxos) { if (s >= BigInt(request.amount) + 600_000n) break; prises.push(u.outpoint); s += BigInt(u.amount); }
    if (s < BigInt(request.amount)) throw new Error("pas assez de pièces");
    return { transactionId: `${(++n).toString(16).padStart(64, "0")}`, inputOutpoints: prises, paymentOutputIndex: 0 };
  };
  const f = new FournisseurCoffre({ adresse: ADR, clePublique: "00", chaine, coffre, plafond, maxParPaiement, signer, pasMs: 1, attenteRechargeMs: 200, maintenant });
  return { f, pieces, recharges, signatures: () => signatures };
}
let decalage = 0; // avance l'horloge simulée sans attendre
const maintenant = () => Date.now() + decalage;
const demande = (id, amount, intent = "aa", dansMs = 60_000) => ({ attemptId: id, intentHash: intent, profile: "standard-native", amount: amount.toString(), authorizationExpiresAt: new Date(maintenant() + dansMs).toISOString() });
const entrees = (r) => r.inputOutpoints.map((o) => `${o.txid}:${o.index}`);
let ok = 0;
async function test(nom, fn) { await fn(); ok++; console.log(`ok - ${nom}`); }

await test("message en double : la même tentative envoyée deux fois en même temps donne un seul paiement", async () => {
  const m = monde({ solde: [50_000_000n] });
  const [a, b] = await Promise.all([m.f.payExactTransaction(demande("t1", 10_000_000n)), m.f.payExactTransaction(demande("t1", 10_000_000n))]);
  assert.equal(a.transactionId, b.transactionId);
  assert.equal(m.signatures(), 1);
});

await test("même tentative, termes changés : refusé", async () => {
  const m = monde({ solde: [50_000_000n] });
  await m.f.payExactTransaction(demande("t1", 10_000_000n, "aa"));
  await assert.rejects(m.f.payExactTransaction(demande("t1", 10_000_000n, "bb")), /termes/);
});

await test("deux achats simultanés : jamais les mêmes pièces, porte-monnaie jamais au-delà de son plafond", async () => {
  const m = monde({ solde: [], plafond: 100_000_000n, maxParPaiement: 60_000_000n });
  const [a, b] = await Promise.all([m.f.payExactTransaction(demande("t1", 20_000_000n)), m.f.payExactTransaction(demande("t2", 20_000_000n))]);
  assert.equal(entrees(a).filter((e) => entrees(b).includes(e)).length, 0, "pièces partagées");
  const total = m.pieces.reduce((s, p) => s + BigInt(p.amount), 0n);
  assert.ok(total <= 100_000_000n, `porte-monnaie à ${total} (recharges ${m.recharges})`);
});

await test("paiement retenu par un vendeur : il compte dans le plafond, la recharge suivante est réduite", async () => {
  const m = monde({ solde: [], plafond: 100_000_000n, maxParPaiement: 100_000_000n });
  await m.f.payExactTransaction(demande("t1", 90_000_000n)); // recharge 100, paiement 90 remis puis retenu
  await assert.rejects(m.f.payExactTransaction(demande("t2", 90_000_000n)), /pas encore réglés/);
  const total = m.pieces.reduce((s, p) => s + BigInt(p.amount), 0n);
  assert.ok(total <= 100_000_000n, `porte-monnaie à ${total}`);
  // Le client constate l'absence (expiration) : pièces libérées, le paiement suivant les redépense,
  // ce qui rend inutilisable la transaction retenue.
  await m.f.finalizeExactPaymentAttempt({ attemptId: "t1", outcome: "absent" });
  const r = await m.f.payExactTransaction(demande("t3", 90_000_000n));
  assert.ok(entrees(r).length > 0);
  assert.equal(m.recharges.length, 1, "aucune recharge de plus : les pièces libérées suffisent");
});

await test("une erreur ne bloque pas la file", async () => {
  const m = monde({ solde: [50_000_000n] });
  await assert.rejects(m.f.payExactTransaction({ ...demande("t1", 1n), profile: "autre" }));
  const r = await m.f.payExactTransaction(demande("t2", 10_000_000n));
  assert.ok(r.transactionId);
});

// --- Mode au montant exact (sans plafond) -----------------------------------------------------
import { RECHARGE_MIN, FRAIS_PAR_ENTREE as F } from "./fournisseur-coffre.mjs";

// Signataire qui reproduit la sélection de `relais::construire_tx` et rend la monnaie calculée.
function mondeExact({ solde = [], maxParPaiement = 60_000_000n, maxEnCours, retardRecharge = 0 } = {}) {
  const pieces = solde.map((a) => ({ outpoint: { txid: `${(++n).toString(16).padStart(64, "0")}`, index: 0 }, amount: a.toString() }));
  const recharges = [];
  const monnaies = [];
  const remis = [];
  const chaine = { async getUtxos() { await attendre(5); return pieces.map((p) => ({ ...p })); } };
  // Règlement par le vendeur : les pièces des paiements remis sont dépensées.
  const regler = () => { for (const u of remis.splice(0)) pieces.splice(pieces.findIndex((p) => p.outpoint.txid === u.outpoint.txid), 1); };
  const coffre = {
    async recharger(sompi) {
      await attendre(20);
      recharges.push(sompi);
      const piece = { outpoint: { txid: `${(++n).toString(16).padStart(64, "0")}`, index: 0 }, amount: sompi.toString() };
      // Nœud en retard : la pièce n'apparaît qu'après `retardRecharge` ms.
      if (retardRecharge) setTimeout(() => pieces.push(piece), retardRecharge); else pieces.push(piece);
    },
  };
  const signer = async (request, utxos) => {
    const m = BigInt(request.amount);
    let s = 0n;
    const prises = [];
    for (const u of utxos) {
      prises.push(u);
      s += BigInt(u.amount);
      if (s >= m + F * BigInt(prises.length)) break;
    }
    const frais = F * BigInt(prises.length);
    if (s < m + frais) throw new Error("porte-monnaie insuffisant");
    monnaies.push(s - m - frais);
    remis.push(...prises); // remis au vendeur, pas encore réglé : les pièces restent sur la chaîne
    return { transactionId: `${(++n).toString(16).padStart(64, "0")}`, inputOutpoints: prises.map((u) => u.outpoint), paymentOutputIndex: 0 };
  };
  const f = new FournisseurCoffre({ adresse: ADR, clePublique: "00", chaine, coffre, maxParPaiement, signer, maxEnCours, pasMs: 1, attenteRechargeMs: 100, maintenant });
  const restant = () => { regler(); return pieces.reduce((s, p) => s + BigInt(p.amount), 0n); };
  return { f, recharges, monnaies, restant, regler };
}

await test("exact : recharge = montant + frais, aucune monnaie rendue, porte-monnaie vide après l'achat", async () => {
  const m = mondeExact();
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  assert.deepEqual(m.recharges, [20_000_000n + F]);
  assert.deepEqual(m.monnaies, [0n]);
  assert.equal(m.restant(), 0n);
});

await test("exact : un 2e achat attend que le 1er soit réglé (au plus un paiement en cours)", async () => {
  const m = mondeExact();
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  await assert.rejects(m.f.payExactTransaction(demande("t2", 20_000_000n)), /pas encore réglé/);
  assert.equal(m.recharges.length, 1, "aucune recharge pour l'achat refusé");
  // Le vendeur règle : les pièces de t1 quittent la chaîne, t1 n'est plus en cours.
  m.regler();
  await m.f.payExactTransaction(demande("t2", 30_000_000n));
  assert.deepEqual(m.recharges, [20_000_000n + F, 30_000_000n + F]);
  assert.equal(m.restant(), 0n);
});

await test("exact : achats simultanés, le second est refusé avant toute recharge", async () => {
  const m = mondeExact();
  const r = await Promise.allSettled([m.f.payExactTransaction(demande("t1", 20_000_000n)), m.f.payExactTransaction(demande("t2", 20_000_000n))]);
  assert.deepEqual(r.map((x) => x.status), ["fulfilled", "rejected"]);
  assert.equal(m.recharges.length, 1);
});

await test("exact : un paiement retenu par le vendeur bloque l'achat suivant jusqu'à la preuve d'absence", async () => {
  const m = mondeExact();
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  await assert.rejects(m.f.payExactTransaction(demande("t2", 20_000_000n)), /pas encore réglé/);
  await m.f.finalizeExactPaymentAttempt({ attemptId: "t1", outcome: "absent" });
  // La pièce de t1, libérée, est reprise par t2 : la transaction retenue devient inutilisable.
  const r = await m.f.payExactTransaction(demande("t2", 20_000_000n));
  assert.equal(m.recharges.length, 1, "aucune recharge de plus");
  assert.equal(r.inputOutpoints.length, 1);
});

await test("exact : maxEnCours = 2 autorise deux paiements en cours, pas trois", async () => {
  const m = mondeExact({ maxEnCours: 2 });
  await m.f.payExactTransaction(demande("t1", 10_000_000n));
  await m.f.payExactTransaction(demande("t2", 10_000_000n));
  await assert.rejects(m.f.payExactTransaction(demande("t3", 10_000_000n)), /pas encore réglé/);
});

await test("exact : une pièce restante (paiement abandonné) est reprise, toujours sans monnaie rendue", async () => {
  const m = mondeExact({ solde: [5_000_000n] });
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  assert.deepEqual(m.recharges, [20_000_000n + 2n * F - 5_000_000n]);
  assert.deepEqual(m.monnaies, [0n]);
  assert.equal(m.restant(), 0n);
});

await test("exact : une pièce restante qui suffit évite la recharge", async () => {
  const m = mondeExact({ solde: [20_000_000n + F] });
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  assert.deepEqual(m.recharges, []);
  assert.equal(m.restant(), 0n);
});

await test("exact : achat trop petit pour une recharge exacte, ou au-delà du plafond par paiement du coffre : refusé sans recharge", async () => {
  const m = mondeExact({ maxParPaiement: 50_000_000n });
  await assert.rejects(m.f.payExactTransaction(demande("t1", RECHARGE_MIN - F - 1n)), /trop petit/);
  await assert.rejects(m.f.payExactTransaction(demande("t2", 50_000_000n)), /plafond par paiement/);
  assert.deepEqual(m.recharges, []);
});

await test("exact : une autorisation expirée depuis plus d'une minute ne bloque plus les achats (pièce reprise)", async () => {
  const m = mondeExact();
  await m.f.payExactTransaction(demande("t1", 20_000_000n));
  await assert.rejects(m.f.payExactTransaction(demande("t2", 20_000_000n)), /pas encore réglé/);
  decalage += 60_000 + 61_000; // expiration de t1 (60 s) + délai de grâce (60 s)
  const r = await m.f.payExactTransaction(demande("t3", 20_000_000n));
  assert.equal(m.recharges.length, 1, "la pièce de t1 est reprise, aucune recharge de plus");
  assert.equal(r.inputOutpoints.length, 1);
});

await test("exact : autorisation trop proche de l'expiration : refusée avant toute recharge", async () => {
  const m = mondeExact();
  await assert.rejects(m.f.payExactTransaction(demande("t1", 20_000_000n, "aa", 5_000)), /expirée ou sur le point/);
  assert.deepEqual(m.recharges, []);
});

await test("exact : recharge lente (nœud en retard) : jamais de seconde recharge, l'achat suivant utilise la première", async () => {
  const m = mondeExact({ retardRecharge: 300 });
  await assert.rejects(m.f.payExactTransaction(demande("t1", 20_000_000n)), /pas encore visible/);
  await assert.rejects(m.f.payExactTransaction(demande("t2", 20_000_000n)), /pas encore visible/);
  assert.equal(m.recharges.length, 1, "une seule recharge");
  await attendre(350);
  await m.f.payExactTransaction(demande("t3", 20_000_000n));
  assert.equal(m.recharges.length, 1, "toujours une seule recharge");
  assert.deepEqual(m.monnaies, [0n]);
  assert.equal(m.restant(), 0n);
});

console.log(`${ok} tests du fournisseur coffre réussis`);
