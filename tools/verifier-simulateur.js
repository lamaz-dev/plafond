#!/usr/bin/env node
// Vérifie que le simulateur web (docs/simulateur/borne.js) calcule exactement les bornes de la
// console, sur les vecteurs générés par cli/src/simulateur_tests.rs. Usage : node tools/verifier-simulateur.js
"use strict";
const path = require("path");
const Borne = require(path.join(__dirname, "..", "docs", "simulateur", "borne.js"));
const { cas } = require(path.join(__dirname, "..", "docs", "simulateur", "vecteurs.json"));

let erreurs = 0, controles = 0;
for (const c of cas) {
  const r = Borne.regles(BigInt(c.budget), BigInt(c.plafond), BigInt(c.pieces));
  controles++;
  if (r.recharge !== BigInt(c.recharge)) { erreurs++; console.error(`recharge ${c.budget}/${c.plafond}/${c.pieces} : ${r.recharge} ≠ ${c.recharge}`); }
  for (const [d, m] of c.maximum_sur) {
    controles++;
    const v = Borne.maximumSur(r, BigInt(d));
    if (v !== BigInt(m)) { erreurs++; console.error(`maximum_sur(${d}) ${c.budget}/${c.plafond}/${c.pieces} : ${v} ≠ ${m}`); }
  }
  // Le coffre simulé ne dépense jamais plus que la borne, et s'en approche : un attaquant qui paie le maximum dès
  // que le contrat l'accepte, sur 7 jours, une pièce à la fois (cas à une pièce seulement).
  if (c.pieces === "1") {
    controles++;
    const d = 7n * Borne.JOUR, k = Borne.coffre(r, 10n ** 18n);
    let t = 0n;
    while (t <= d) {
      const p = k.payer(r.capacite);
      if (p.ok) continue;
      if (p.raison !== "rythme" || t + p.dans > d) break;
      k.attendre(p.dans); t += p.dans;
    }
    // jamais au-delà de la borne, et à moins d'un paiement maximum d'elle (la borne est atteinte)
    const borne = Borne.maximumSur(r, d);
    if (k.depense > borne || k.depense <= borne - r.capacite) { erreurs++; console.error(`attaque 7 j ${c.budget}/${c.plafond} : ${k.depense} pour une borne de ${borne}`); }
  }
}
if (erreurs) { console.error(`${erreurs} écart(s) sur ${controles} contrôles`); process.exit(1); }
console.log(`simulateur conforme à la console : ${controles} contrôles`);
