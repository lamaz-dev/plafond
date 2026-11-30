// Borne de perte de Plafond : le même calcul que la console (cli/src/main.rs, Regles::calculer_k
// et Regles::maximum_sur ; cli/src/coeur.rs, Coeur::attente). Nombres entiers (BigInt), arrondis
// identiques : le test cli/src/simulateur_tests.rs vérifie l'égalité sur des vecteurs communs
// (docs/simulateur/vecteurs.json), et tools/verifier-simulateur.js côté JavaScript.
"use strict";
const Borne = (() => {
  const JOUR = 864000n; // unités DAA d'un jour (10 par seconde)
  const PIECES_MAX = 4n;

  // Paramètres du contrat pour un budget par période et un maximum par paiement.
  // capacite C = maximum par paiement ; recharge R = ⌈k·C·P / (budget − k·C)⌉.
  function regles(budget, plafond, pieces = 1n, periode = JOUR) {
    if (plafond <= 0n) throw new Error("plafond");
    if (budget < 2n * plafond) throw new Error("moitie");
    if (pieces < 1n || pieces > PIECES_MAX) throw new Error("pieces");
    const kc = pieces * plafond;
    if (budget - kc <= 0n) throw new Error("moitie");
    const recharge = (kc * periode + (budget - kc) - 1n) / (budget - kc);
    return { capacite: plafond, recharge, pieces, budget, periode };
  }

  // Dépense maximale possible sur une durée d (unités DAA) à partir d'un coffre plein :
  // k · (C + ⌊C·d / R⌋).
  function maximumSur(r, d) {
    return r.pieces * (r.capacite + (r.capacite * d) / r.recharge);
  }

  // Au pire sur d, plafonné par l'argent mis de côté.
  function pireSur(r, misDeCote, d) {
    const m = maximumSur(r, d);
    return m < misDeCote ? m : misDeCote;
  }

  // Âge exigé pour dépenser `depense` : ⌈depense · R / C⌉.
  function attente(r, depense) {
    return (depense * r.recharge + r.capacite - 1n) / r.capacite;
  }

  // Un coffre d'une pièce : chaque paiement est accepté ou refusé selon les règles du contrat.
  // `age` est l'âge de la pièce en unités DAA ; un paiement accepté remet l'âge à zéro.
  function coffre(r, misDeCote, agePlein = true) {
    let valeur = misDeCote, age = agePlein ? r.recharge : 0n, depense = 0n;
    return {
      payer(montant) {
        if (montant > r.capacite) return { ok: false, raison: "plafond" };
        if (montant > valeur) return { ok: false, raison: "vide" };
        const a = attente(r, montant);
        if (age < a) return { ok: false, raison: "rythme", dans: a - age };
        valeur -= montant; depense += montant; age = 0n;
        return { ok: true };
      },
      attendre(d) { age += d; },
      get valeur() { return valeur; },
      get depense() { return depense; },
    };
  }

  return { JOUR, regles, maximumSur, pireSur, attente, coffre };
})();
if (typeof module !== "undefined") module.exports = Borne;
