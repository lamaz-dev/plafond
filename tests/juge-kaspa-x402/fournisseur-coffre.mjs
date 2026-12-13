// Fournisseur de fonds « vault-treasury » pour @kaspa-x402/client.
//
// L'agent paie les vendeurs kaspa-x402 au format standard (`exact`, standard-native) depuis un petit
// porte-monnaie P2PK. Ce porte-monnaie n'est alimenté QUE par le coffre, et la dépense de l'agent
// reste bornée par les règles du covenant. Deux modes :
//   - au montant exact (par défaut, sans `plafond`) : chaque achat est précédé d'une recharge égale à
//     montant + frais ; le paiement n'a pas de monnaie rendue et le porte-monnaie est vide au repos.
//     Au plus `maxEnCours` paiements remis et non réglés à la fois (1 par défaut). Pire cas : borne du
//     coffre + ces paiements en cours.
//   - avec `plafond` : le porte-monnaie garde un solde de travail jusqu'au plafond (achats en rafale,
//     une seule recharge pour plusieurs achats). Pire cas : borne du coffre + plafond.
// Dans les deux modes, le verrou « un seul destinataire » du coffre ne s'applique pas au dernier saut.
//
// La construction et la signature de la transaction sont faites par `vault-cli relais-payer` (Rust,
// vérifié contre les vecteurs officiels de kaspa-x402). La clé du porte-monnaie ne passe jamais par ce module.

import { spawn } from "node:child_process";

export const RESEAU = "kaspa:testnet-10";
/** Frais par entrée d'un paiement exact (identiques au relais Rust). */
export const FRAIS_PAR_ENTREE = 300_000n;

/**
 * Plus petite recharge que le coffre peut verser (masse de stockage KIP-9 du paiement du coffre,
 * mesurée par le test Rust `v011_outil_relais_et_quart` : ≈ 2 000 449 sompi ; arrondi au-dessus).
 */
export const RECHARGE_MIN = 2_100_000n;

/**
 * Même sélection que `relais::construire_tx` : les pièces sont prises dans l'ordre jusqu'à couvrir
 * le montant plus les frais des entrées prises. Vrai si les pièces suffisent.
 */
export function piecesSuffisent(pieces, montant) {
  let total = 0n;
  let k = 0n;
  for (const u of pieces) {
    total += BigInt(u.amount);
    k += 1n;
    if (total >= montant + FRAIS_PAR_ENTREE * k) return true;
  }
  return false;
}

/**
 * Mode « au montant exact » : recharge telle que les pièces restantes PLUS la recharge (placée en
 * dernier) paient exactement le montant et les frais, sans monnaie rendue. Le porte-monnaie est
 * vide après le paiement. `null` : les pièces restantes suffisent déjà.
 */
export function rechargeExacte(pieces, montant, maxParPaiement) {
  if (piecesSuffisent(pieces, montant)) return null;
  const solde = pieces.reduce((s, u) => s + BigInt(u.amount), 0n);
  const r = montant + FRAIS_PAR_ENTREE * BigInt(pieces.length + 1) - solde;
  if (r < RECHARGE_MIN) {
    throw new Error(`achat trop petit pour une recharge au montant exact (${r} sompi < ${RECHARGE_MIN}) : utiliser un plafond de porte-monnaie`);
  }
  if (r > maxParPaiement) throw new Error(`recharge de ${r} sompi supérieure au plafond par paiement du coffre (${maxParPaiement})`);
  return r;
}

/** Montant à verser du coffre au porte-monnaie (même règle que `relais::recharge_necessaire`). */
export function rechargeNecessaire(solde, besoin, plafond, maxParPaiement) {
  if (solde >= besoin) return null;
  if (besoin > plafond) throw new Error(`paiement de ${besoin} sompi supérieur au plafond du porte-monnaie (${plafond})`);
  const r = plafond - solde < maxParPaiement ? plafond - solde : maxParPaiement;
  if (solde + r < besoin) throw new Error("recharge impossible en un seul paiement du coffre");
  return r;
}

/** Signataire : appelle `vault-cli relais-payer` et renvoie un ExactTransactionPaymentResult. */
export function signataireRust({ binaire, args = ["relais-payer"], env = {} }) {
  return (request, utxos) =>
    new Promise((resolve, reject) => {
      const p = spawn(binaire, args, { env: { ...process.env, ...env }, stdio: ["pipe", "pipe", "pipe"] });
      let out = "";
      let err = "";
      p.stdout.on("data", (d) => (out += d));
      p.stderr.on("data", (d) => (err += d));
      p.on("error", reject);
      p.on("close", (code) => {
        if (code !== 0) return reject(new Error(`relais-payer : ${err.trim() || `code ${code}`}`));
        try { resolve(JSON.parse(out)); } catch (e) { reject(e); }
      });
      p.stdin.end(JSON.stringify({ request, utxos }));
    });
}

const cle = (op) => `${op.txid.toLowerCase()}:${op.index}`;
const nonPrisEnCharge = (quoi) => () => {
  throw new Error(`${quoi} : non pris en charge par le fournisseur coffre (exact standard-native uniquement)`);
};

export class FournisseurCoffre {
  networkId = RESEAU;
  sourceKind = "vault-treasury";
  #tentatives = new Map();
  #reservees = new Map(); // outpoint → attemptId
  // Une seule préparation à la fois : deux demandes simultanées ne lisent pas le même solde (deux
  // recharges, porte-monnaie au-delà du plafond) et ne choisissent pas les mêmes pièces.
  #file = Promise.resolve();

  /**
   * @param {object} o
   * @param {string} o.adresse       adresse P2PK du porte-monnaie de l'agent
   * @param {string} o.clePublique   clé x-only du porte-monnaie (hex)
   * @param {object} o.chaine        { getUtxos(addresses), getUtxo(outpoint), getVirtualDaaScore(), sendTransaction(tx) }
   * @param {object} o.coffre        { recharger(sompi: bigint, adresse: string): Promise<void> } — paiement du coffre vers le porte-monnaie
   * @param {bigint} [o.plafond]     solde maximal du porte-monnaie ; absent = mode au montant exact
   * @param {number} [o.maxEnCours]  mode exact : paiements remis et non réglés à la fois (défaut 1)
   * @param {bigint} o.maxParPaiement plafond par paiement du coffre
   * @param {Function} o.signer      (request, utxos) => Promise<ExactTransactionPaymentResult>
   */
  constructor({ adresse, clePublique, chaine, coffre, plafond, maxParPaiement, signer, maxEnCours = 1 }) {
    Object.assign(this, { adresse, clePublique, chaine, coffre, plafond, maxParPaiement, signer, maxEnCours });
    this.exact = plafond === undefined || plafond === null;
  }

  async getPublicIdentity() {
    return { address: this.adresse, publicKey: this.clePublique };
  }

  async #piecesLibres() {
    const toutes = await this.chaine.getUtxos([this.adresse]);
    return toutes.filter((u) => !u.covenantId && !this.#reservees.has(cle(u.outpoint)));
  }

  payExactTransaction(request) {
    // Demandes traitées l'une après l'autre ; la même tentative envoyée deux fois (message en double)
    // attend la première et reçoit le même artefact signé.
    const suite = this.#file.then(() => this.#payer(request));
    this.#file = suite.catch(() => {});
    return suite;
  }

  async #payer(request) {
    // Une tentative = un seul artefact signé ; un changement de termes est refusé avant toute signature.
    const id = request.attemptId.toLowerCase();
    const deja = this.#tentatives.get(id);
    if (deja) {
      if (deja.intentHash !== request.intentHash.toLowerCase()) throw new Error("termes du paiement modifiés pour une même tentative");
      return structuredClone(deja.resultat);
    }
    if (request.profile !== "standard-native") throw new Error("le relais ne paie qu'en standard-native");
    const resultat = await (this.exact ? this.#preparerExact(request) : this.#preparerPlafond(request));
    console.log(`Transaction de paiement signée ${new Date().toISOString()} : tentative ${id}, transaction ${resultat.transactionId ?? "?"}, entrées ${resultat.inputOutpoints.map((o) => `${o.txid ?? o.transactionId}:${o.index}`).join(", ")}`);
    for (const op of resultat.inputOutpoints) this.#reservees.set(cle(op), id);
    this.#tentatives.set(id, { intentHash: request.intentHash.toLowerCase(), resultat: structuredClone(resultat) });
    return resultat;
  }

  async #preparerExact(request) {
    // Un paiement remis à un vendeur qui ne l'a pas encore réglé reste de l'argent exposé : on n'en
    // laisse pas plus de `maxEnCours` à la fois. Une tentative est en cours tant qu'une de ses pièces
    // est encore sur la chaîne ; dépensées (règlement du vendeur), elles ne sont plus exposées.
    const presentes = new Set((await this.chaine.getUtxos([this.adresse])).map((u) => cle(u.outpoint)));
    for (const k of [...this.#reservees.keys()]) if (!presentes.has(k)) this.#reservees.delete(k);
    const enCours = new Set(this.#reservees.values()).size;
    if (enCours >= this.maxEnCours) {
      throw new Error("un paiement remis à un vendeur n'est pas encore réglé : réessayer quand il sera confirmé ou expiré");
    }
    const montant = BigInt(request.amount);
    let pieces = await this.#piecesLibres();
    const recharge = rechargeExacte(pieces, montant, this.maxParPaiement);
    if (recharge !== null) {
      const avant = new Set(pieces.map((u) => cle(u.outpoint)));
      await this.coffre.recharger(recharge, this.adresse);
      // Pièces restantes d'abord, recharge en dernier : toutes sont prises, sans monnaie rendue.
      const libres = await this.#piecesLibres();
      pieces = [...libres.filter((u) => avant.has(cle(u.outpoint))), ...libres.filter((u) => !avant.has(cle(u.outpoint)))];
    }
    return this.signer(request, pieces);
  }

  async #preparerPlafond(request) {
    let pieces = await this.#piecesLibres();
    const solde = pieces.reduce((s, u) => s + BigInt(u.amount), 0n);
    const besoin = BigInt(request.amount) + 2n * FRAIS_PAR_ENTREE; // marge pour deux entrées
    // Le plafond porte sur tout le porte-monnaie, pièces réservées comprises : un paiement remis à un
    // vendeur qui ne l'a pas encore diffusé (ou qui le retient) reste de l'argent exposé.
    const reserve = (await this.chaine.getUtxos([this.adresse]))
      .filter((u) => !u.covenantId && this.#reservees.has(cle(u.outpoint)))
      .reduce((s, u) => s + BigInt(u.amount), 0n);
    const plafondLibre = this.plafond > reserve ? this.plafond - reserve : 0n;
    if (solde < besoin && besoin > plafondLibre && besoin <= this.plafond) {
      throw new Error("des paiements remis à des vendeurs ne sont pas encore réglés : réessayer quand ils seront confirmés ou expirés");
    }
    const recharge = rechargeNecessaire(solde, besoin, plafondLibre, this.maxParPaiement);
    if (recharge !== null) {
      await this.coffre.recharger(recharge, this.adresse);
      pieces = await this.#piecesLibres();
    }
    return this.signer(request, pieces);
  }

  async finalizeExactPaymentAttempt({ attemptId, outcome }) {
    // Absent (preuve d'absence) : les pièces redeviennent libres. Accepté : elles sont dépensées pour
    // de bon et ne sont plus sur la chaîne ; la tentative n'est plus « en cours ». Rien d'autre ne
    // libère une réservation.
    const id = attemptId.toLowerCase();
    if (outcome === "absent" || outcome === "accepted") for (const [k, v] of this.#reservees) if (v === id) this.#reservees.delete(k);
  }

  getUtxos(addresses) { return this.chaine.getUtxos(addresses); }
  getUtxo(outpoint) { return this.chaine.getUtxo(outpoint); }
  getVirtualDaaScore() { return this.chaine.getVirtualDaaScore(); }
  sendTransaction(transaction) { return this.chaine.sendTransaction(transaction); }
  async estimateFees() { return { feeSompi: FRAIS_PAR_ENTREE.toString() }; }

  prepareEscrowDeposit = nonPrisEnCharge("prepareEscrowDeposit");
  prepareEscrowTopUp = nonPrisEnCharge("prepareEscrowTopUp");
  async verifyCovenantGenesis() { return null; }
  async verifyCovenantTopUp() { return null; }
}
