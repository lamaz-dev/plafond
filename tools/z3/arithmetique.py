#!/usr/bin/env python3
"""Arithmétique du cœur v0.9.2, prouvée par le solveur Z3 sur TOUS les entiers de 64 bits.

    python3 tools/z3/arithmetique.py              # preuves à 64 bits + recoupement à 8 et 10 bits
    python3 tools/z3/arithmetique.py --rapide     # preuves à 64 bits seulement
    python3 tools/z3/arithmetique.py --eclate64   # tente en plus l'éclatement en bits à 64 bits

Ce qui est modélisé (spec/coeur-bytecode-v0.9.2.md, octets 51-83, 116-159 et 337-415) :

    garde   : period < 2^32  &&  capacity <= (2^63 - 1) / period          (les deux côtés calculés)
    depense : spent = entrée - sortie 1            (pay)
              frais = entrée - sortie 0 - sortie 1 (retrait partiel)
    plafond : depense <= capacity
    delai   : ((depense * period + capacity) - 1) / capacity             (dans cet ordre)
    ajout du compilateur : 0 <= delai < 2^32
    verrou  : OpCheckSequenceVerify, puis la règle de consensus du verrou relatif

Le moteur (kaspa-txscript 2.2.0, opcodes/mod.rs) calcule en entiers signés de 64 bits avec
checked_add / checked_sub / checked_mul / checked_div : tout dépassement, et toute division par
zéro, est une ERREUR (la dépense est refusée), jamais un enroulement. La division tronque vers
zéro. C'est ce que fait la classe Moteur ci-dessous : chaque opération rend le résultat sur 64 bits
ET la condition « pas d'erreur », calculée sur 128 bits.

Chaque énoncé est écrit une seule fois, pour une largeur W quelconque (2^32 devient 2^(W/2),
2^63 - 1 devient 2^(W-1) - 1) et pour deux écritures du moteur (classe Moteur) :
  - écriture « entier », W = 64 : c'est la preuve. Chaque valeur est un entier mathématique tenu
    dans [-2^63, 2^63 - 1], chaque opération qui en sort est une erreur. Aucun dépassement n'est
    supposé absent : il est soit prouvé impossible, soit compté comme un refus du moteur ;
  - écriture « bits », W = 64 : vecteurs de 64 bits éclatés en bits, pour les énoncés sans
    produit ni quotient de deux inconnues (verrou, soustractions, gel, absorb). Les autres ne se
    terminent pas par cette voie à 64 bits (option --eclate64 pour le constater) ;
  - écriture « bits » ET « entier », W = 8 et 10 : tous les énoncés, par l'éclatement en bits, qui
    ne partage pas de code de décision avec l'arithmétique entière. Les verdicts doivent être les
    mêmes : c'est le recoupement de l'écriture entière ;
  - quand Z3 rend un exemple (SAT), l'exemple est REJOUÉ par un moteur de référence écrit en
    Python pur (fonction `rejouer`), indépendant de Z3.

Sortie : une ligne par énoncé. PROUVÉ (UNSAT) = aucun contre-exemple n'existe.
TÉMOIN = un exemple était attendu, il est affiché. Code de retour 0 si tout est conforme.
"""
import sys
import time

from z3 import (And, BitVec, BitVecVal, BoolVal, Extract, If, Implies, Int, IntVal, Not, Or, SignExt,
                SimpleSolver, SolverFor, ULE, ZeroExt, sat, unsat)

DELAI_MS = 300_000


# ------------------------------------------------------------------ le moteur, à l'identique

class Moteur:
    """Arithmétique du moteur de script sur W bits signés, avec ses erreurs. Deux écritures du même
    moteur, choisies par `ecriture` :
      - "entier" : chaque valeur est un entier mathématique contraint à [-2^(W-1), 2^(W-1) - 1] ;
        une opération dont le résultat exact sort de cet intervalle est une erreur. C'est la
        définition même de checked_add / checked_sub / checked_mul / checked_div ;
      - "bits"   : chaque valeur est un vecteur de W bits ; le résultat est celui de la machine et
        la condition « pas d'erreur » est calculée sur 2W bits.
    Les énoncés ne voient que cette interface : ils sont écrits une seule fois."""

    def __init__(self, w, ecriture):
        self.w, self.ecriture = w, ecriture
        self.MAX, self.MIN, self.DEMI = 2 ** (w - 1) - 1, -(2 ** (w - 1)), 2 ** (w // 2)
        self.max, self.min, self.demi = self.cst(self.MAX), self.cst(self.MIN), self.cst(self.DEMI)
        self.erreurs = []       # (nom, condition « pas d'erreur »)
        self.definitions = []   # domaine des variables, et définition des quotients (écriture entière)
        self.n = 0

    # -- valeurs
    def cst(self, n):
        return IntVal(n) if self.ecriture == "entier" else BitVecVal(n, self.w)

    def var(self, nom, signe=True):
        """Élément de pile (signé) ou compteur du réseau (non signé : âge, séquence)."""
        if self.ecriture == "bits":
            return BitVec(nom, self.w)
        x = Int(nom)
        self.definitions.append(And(x >= self.MIN, x <= self.MAX) if signe else And(x >= 0, x < 2 ** self.w))
        return x

    # -- calcul exact, sans limite de taille (2W bits en écriture « bits »), pour ÉNONCER les propriétés
    def large(self, x):
        return x if self.ecriture == "entier" else SignExt(self.w, x)

    def large_ns(self, x):      # idem pour une valeur non signée
        return x if self.ecriture == "entier" else ZeroExt(self.w, x)

    def _tient(self, x2):
        return And(x2 >= self.large(self.min), x2 <= self.large(self.max))

    def _quotient(self, a, b):
        """Quotient tronqué vers zéro de a par b (b != 0), en écriture entière : q tel que
        a = q × b + r, |r| < |b|, r du signe de a."""
        self.n += 1
        q, r = Int(f"q{self.n}"), Int(f"r{self.n}")
        self.definitions.append(Implies(b != 0, And(a == q * b + r,
                                                    If(b > 0, And(-b < r, r < b), And(b < r, r < -b)),
                                                    If(a >= 0, r >= 0, r <= 0))))
        return q

    def div_exacte(self, a, b):
        """Quotient tronqué de deux valeurs larges (côté outil : entiers de 128 bits)."""
        return self._quotient(a, b) if self.ecriture == "entier" else a / b

    # -- opcodes
    def add(self, a, b, nom):   # OpAdd : checked_add
        self.erreurs.append((nom, self._tient(self.large(a) + self.large(b))))
        return a + b

    def sub(self, a, b, nom):   # OpSub : checked_sub
        self.erreurs.append((nom, self._tient(self.large(a) - self.large(b))))
        return a - b

    def mul(self, a, b, nom):   # OpMul : checked_mul
        self.erreurs.append((nom, self._tient(self.large(a) * self.large(b))))
        return a * b

    def div(self, a, b, nom):   # OpDiv : checked_div (zéro, ou MIN / -1), troncature vers zéro
        self.erreurs.append((nom, And(b != 0, Not(And(a == self.min, b == self.cst(-1))))))
        return self._quotient(a, b) if self.ecriture == "entier" else a / b   # bvsdiv tronque vers zéro

    def sans_erreur(self, *noms):
        return And([c for (n, c) in self.erreurs if not noms or n in noms])

    # -- compteurs non signés du réseau
    def inf_ns(self, a, b):     # a <= b, non signé
        return a <= b if self.ecriture == "entier" else ULE(a, b)

    def bas(self, x):           # x & SEQUENCE_LOCK_TIME_MASK (x >= 0)
        return x % self.DEMI if self.ecriture == "entier" else x & BitVecVal(self.DEMI - 1, self.w)

    def bit_haut_nul(self, x):  # x & SEQUENCE_LOCK_TIME_DISABLED == 0 (x non signé)
        return x < 2 ** (self.w - 1) if self.ecriture == "entier" else Extract(self.w - 1, self.w - 1, x) == 0


def regle(m, depense, C, R):
    """La règle du rythme telle que compilée, commune à `pay` et au retrait partiel.
    Rend (garde, plafond, delai, intervalle du compilateur)."""
    garde = And(R < m.demi, C <= m.div(m.max, R, "MAX/R"))
    plafond = depense <= C
    produit = m.mul(depense, R, "s*R")
    somme = m.add(produit, C, "s*R+C")
    moins1 = m.sub(somme, m.cst(1), "s*R+C-1")
    delai = m.div(moins1, C, "/C")
    intervalle = And(delai >= 0, delai < m.demi)      # OpWithin, ajout du compilateur
    return garde, plafond, delai, intervalle


def verrou(m, d, seq, age):
    """Pour un délai d DÉJÀ dans [0, 2^32) (le contrôle du compilateur précède toujours
    OpCheckSequenceVerify) : l'opcode refuse si le bit 63 de d ou de la séquence est levé, compare
    les 32 bits bas, puis le réseau exige séquence & masque <= âge de la pièce
    (spec/borne-de-perte-v0.6.md, §2). Hors de [0, 2^32) ce modèle ne vaut pas : l'opcode lit les
    octets bruts de d, dont le codage des négatifs n'est pas celui d'un complément à deux."""
    return And(m.bit_haut_nul(seq),
               m.inf_ns(m.bas(d), m.bas(seq)),
               m.inf_ns(m.bas(seq), age))


class Cas:
    """Variables et expressions d'une dépense : `pay` ou retrait partiel."""

    def __init__(self, w, ecriture, entree):
        m = self.m = Moteur(w, ecriture)
        self.entree = entree
        self.C, self.R = m.var("C"), m.var("R")
        self.v = m.var("v")                 # valeur de la pièce dépensée
        self.o0 = m.var("o0")               # sortie 0
        self.o1 = m.var("o1")               # sortie 1
        self.seq = m.var("seq", False)      # séquence de l'entrée, choisie par le signataire
        self.age = m.var("age", False)      # âge réel de la pièce (score d'acceptation − score de création)
        self.d = m.var("d")                 # un délai quelconque, pour le lemme du verrou
        # Montants : entiers positifs que le moteur lit comme des entiers signés (au plus 2^63 - 1,
        # et en pratique au plus l'offre totale, 2,9 × 10^18 sompi).
        self.montants = And(self.v >= 0, self.o0 >= 0, self.o1 >= 0)
        # Consensus : une seule entrée, deux sorties, sorties <= entrées (calcul exact).
        self.consensus = m.large(self.o0) + m.large(self.o1) <= m.large(self.v)
        if entree == "pay":
            self.s = m.sub(self.v, self.o1, "depense")
            self.forme = BoolVal(True)
        else:  # retrait partiel : frais = valeur - sortie 0 - sortie 1, branche prise si sortie 0 < valeur
            self.s = m.sub(m.sub(self.v, self.o0, "depense"), self.o1, "depense'")
            self.forme = self.o0 < self.v
        self.garde, self.plafond, self.delai, self.intervalle = regle(m, self.s, self.C, self.R)
        # Le calcul va au bout sans erreur du moteur.
        self.calcul = m.sans_erreur()
        # Tout ce que le script exige de l'arithmétique, hors verrou.
        self.script = And(self.forme, self.garde, self.plafond, self.calcul, self.intervalle)
        # Dépense acceptée par le script ET par le réseau : il existe une séquence qui convient,
        # c'est-à-dire (lemmes B2 et B3, le délai étant dans [0, 2^32)) : délai <= âge.
        self.accepte = And(self.script, m.inf_ns(self.delai, self.age))
        # Côté outil (cli/src/coeur.rs, `immediate`) : floor(C × âge / R) en 128 bits, borné par C.
        self.C2, self.R2, self.s2 = m.large(self.C), m.large(self.R), m.large(self.s)
        self.age2 = m.large_ns(self.age)
        self.outil = And(self.s <= self.C, self.s2 <= m.div_exacte(self.C2 * self.age2, self.R2))
        # Garde de l'outil à la création (`Coeur::verifier`) : C > 0, 0 < R < 2^32, C × (R + 1) <= MAX.
        self.verifier = And(self.C > 0, self.R > 0, self.R < m.demi,
                            self.C2 * (self.R2 + m.large(m.cst(1))) <= m.large(m.max))
        self.vars = [self.C, self.R, self.v, self.o0, self.o1, self.seq, self.age]


# ------------------------------------------------------------------ moteur de référence (Python pur)

def rejouer(w, entree, val):
    """Rejoue une dépense avec des entiers Python, sans Z3. Rend un dictionnaire de faits."""
    MAX, MIN, DEMI = 2 ** (w - 1) - 1, -(2 ** (w - 1)), 2 ** (w // 2)
    C, R, v, o0, o1, seq, age = (val[k] for k in ("C", "R", "v", "o0", "o1", "seq", "age"))
    f = {"erreur": None, "accepte": False}

    def borne(x, nom):
        if not MIN <= x <= MAX:
            raise ArithmeticError(nom)
        return x

    def tdiv(a, b, nom):
        if b == 0 or (a == MIN and b == -1):
            raise ArithmeticError(nom)
        q = abs(a) // abs(b)
        return q if (a >= 0) == (b > 0) else -q

    try:
        garde = (R < DEMI) & (C <= tdiv(MAX, R, "MAX/R"))
        s = borne(v - o1, "depense") if entree == "pay" else borne(borne(v - o0, "depense") - o1, "depense'")
        f["depense"] = s
        forme = True if entree == "pay" else o0 < v
        produit = borne(s * R, "s*R")
        somme = borne(produit + C, "s*R+C")
        delai = tdiv(borne(somme - 1, "s*R+C-1"), C, "/C")
        f["delai"] = delai
        ok = forme and garde and s <= C and 0 <= delai < DEMI
        seq_u = seq % 2 ** w
        lock = seq_u >> (w - 1) == 0 and delai <= (seq_u & (DEMI - 1)) <= age % 2 ** w
        f["script"] = ok
        f["accepte"] = ok and lock
    except ArithmeticError as e:
        f["erreur"] = str(e)
    if C > 0 and R > 0 and "depense" in f:
        f["outil"] = f["depense"] <= C and f["depense"] <= (C * (age % 2 ** w)) // R
    return f


# ------------------------------------------------------------------ les énoncés

def enonces(w, ecriture, entree):
    """Liste de (code, texte, attendu, contraintes, vérification du témoin, sans produit).
    attendu = unsat : les contraintes décrivent un contre-exemple, il ne doit pas en exister.
    attendu = sat   : un exemple doit exister ; il est rejoué par `rejouer`."""
    E = []
    k = Cas(w, ecriture, entree)
    m = k.m
    base = And(k.montants, k.consensus)      # ce que le réseau garantit sur les montants
    s_ = "spent" if entree == "pay" else "frais"
    d_ok = And(k.d >= 0, k.d < m.demi)
    temoin = verrou(m, k.delai, k.seq, k.age)   # pour les exemples : une séquence concrète

    def e(code, texte, attendu, contraintes, verif=None, sans_produit=False):
        E.append((code, texte, attendu, contraintes, verif, sans_produit))

    # --- A. Débordements ---------------------------------------------------------------------
    e("A0", f"le réseau donne {s_} >= 0, et le calcul de {s_} ne déborde pas", unsat,
      [base, k.forme, Or(k.s < 0, Not(m.sans_erreur("depense", "depense'")))], sans_produit=True)
    e("A1", f"gardes du contrat => {s_} × period ne déborde pas", unsat,
      [base, k.forme, k.garde, m.sans_erreur("MAX/R"), k.plafond, Not(m.sans_erreur("s*R"))])
    e("A2", f"gardes du contrat SEULES : {s_} × period + capacity PEUT déborder (le moteur refuse alors la dépense)", sat,
      [base, k.forme, k.garde, m.sans_erreur("MAX/R"), k.plafond, k.C > 0, k.R == 1,
       Not(m.sans_erreur("s*R+C"))],
      lambda f: f["erreur"] == "s*R+C" and not f["accepte"])
    e("A3", "gardes du contrat + garde de l'outil C × (R + 1) <= 2^63 - 1 => AUCUNE erreur de calcul", unsat,
      [base, k.forme, k.verifier, k.plafond, Not(k.calcul)])
    e("A4", "sans la garde de l'outil, le seul débordement possible est celui de A2 (la somme)", unsat,
      [base, k.forme, k.garde, m.sans_erreur("MAX/R"), k.plafond, k.C > 0,
       m.sans_erreur("s*R+C"), Not(k.calcul)])

    # --- B. Délai -----------------------------------------------------------------------------
    e("B1", "gardes passées, calcul sans erreur => 0 <= délai <= period < 2^32 (le contrôle ajouté par le compilateur ne refuse rien de plus)", unsat,
      [base, k.forme, k.garde, k.plafond, k.calcul,
       Not(And(k.delai >= 0, k.delai <= k.R, k.R < m.demi, k.intervalle))])
    e("B2", "verrou : pour tout délai d de [0, 2^32), si une séquence est acceptée par l'opcode et par le réseau alors d <= âge", unsat,
      [d_ok, verrou(m, k.d, k.seq, k.age), Not(m.inf_ns(k.d, k.age))], sans_produit=True)
    e("B3", "verrou, réciproque : si d <= âge, la séquence = d est acceptée", unsat,
      [d_ok, m.inf_ns(k.d, k.age), Not(verrou(m, k.d, k.d, k.age))], sans_produit=True)

    # --- C. Équivalence exacte avec la règle de l'outil ------------------------------------------
    e("C1", f"SÛRETÉ, sans autre hypothèse : dépense acceptée => C > 0, R > 0, {s_} <= C et {s_} <= floor(C × âge / R)", unsat,
      [base, k.accepte, Not(And(k.C > 0, k.R > 0, k.outil))])
    e("C2", f"sous-produit : dépense acceptée => {s_} × R <= C × âge (inégalité exacte)", unsat,
      [base, k.accepte, Not(k.s2 * k.R2 <= k.C2 * k.age2)])
    e("C3", f"ÉQUIVALENCE (C > 0, R > 0, calcul sans erreur) : âge >= délai compilé <=> {s_} <= floor(C × âge / R)", unsat,
      [base, k.forme, k.C > 0, k.R > 0, k.garde, k.plafond, k.calcul,
       And(k.intervalle, m.inf_ns(k.delai, k.age)) != k.outil])
    e("C4", "l'écart : sans la garde de l'outil, une dépense permise par la formule de l'outil peut être refusée par le moteur (débordement de A2)", sat,
      [base, k.forme, k.C > 0, k.R == 1, k.garde, m.sans_erreur("MAX/R"), k.outil, Not(k.calcul),
       k.seq == k.age, m.inf_ns(k.age, m.cst(m.DEMI - 1))],
      lambda f: f["erreur"] == "s*R+C" and f.get("outil") is True and not f["accepte"])
    e("C5", "ÉQUIVALENCE COMPLÈTE sous la garde de l'outil : dépense acceptée <=> règle de l'outil", unsat,
      [base, k.forme, k.verifier, k.accepte != k.outil])

    # --- D. Réglages aberrants -----------------------------------------------------------------
    e("D1", f"C <= 0 ou R <= 0 : aucune dépense acceptée (avec {s_} >= 0, garanti par le réseau)", unsat,
      [base, Or(k.C <= 0, k.R <= 0), k.accepte])
    e("D2", "R <= 0 et C > 0 : refus par le script seul, sans la règle du réseau sur les montants", unsat,
      [k.R <= 0, k.C > 0, k.accepte])
    e("D3", f"C < 0, R > 0 : c'est la règle du réseau ({s_} >= 0) qui refuse ; sans elle le script accepterait", sat,
      [k.C == -1, k.R == 1, k.accepte, k.montants, temoin],
      lambda f: f["accepte"] and f["depense"] < 0)
    e("D3'", f"C < 0, R < 0 : de même, seule la règle du réseau ({s_} >= 0) refuse", sat,
      [k.C < 0, k.R == -2, k.accepte, k.montants, temoin],
      lambda f: f["accepte"] and f["depense"] < 0)
    e("D4", "C = 0 : refus même sans la règle du réseau (division par zéro)", unsat,
      [k.C == 0, k.accepte], sans_produit=True)
    return k, E


def enonces_gel(w, ecriture):
    """Gel et absorb : une soustraction ou une addition, une comparaison."""
    m = Moteur(w, ecriture)
    C, v, o = m.var("C"), m.var("v"), m.var("o")
    seuil = m.sub(v, C, "v-C")
    gel = And(m.sans_erreur("v-C"), o >= seuil)
    somme = m.add(v, C, "v+C")
    absorb = And(C > 0, m.sans_erreur("v+C"), o >= somme)
    L = m.large
    k = type("K", (), {"m": m, "vars": [C, v, o]})
    return k, [
        ("G1", "gel : accepté => valeur − sortie <= capacity (exact)", unsat,
         [v >= 0, o >= 0, gel, Not(L(v) - L(o) <= L(C))], None, True),
        ("G2", "absorb : accepté => C > 0 et sortie >= valeur + capacity (exact)", unsat,
         [v >= 0, o >= 0, absorb, Not(And(C > 0, L(o) >= L(v) + L(C)))], None, True),
    ]


# ------------------------------------------------------------------ exécution

def resoudre(m, contraintes):
    s = SimpleSolver() if m.ecriture == "entier" else SolverFor("QF_BV")
    s.set("timeout", DELAI_MS)
    s.add(*m.definitions)
    s.add(*contraintes)
    t = time.time()
    r = s.check()
    return r, time.time() - t, (s.model() if r == sat else None)


def valeurs(k, modele):
    w, val = k.m.w, {}
    for x in k.vars:
        n = modele.eval(x, model_completion=True).as_long()
        if k.m.ecriture == "bits" and str(x) not in ("seq", "age") and n >= 2 ** (w - 1):
            n -= 2 ** w
        val[str(x)] = n
    return val


def passe(w, ecriture, bavard, seulement_sans_produit=False):
    ok, total, n = True, 0.0, 0
    blocs = [(entree,) + enonces(w, ecriture, entree) for entree in ("pay", "retrait")]
    blocs.append(("gel",) + enonces_gel(w, ecriture))
    for entree, k, E in blocs:
        if bavard:
            print(f"\n== {entree}, {w} bits, écriture « {ecriture} » ==")
        for code, texte, attendu, contraintes, verif, sans_produit in E:
            if seulement_sans_produit and not sans_produit:
                continue
            r, dt, modele = resoudre(k.m, contraintes)
            total += dt
            n += 1
            ok &= afficher(entree, code, texte, attendu, r, dt, modele, verif, k, bavard)
    return ok, total, n


def afficher(entree, code, texte, attendu, r, dt, modele, verif, k, bavard):
    etiq = f"[{entree[:3]} {code}]"
    if r == unsat and attendu == unsat:
        if bavard:
            print(f"PROUVÉ (UNSAT)  {etiq} {texte}  ({dt:.2f} s)")
        return True
    if r == sat and attendu == sat:
        val = valeurs(k, modele)
        faits = rejouer(k.m.w, entree, val)
        bon = verif(faits)
        if bavard or not bon:
            print(f"TÉMOIN (SAT)    {etiq} {texte}  ({dt:.2f} s)")
            print(f"                valeurs : {val}")
            print(f"                rejoué en Python : {faits}  ->  {'conforme' if bon else 'NON CONFORME'}")
        return bon
    if r == sat:
        print(f"CONTRE-EXEMPLE  {etiq} {texte}  ({dt:.2f} s)")
        val = valeurs(k, modele)
        print(f"                valeurs : {val}")
        if entree != "gel":
            print(f"                rejoué en Python : {rejouer(k.m.w, entree, val)}")
        return False
    print(f"NON CONCLU ({r}) {etiq} {texte}  ({dt:.2f} s)")
    return False


def main():
    global DELAI_MS
    args = sys.argv[1:]
    print("Arithmétique du cœur v0.9.2 : entiers signés de 64 bits, erreurs du moteur comprises.")
    ok, t, n = passe(64, "entier", True)
    print(f"\n64 bits, écriture entière : {n} énoncés, {'TOUS CONFORMES' if ok else 'ÉCHEC'}, {t:.1f} s de solveur.")
    okb, tb, nb = passe(64, "bits", True, seulement_sans_produit=True)
    print(f"\n64 bits, vecteurs de bits (énoncés sans produit) : {nb} énoncés, "
          f"{'TOUS CONFORMES' if okb else 'ÉCHEC'}, {tb:.1f} s de solveur.")
    ok &= okb
    if "--rapide" not in args:
        print()
        for w in (8, 10):
            okw, tw, nw = passe(w, "bits", False)
            oke, te, _ = passe(w, "entier", False)
            print(f"Recoupement à {w} bits, tous les énoncés ({nw}) : vecteurs de bits éclatés "
                  f"{'conformes' if okw else 'NON CONFORMES'} ({tw:.1f} s), écriture entière "
                  f"{'conforme' if oke else 'NON CONFORME'} ({te:.1f} s).")
            ok &= okw and oke
    if "--eclate64" in args:
        DELAI_MS = 30_000
        print("\nTentative à 64 bits, vecteurs de bits éclatés, tous les énoncés (30 s chacun) ; "
              "ne compte pas dans le résultat :")
        passe(64, "bits", True)
    print("\nRÉSULTAT :", "tous les énoncés sont prouvés (UNSAT) ou témoignés comme attendu."
          if ok else "ÉCHEC, voir ci-dessus.")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
