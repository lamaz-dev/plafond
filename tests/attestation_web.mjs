// Tests de la page de vérification (docs/attestation/verif.js) : mêmes résultats que le code Rust
// (vecteurs produits par `cargo test vecteurs_web -- --ignored`), et refus de chaque triche.
// Lancer : node tests/attestation_web.mjs
import * as V from '../docs/attestation/verif.js';
import fs from 'fs';
import assert from 'assert/strict';

const vs = JSON.parse(fs.readFileSync(new URL('../docs/attestation/vecteurs.json', import.meta.url)));
const fiche = (v) => ({ version: V.VERSION_COFFRE, coffre: { owner: v.owner, agent: v.agent, capacite: v.capacite, periode: v.periode, retour: v.retour }, genese: v.genese, lignee: v.lignee, adresse_coffre: v.adresse_coffre, adresse_depot: v.adresse_depot, max_frais_sompi: v.max_frais_sompi, depot_minimal_sompi: v.depot_minimal_sompi, attestation: v.attestation });
const hex = (b) => Buffer.from(b).toString('hex');
let n = 0;
const t = (nom, f) => { f(); n++; };

t('mêmes scripts, adresses, lignée et signature que le code Rust', () => {
  for (const v of vs) {
    const f = fiche(v);
    assert.equal(hex(V.scriptCoffre(f.coffre)), v.script_coffre);
    const spk = V.spkP2sh(V.scriptCoffre(f.coffre));
    assert.equal(hex(V.scriptDepot(f.coffre, v.lignee, v.max_frais_sompi, spk)), v.script_depot);
    assert.deepEqual(V.verifierFiche(f).adresse, v.adresse_coffre);
  }
});

const refuse = (f, motif) => assert.throws(() => V.verifierFiche(f), motif);
const v0 = vs.find((v) => v.capacite === 50000000) || vs[0];
t('triches sur la fiche', () => {
  refuse({ ...fiche(v0), version: 'v0.9.1' }, /version/);
  refuse({ ...fiche(v0), coffre: { ...fiche(v0).coffre, capacite: v0.capacite + 1 } }, /lignée|adresse/);
  refuse({ ...fiche(v0), coffre: { ...fiche(v0).coffre, periode: v0.periode * 2 } }, /lignée|adresse/);
  refuse({ ...fiche(v0), genese: { ...v0.genese, valeurs: [...v0.genese.valeurs, 1] } }, /lignée|pièces/);
  refuse({ ...fiche(v0), adresse_depot: vs[1].adresse_depot }, /dépôt/);
  const sig = v0.attestation.slice(0, -2) + (v0.attestation.endsWith('00') ? '01' : '00');
  refuse({ ...fiche(v0), attestation: sig }, /signée/);
  // Fiche d'un autre propriétaire présentée avec la clé d'un autre : l'adresse change.
  refuse({ ...fiche(v0), coffre: { ...fiche(v0).coffre, owner: vs[1].owner } }, /lignée|adresse/);
  refuse({ ...fiche(v0), depot_minimal_sompi: v0.capacite - 1 }, /dépôt minimal/);
});

const C = 50000000n, R = 864000n;
t('bornes de la spec', () => {
  assert.deepEqual(V.bornes(3, 500000000, C, R), [150000000n, 500000000n, 500000000n]);
  assert.deepEqual(V.bornes(3, 100000000000n, C, R), [150000000n, 93n * C, 100000000000n]);
  assert.deepEqual(V.bornes(0, 0, C, R), [0n, 0n, 0n]);
  assert.deepEqual(V.bornes(4, 10, C, R), [10n, 10n, 10n]);
});

// Un budget déclaré à partir du vecteur v0 (3 pièces au plus selon sa création).
const b = (pieces, valeur) => {
  const [i, f, m] = V.bornes(pieces, valeur, v0.capacite, v0.periode);
  return { nom: 't', fiche: fiche(v0), pieces_vivantes: pieces, valeur_sompi: String(valeur), ferme: pieces === 0, perte_max: { immediate_sompi: String(i), fenetre_sompi: String(f), mandat_sompi: String(m) } };
};
const lect = (noeud, vals, lig = v0.lignee) => ({ noeud, pieces: vals.map((v, i) => ({ outpoint: `aa:${i}`, valeur: BigInt(v), lignee: lig })) });
const k = v0.genese.valeurs.length;
t('verdicts', () => {
  const vals = Array(k).fill(100000000);
  const tot = 100000000 * k;
  assert.equal(V.verdict(b(k, tot), [lect('a', vals), lect('b', vals)]).etat, 'conforme');
  const baisse = V.verdict(b(k, tot), [lect('a', vals.map(() => 50000000)), lect('b', vals.map(() => 50000000))]);
  assert.equal(baisse.etat, 'conforme'); assert.ok(baisse.notes.some((x) => /baissé/.test(x)));
  assert.equal(V.verdict(b(k, tot), [lect('a', vals.map(() => 900000000)), lect('b', vals.map(() => 900000000))]).etat, 'depasse');
  const ferme = V.verdict(b(k, tot), [lect('a', []), lect('b', [])]);
  assert.equal(ferme.etat, 'conforme'); assert.deepEqual(ferme.constate, [0n, 0n, 0n]);
  assert.equal(V.verdict(b(k, tot), [lect('a', vals), lect('a', vals)]).etat, 'refuse', 'un seul nœud');
  assert.equal(V.verdict(b(k, tot), [lect('a', vals), lect('b', vals.slice(1))]).etat, 'refuse', 'désaccord');
  assert.equal(V.verdict(b(k, tot), [lect('a', [...vals, 1]), lect('b', [...vals, 1])]).etat, 'refuse', 'plus de pièces que créées');
  // Pièces d'une autre lignée à la même adresse : ignorées, avec une note.
  const autre = V.verdict(b(k, tot), [{ noeud: 'a', pieces: [...lect('a', vals).pieces, { outpoint: 'bb:0', valeur: 1n, lignee: 'ff'.repeat(32) }] }, { noeud: 'b', pieces: [...lect('b', vals).pieces, { outpoint: 'bb:0', valeur: 1n, lignee: 'ff'.repeat(32) }] }]);
  assert.equal(autre.etat, 'conforme'); assert.ok(autre.notes.some((x) => /autre/.test(x)));
  // Déclaration trafiquée (sous-déclarée) : démasquée.
  const menteur = b(k, tot); menteur.perte_max = { immediate_sompi: '1', fenetre_sompi: '1', mandat_sompi: '1' };
  assert.equal(V.verdict(menteur, [lect('a', vals), lect('b', vals)]).etat, 'depasse');
  menteur.perte_max.mandat_sompi = 'beaucoup';
  assert.equal(V.verdict(menteur, [lect('a', vals), lect('b', vals)]).etat, 'refuse');
});
t('une vraie attestation produite par le code Rust est vérifiée de bout en bout', () => {
  // Fiches réellement signées (`cargo test demo_attestation -- --ignored`) : protège contre toute
  // différence de format entre l'émetteur Rust et la page (version, champs, encodages).
  const { attestation: a, pieces } = JSON.parse(fs.readFileSync(new URL('../docs/attestation/exemple-attestation.json', import.meta.url)));
  assert.equal(a.format, V.FORMAT);
  for (const b of a.budgets) {
    const p = pieces[b.fiche.adresse_coffre];
    const l = (noeud) => ({ noeud, pieces: p.valeurs.map((v, i) => ({ outpoint: `x:${i}`, valeur: BigInt(v), lignee: p.lignee })) });
    const r = V.verdict(b, [l('a'), l('b')], BigInt(a.fenetre_daa));
    assert.equal(r.etat, 'conforme', `${b.nom} : ${r.raison || ''}`);
    assert.deepEqual(r.constate.map(String), [b.perte_max.immediate_sompi, b.perte_max.fenetre_sompi, b.perte_max.mandat_sompi]);
  }
});

console.log(`attestation_web : ${n} groupes de tests réussis (${vs.length} vecteurs)`);
