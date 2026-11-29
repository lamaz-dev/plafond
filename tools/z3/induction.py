#!/usr/bin/env python3
"""Borne de perte d'UN emplacement du coffre (cœur v0.9.2), prouvée par récurrence avec Z3.

    python3 tools/z3/induction.py            # entiers mathématiques (sans limite de taille)
    python3 tools/z3/induction.py --reels    # les mêmes obligations sur les réels (recoupement)

Un EMPLACEMENT est la suite des pièces qui descendent d'une pièce de la genèse
(spec/borne-de-perte-v0.9.md, §4) : zéro ou une pièce à tout instant. Ce script en fait une
machine à états et prouve, pour TOUTES les valeurs entières des réglages C > 0 et R > 0, des
montants et des scores :

    sur toute fenêtre [a, a + D], la fuite (paiements de l'agent, leurs frais, frais des retraits
    partiels) vaut au plus  min(C, C·g/R) + C·D/R  <=  C + C·D/R,   g = âge de la pièce au score a.

État d'un emplacement
    viv   la pièce existe (faux après un gel)
    t     score DAA courant (celui du bloc qui accepte la prochaine transaction)
    c     score de création de la pièce ; son âge est t − c
    v     valeur de la pièce
    L     fuite cumulée (variable témoin, absente du contrat)
    G     perte cumulée au gel : ce qui ne revient pas à l'adresse de retour (variable témoin)
  et, pour une fenêtre ouverte à un moment quelconque (variables témoins figées à l'ouverture) :
    a, La, Ga   score, fuite et perte au gel à l'ouverture
    Ba          crédit à l'ouverture, multiplié par R : min(C·R, C·g) si la pièce existe, sinon 0

Transitions (ce que le script et le réseau permettent, et rien d'autre : lemmes N, H, P, R du
document de preuve, qui restent des lemmes écrits)
    temps        t augmente
    pay          0 <= s <= C, s·R <= C·(t − c), s <= v ; L += s ; pièce recréée au score t
    retrait      reste r < v, part reprise p >= 0, frais f = v − r − p >= 0, f <= C,
                 f·R <= C·(t − c) ; L += f ; pièce recréée au score t
    recharge     (propriétaire) v' >= v ; pièce recréée au score t
    absorb       (sans clé) v' >= v + C ; pièce recréée au score t
    versement    (sas) v' >= v + d − F, et la règle propre de la pièce (recharge ou absorb)
    gel          sortie o >= v − C à l'adresse de retour ; la pièce quitte l'emplacement ; G += v − o
Les conditions « s·R <= C·(t − c) » et « s <= C » sont exactement ce que tools/z3/arithmetique.py
prouve du bytecode (énoncés C1 et C2) ; « s >= 0 » et « f >= 0 » viennent du réseau (énoncé A0).

Invariant de récurrence (le « crédit » de la preuve écrite, §5 et §9.3, sous forme de potentiel)
    K = R × (ce que l'emplacement peut fuir tout de suite) = min(C·R, C·(t − c)) si viv, sinon 0
    Inv0 : t >= c, v >= 0, (viv => G = 0)
    Inv1 : t >= a,  0 <= Ba <= C·R,
           R·(L − La) + K  <=  Ba + C·(t − a),
           G − Ga <= C,  (viv => G = Ga)
Chaque fuite est payée par le crédit K, qui retombe à zéro ; le temps le recharge d'au plus C par
unité, sans jamais dépasser C·R.

Sortie : PROUVÉ (UNSAT) pour chaque obligation, ou un CONTRE-EXEMPLE. Les TÉMOINS sont des
exemples attendus : chaque transition est possible, la borne est atteinte, et chaque règle retirée
(sabotage) laisse passer une fuite au-dessus de la borne. Code de retour 0 si tout est conforme.
"""
import sys
import time

from z3 import And, Bool, BoolVal, If, Implies, Int, Not, Or, Real, SimpleSolver, sat, unsat

REELS = "--reels" in sys.argv
Nombre = Real if REELS else Int
DELAI_MS = 120_000

C, R = Nombre("C"), Nombre("R")
REGLAGES = And(C > 0, R > 0)


def mini(x, y):
    return If(x <= y, x, y)


class Etat:
    def __init__(self, suffixe):
        n = lambda nom: Nombre(nom + suffixe)
        self.viv = Bool("viv" + suffixe)
        self.t, self.c, self.v, self.L, self.G = n("t"), n("c"), n("v"), n("L"), n("G")
        self.a, self.La, self.Ga, self.Ba = n("a"), n("La"), n("Ga"), n("Ba")

    def age(self):
        return self.t - self.c

    def K(self):
        """R × crédit disponible tout de suite : R × min(C, C·âge/R)."""
        return If(self.viv, mini(C * R, C * self.age()), 0)

    def inv0(self):
        return And(self.t >= self.c, self.v >= 0, Implies(self.viv, self.G == 0))

    def inv1(self):
        return And(self.t >= self.a, self.Ba >= 0, self.Ba <= C * R,
                   R * (self.L - self.La) + self.K() <= self.Ba + C * (self.t - self.a),
                   self.G - self.Ga <= C, Implies(self.viv, self.G == self.Ga))

    def meme_fenetre(self, o):
        return And(o.a == self.a, o.La == self.La, o.Ga == self.Ga, o.Ba == self.Ba)

    def lire(self, m):
        f = lambda x: str(m.eval(x, model_completion=True))
        return (f"viv={f(self.viv)} t={f(self.t)} âge={f(self.age())} v={f(self.v)} "
                f"L={f(self.L)} G={f(self.G)}")


# ------------------------------------------------------------------ les transitions

def transitions(e, n, i="", sabotage=None):
    """Dictionnaire nom -> relation entre l'état e et l'état n. `sabotage` retire une règle."""
    x = lambda nom: Nombre(nom + i)
    dt, s, r, p, f, v2, d, F, o = (x(k) for k in ("dt", "s", "r", "p", "f", "v2", "d", "F", "o"))
    inchange = lambda *champs: And([getattr(n, k) == getattr(e, k) for k in champs])
    neuve = n.c == e.t if sabotage != "la remise à zéro de l'âge" else n.c == e.c
    T = {}
    T["temps"] = And(dt >= 0, n.t == e.t + dt, n.viv == e.viv, inchange("c", "v", "L", "G"))
    T["pay"] = And(
        e.viv, n.viv, s >= 0, s <= e.v,
        s <= C if sabotage != "le plafond de pay (s <= C)" else True,
        s * R <= C * e.age() if sabotage != "l'attente de pay" else True,
        n.L == e.L + s, n.v == e.v - s, neuve, inchange("t", "G"))
    T["retrait"] = And(
        e.viv, n.viv, r >= 0, r < e.v, p >= 0, f == e.v - r - p, f >= 0,
        f <= C if sabotage != "le plafond des frais du retrait (f <= C)" else True,
        f * R <= C * e.age() if sabotage != "l'attente du retrait" else True,
        n.L == e.L + f, n.v == r, neuve, inchange("t", "G"))
    T["recharge"] = And(e.viv, n.viv, n.v >= e.v, neuve, inchange("t", "L", "G"))
    T["absorb"] = And(e.viv, n.viv, n.v >= e.v + C, neuve, inchange("t", "L", "G"))
    T["versement"] = And(e.viv, n.viv, d >= 0, n.v >= e.v + d - F, Or(n.v >= e.v, n.v >= e.v + C),
                         neuve, inchange("t", "L", "G"))
    T["gel"] = And(e.viv, Not(n.viv), o >= 0, o >= e.v - C, n.G == e.G + (e.v - o), n.v == 0,
                   inchange("t", "c", "L"))
    return T


# ------------------------------------------------------------------ exécution

bilan = {"ok": True, "temps": 0.0, "n": 0}


def resoudre(contraintes):
    s = SimpleSolver()
    s.set("timeout", DELAI_MS)
    s.add(REGLAGES, *contraintes)
    t0 = time.time()
    r = s.check()
    dt = time.time() - t0
    bilan["temps"] += dt
    bilan["n"] += 1
    return r, dt, (s.model() if r == sat else None)


def prouver(nom, hypotheses, conclusion, etats=()):
    """Valide si (réglages et hypothèses et non conclusion) n'a aucune solution."""
    r, dt, m = resoudre(list(hypotheses) + [Not(conclusion)])
    if r == unsat:
        print(f"PROUVÉ (UNSAT)  {nom}  ({dt:.2f} s)")
        return
    bilan["ok"] = False
    if r == sat:
        print(f"CONTRE-EXEMPLE  {nom}  ({dt:.2f} s)\n                C={m.eval(C)} R={m.eval(R)}")
        for e in etats:
            print("                " + e.lire(m))
    else:
        print(f"NON CONCLU ({r}) {nom}  ({dt:.2f} s)")


def temoin(nom, contraintes, etats, montrer=True):
    """Un exemple est attendu (SAT)."""
    r, dt, m = resoudre(contraintes)
    if r == sat:
        print(f"TÉMOIN (SAT)    {nom}  ({dt:.2f} s)")
        if montrer:
            print(f"                C={m.eval(C)} R={m.eval(R)}  fenêtre ouverte en a={m.eval(etats[0].a, model_completion=True)}")
            for e in etats:
                print("                " + e.lire(m))
        return
    bilan["ok"] = False
    print(f"{'AUCUN EXEMPLE (UNSAT)' if r == unsat else f'NON CONCLU ({r})'} {nom}  ({dt:.2f} s)")


def ouverture(e):
    """La fenêtre s'ouvre dans l'état e : les variables témoins prennent l'état courant."""
    return And(e.a == e.t, e.La == e.L, e.Ga == e.G, e.Ba == e.K())


def borne_large(e):      # L − La <= C + C·D/R, multipliée par R
    return R * (e.L - e.La) <= C * R + C * (e.t - e.a)


def chemin(noms, sabotage=None):
    """États e0..en et contraintes : fenêtre ouverte en e0 (état sain), puis les transitions `noms`
    (None = n'importe laquelle)."""
    etats = [Etat(f"_{j}") for j in range(len(noms) + 1)]
    cs = [etats[0].inv0(), ouverture(etats[0]), etats[0].L == 0, etats[0].a == 0]
    for j, nom in enumerate(noms):
        T = transitions(etats[j], etats[j + 1], f"_{j}", sabotage)
        cs.append(Or(list(T.values())) if nom is None else T[nom])
        cs.append(etats[j].meme_fenetre(etats[j + 1]))
    return etats, cs


def main():
    print(f"Récurrence sur un emplacement, {'réels' if REELS else 'entiers mathématiques'}, pour tous C > 0, R > 0.\n")
    e, n = Etat(""), Etat("'")
    T = transitions(e, n)

    print("(i) L'invariant tient au départ")
    prouver("création : pièce vivante d'âge quelconque >= 0, L = 0, G = 0  =>  Inv0",
            [e.viv, e.t >= e.c, e.v >= 0, e.L == 0, e.G == 0], e.inv0(), [e])
    prouver("ouverture d'une fenêtre dans n'importe quel état sain : Inv0  =>  Inv1",
            [e.inv0(), ouverture(e)], e.inv1(), [e])

    print("\n(ii) Chaque transition conserve l'invariant")
    for nom, rel in T.items():
        prouver(f"{nom:<10} conserve Inv0", [e.inv0(), rel], n.inv0(), [e, n])
    for nom, rel in T.items():
        prouver(f"{nom:<10} conserve Inv1", [e.inv0(), e.inv1(), rel, e.meme_fenetre(n)], n.inv1(), [e, n])

    print("\n(iii) L'invariant donne la borne de la fenêtre (D = t − a)")
    g, viva = Nombre("g"), Bool("viva")
    prouver("fuite : R·(L − La) <= C·R + C·D, soit L − La <= C + C·D/R",
            [e.inv0(), e.inv1()], borne_large(e), [e])
    prouver("fuite, borne fine : pièce d'âge g à l'ouverture  =>  R·(L − La) <= min(C·R, C·g) + C·D",
            [e.inv0(), e.inv1(), g >= 0, e.Ba == If(viva, mini(C * R, C * g), 0)],
            R * (e.L - e.La) <= mini(C * R, C * g) + C * (e.t - e.a), [e])
    if not REELS:
        q, rr = Int("q"), Int("rr")
        prouver("fuite, en sompi entiers : L − La <= floor((Ba + C·D) / R), la formule `fenetre` de l'outil",
                [e.inv0(), e.inv1(), e.Ba + C * (e.t - e.a) == q * R + rr, rr >= 0, rr < R],
                e.L - e.La <= q, [e])
    for nom, rel in T.items():
        prouver(f"emplacement gelé : {nom:<10} ne change ni L ni G, et ne le ranime pas",
                [Not(e.viv), rel], And(n.L == e.L, n.G == e.G, Not(n.viv)), [e, n])
    prouver("gel : G − Ga <= C (une fois par emplacement)", [e.inv0(), e.inv1()], e.G - e.Ga <= C, [e])
    prouver("fuite + gel : R·((L − La) + (G − Ga)) <= 2·C·R + C·D, soit au plus 2C + C·D/R",
            [e.inv0(), e.inv1()], R * ((e.L - e.La) + (e.G - e.Ga)) <= 2 * C * R + C * (e.t - e.a), [e])

    print("\n(iv) Sommation sur k emplacements, par récurrence sur k (B = borne d'un emplacement)")
    S, x, B, j = Nombre("S"), Nombre("x"), Nombre("B"), Nombre("j")
    prouver("S <= j·B et x <= B  =>  S + x <= (j + 1)·B", [j >= 0, S <= j * B, x <= B], S + x <= (j + 1) * B)

    print("\n(v) Le modèle n'est pas vide : chaque transition est possible depuis un état sain")
    for nom, rel in T.items():
        temoin(f"{nom} possible", [e.inv0(), e.inv1(), rel, e.meme_fenetre(n), n.t > e.c if nom == "temps" else True,
                                   Nombre("s") > 0 if nom == "pay" else True,
                                   Nombre("f") > 0 if nom == "retrait" else True], [e, n], montrer=False)

    print("\n(vi) La borne est atteinte : pièce mûre, paiement de C, attente de R, paiement de C")
    etats, cs = chemin(["pay", "temps", "pay"])
    f_ = etats[-1]
    temoin("fuite = C + C·D/R exactement, avec D = R (soit 2C)",
           cs + [C == 200_000_000, R == 864_000, f_.t - f_.a == R, f_.L - f_.La == 2 * C], etats)
    etats, cs = chemin(["pay", "gel"])
    f_ = etats[-1]
    temoin("fuite + gel = 2C sur une fenêtre de durée nulle (clé du propriétaire volée, §9.4 du document de preuve)",
           cs + [C == 200_000_000, R == 864_000, f_.t == f_.a, (f_.L - f_.La) + (f_.G - f_.Ga) == 2 * C], etats)

    print("\n(vii) Sabotages : une règle retirée, et Z3 trouve une fuite au-dessus de C + C·D/R en deux transitions")
    for sab in ("le plafond de pay (s <= C)", "l'attente de pay", "le plafond des frais du retrait (f <= C)", "l'attente du retrait",
                "la remise à zéro de l'âge"):
        etats, cs = chemin([None, None], sab)
        temoin(f"sans {sab} : borne dépassée", cs + [Not(borne_large(etats[-1]))], etats)
    etats, cs = chemin([None, None, None])
    prouver("témoin inverse : avec toutes les règles, aucun chemin de trois transitions ne dépasse la borne",
            cs, borne_large(etats[-1]), etats)

    print(f"\n{bilan['n']} requêtes, {bilan['temps']:.1f} s de solveur.")
    print("RÉSULTAT :", "récurrence prouvée ; témoins et sabotages conformes." if bilan["ok"] else "ÉCHEC, voir ci-dessus.")
    print("Reste un lemme ÉCRIT, non vérifié ici : le coffre n'a jamais plus de k emplacements et ils sont\n"
          "indépendants (lemmes N et H, invariant de lignée, spec/borne-de-perte-v0.9.md, §2 à §4).")
    sys.exit(0 if bilan["ok"] else 1)


if __name__ == "__main__":
    main()
