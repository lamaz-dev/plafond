// Calculateur de risque : combien un incident sur des agents qui paient peut coûter, avec Plafond.
// Tout est calculé ici, dans le navigateur, avec la règle du contrat (../simulateur/borne.js, la même que
// la console et que les vecteurs de test) : un budget d'agent de B par jour et de C au plus par paiement
// donne un contrat de capacité C et de période R = ⌈C·jour / (B − C)⌉ ; sur une durée d, il ne peut sortir
// que C + ⌊C·d / R⌋, soit B par jour. Montants en centimes d'euro (entiers) ; KAS seulement si un cours
// est saisi. Tout texte saisi est affiché comme du texte (textContent).
"use strict";
(() => {
  const T = {
    fr: {
      sous_titre: "· calculateur de risque", titre: "Combien un piratage de vos agents IA peut-il vous coûter ?",
      chapeau: "Indiquez ce que chaque agent dépense d'habitude et la marge que vous voulez garder. Plafond règle les limites ; le réseau les garantit, même si un agent est piraté ou se dérègle.",
      t_agents: "1 · Vos agents et leur usage habituel", ajouter: "+ Ajouter un agent", t_reglages: "2 · Vos réglages",
      marge: "Marge pour les jours chargés", pause: "Mise en pause d'un agent suspect", p1: "sous 1 h", p4: "sous 4 h", p24: "sous 24 h", p48: "sous 48 h", p72: "sous 3 jours", p168: "sous 7 jours",
      moyen: "Sans Plafond, vos agents paient avec", m_carte: "une carte bancaire", m_illimite: "une clé API sans limite", limite: "Limite de la carte, par mois", cours: "Cours (facultatif) : € pour 1 KAS",
      t_resultat: "3 · Ce qu'un incident peut vous coûter", pire: "Pire incident possible", depassement: "Dépense possible au-delà de votre budget + marge, sur un an",
      depassement_note: "Même piraté, aucun agent ne peut faire sortir plus que sa limite par jour, et le coffre principal ne laisse sortir que la somme de ces limites.",
      t_compare: "Comparaison", sans: "sans Plafond", avec: "avec Plafond", t_scenarios: "Selon ce qui est piraté",
      avert: "Ces montants donnent la gravité maximale d'un incident de paiement. La probabilité qu'il arrive et le tarif de la couverture relèvent de votre assureur. Plafond borne ce que vos agents peuvent payer ; il ne couvre pas les fuites de données ni les décisions de l'IA sans paiement.",
      t_technique: "Réglages du contrat (pour votre équipe technique)",
      pied: "Calcul fait dans votre navigateur, avec la même règle que le contrat Plafond (borne de perte : capacité + capacité × durée ÷ période). Rien n'est envoyé ni enregistré. Les montants sont garantis en KAS par le réseau ; leur valeur en euros varie avec le cours.",
      nom_defaut: "Agent", usage: "Dépense habituelle par jour", gros: "Plus gros paiement habituel", supprimer: "Supprimer cet agent",
      plafonds: "Avec la marge : {b} par jour, {c} au plus par paiement.", e_vide: "Indiquez une dépense par jour et un plus gros paiement supérieurs à zéro.",
      e_moitie: "Le plus gros paiement doit rester inférieur à la moitié de la dépense par jour.", e_aucun: "Ajoutez au moins un agent.",
      budget: "Budget API prévu : ≈ {a} par an ({j} par jour). Votre trésorerie reste à la banque ; le coffre principal ne laisse sortir que {s} par jour vers vos agents.",
      pire_agent: "Si « {n} » est piraté et mis en pause {p}. Les autres agents continuent de travailler.",
      pire_console: "Si la clé de distribution de votre console est volée et que vous réagissez {p} : elle ne peut faire sortir que le débit du coffre principal.",
      sc_agent: "{n}", sc_console: "Clé de distribution (console)", par_jour: "Chaque jour de plus sans mise en pause ajoute au plus la limite par jour de ce qui est piraté.",
      illimite: "sans limite", presque_zero: "≈ 0 €", kas_txt: "{k} KAS, garantis par le réseau (cours {c} € pour 1 KAS)",
      th_coffre: "Coffre", th_capacite: "Capacité (max. par paiement)", th_periode: "Période", th_jour: "Par jour", principal: "Coffre principal",
      tech_note: "Chaque coffre : une pièce, adresse de retour = votre coffre de secours. Capacité et période sont les paramètres du contrat ; la période est en unités du réseau (10 par seconde).",
      h: "h", min: "min",
      par_agent: "Par agent piraté : {v} au plus ({n}).",
      pratique: "Bonne pratique facultative : garder la clé de distribution hors ligne, sur un appareil séparé, réduit fortement le risque de ce pire incident.",
      hyp_carte: "Hypothèses : sans Plafond, un incident peut aller jusqu'à la limite mensuelle de la carte ({l}) ; avec Plafond, le pire incident possible, mise en pause {p}.",
      hyp_illimite: "Hypothèses : sans Plafond, une clé API sans limite n'a aucun plafond de perte ; avec Plafond, le pire incident possible, mise en pause {p}.",
      t_delai: "Effet du délai de mise en pause", delai_note: "Pire incident possible selon la rapidité de la mise en pause. Plus elle est rapide, plus la perte est faible : un bon point à faire figurer dans votre contrat d'assurance.",
    },
    en: {
      sous_titre: "· risk calculator", titre: "How much could a hack of your AI agents cost you?",
      chapeau: "Enter what each agent usually spends and the margin you want to keep. Plafond sets the limits; the network enforces them, even if an agent is hacked or goes wrong.",
      t_agents: "1 · Your agents and their usual spend", ajouter: "+ Add an agent", t_reglages: "2 · Your settings",
      marge: "Margin for busy days", pause: "Pausing a suspicious agent", p1: "within 1 h", p4: "within 4 h", p24: "within 24 h", p48: "within 48 h", p72: "within 3 days", p168: "within 7 days",
      moyen: "Without Plafond, your agents pay with", m_carte: "a bank card", m_illimite: "an API key with no limit", limite: "Card limit, per month", cours: "Rate (optional): € per 1 KAS",
      t_resultat: "3 · What an incident can cost you", pire: "Worst possible incident", depassement: "Possible spend beyond your budget + margin, over a year",
      depassement_note: "Even when hacked, no agent can send out more than its daily limit, and the main vault only releases the sum of those limits.",
      t_compare: "Comparison", sans: "without Plafond", avec: "with Plafond", t_scenarios: "Depending on what is hacked",
      avert: "These amounts give the maximum severity of a payment incident. How likely it is, and the price of cover, are your insurer's call. Plafond caps what your agents can pay; it does not cover data leaks or AI decisions that involve no payment.",
      t_technique: "Contract settings (for your technical team)",
      pied: "Computed in your browser, with the same rule as the Plafond contract (loss bound: capacity + capacity × duration ÷ period). Nothing is sent or stored. Amounts are guaranteed in KAS by the network; their euro value moves with the rate.",
      nom_defaut: "Agent", usage: "Usual spend per day", gros: "Largest usual payment", supprimer: "Remove this agent",
      plafonds: "With the margin: {b} per day, at most {c} per payment.", e_vide: "Enter a daily spend and a largest payment above zero.",
      e_moitie: "The largest payment must stay below half of the daily spend.", e_aucun: "Add at least one agent.",
      budget: "Planned API budget: ≈ {a} per year ({j} per day). Your treasury stays at the bank; the main vault only releases {s} per day to your agents.",
      pire_agent: "If “{n}” is hacked and paused {p}. The other agents keep working.",
      pire_console: "If your console's distribution key is stolen and you react {p}: it can only release the main vault's rate.",
      sc_agent: "{n}", sc_console: "Distribution key (console)", par_jour: "Each extra day without a pause adds at most the daily limit of whatever is hacked.",
      illimite: "no limit", presque_zero: "≈ €0", kas_txt: "{k} KAS, guaranteed by the network (rate €{c} per 1 KAS)",
      th_coffre: "Vault", th_capacite: "Capacity (max. per payment)", th_periode: "Period", th_jour: "Per day", principal: "Main vault",
      tech_note: "Each vault: one coin, return address = your rescue vault. Capacity and period are the contract parameters; the period is in network units (10 per second).",
      h: "h", min: "min",
      par_agent: "Per hacked agent: at most {v} ({n}).",
      pratique: "Optional good practice: keeping the distribution key offline, on a separate device, greatly reduces the risk of this worst incident.",
      hyp_carte: "Assumptions: without Plafond, an incident can reach the card's monthly limit ({l}); with Plafond, the worst possible incident, paused {p}.",
      hyp_illimite: "Assumptions: without Plafond, an API key with no limit has no loss ceiling; with Plafond, the worst possible incident, paused {p}.",
      t_delai: "Effect of the pause delay", delai_note: "Worst possible incident depending on how fast the pause happens. The faster, the smaller the loss: a good point to put in your insurance contract.",
    },
  };
  let L = "fr";
  const t = (k, a = {}) => (T[L][k] ?? T.fr[k] ?? k).replace(/\{(\w+)\}/g, (_, x) => a[x] ?? "");
  const $ = (id) => document.getElementById(id);
  const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt !== undefined) e.textContent = txt; return e; };

  // ---- Nombres : saisie en euros → centimes entiers ; affichage localisé ----
  function centimes(s) {
    s = String(s).replace(/[\s €]/g, "").replace(",", ".");
    if (!/^\d+(\.\d{0,2})?$/.test(s)) return null;
    const [e, f = ""] = s.split(".");
    return BigInt(e) * 100n + BigInt((f + "00").slice(0, 2));
  }
  const decimal = (s) => { const n = Number(String(s).replace(/\s/g, "").replace(",", ".")); return Number.isFinite(n) && n >= 0 ? n : null; };
  // Au-delà de 10 €, arrondi à l'euro SUPÉRIEUR : un montant de perte n'est jamais affiché plus bas que la borne.
  const euros = (c) => {
    if (c >= 1000n) c = ((c + 99n) / 100n) * 100n;
    const v = Number(c) / 100;
    return new Intl.NumberFormat(L === "fr" ? "fr-FR" : "en-GB", { style: "currency", currency: "EUR", minimumFractionDigits: 0, maximumFractionDigits: v < 100 && Number(c) % 100 !== 0 ? 2 : 0 }).format(v);
  };
  const nombre = (v, d = 0) => new Intl.NumberFormat(L === "fr" ? "fr-FR" : "en-GB", { maximumFractionDigits: d }).format(v);
  const avecMarge = (c, bp) => (c * (10000n + bp) + 9999n) / 10000n; // arrondi au centime supérieur
  const duree = (daa) => { const s = Number(daa) / 10; return s >= 3600 ? `${nombre(s / 3600, 1)} ${t("h")}` : `${nombre(s / 60, 1)} ${t("min")}`; };

  // ---- État : les agents (exemple réaliste au départ) ----
  let agents = [
    { nom: "Agent d'achat de données", usage: "110", gros: "5" },
    { nom: "Agent de support client", usage: "40", gros: "2" },
    { nom: "Agent de veille", usage: "15", gros: "1" },
  ];
  const NOMS_EN = ["Data purchasing agent", "Customer support agent", "Monitoring agent"];

  function dessinerAgents() {
    const z = $("agents"); z.replaceChildren();
    agents.forEach((a, i) => {
      const d = el("div", "agent"), tt = el("div", "titre");
      const nom = el("input"); nom.value = a.nom; nom.setAttribute("aria-label", t("nom_defaut")); nom.maxLength = 60;
      nom.oninput = () => { a.nom = nom.value; calculer(); };
      const x = el("button", "suppr", "✕"); x.type = "button"; x.title = t("supprimer"); x.setAttribute("aria-label", t("supprimer"));
      x.onclick = () => { agents.splice(i, 1); dessinerAgents(); calculer(); };
      tt.append(nom, x);
      const ch = el("div", "champs"); ch.style.gridTemplateColumns = "1fr 1fr";
      for (const [k, lib] of [["usage", t("usage")], ["gros", t("gros")]]) {
        const c = el("div", "champ"), id = `a${i}-${k}`, lab = el("label", "", lib); lab.htmlFor = id;
        const u = el("div", "unite"), inp = el("input"); inp.id = id; inp.inputMode = "decimal"; inp.value = a[k];
        inp.oninput = () => { a[k] = inp.value; calculer(); };
        u.append(inp, el("span", "", k === "usage" ? "€ / j" : "€")); c.append(lab, u); ch.append(c);
      }
      d.append(tt, ch, el("div", "calcule"), el("div", "erreur"));
      z.append(d);
    });
  }

  // ---- Calcul ----
  function calculer() {
    const cartes = [...$("agents").children];
    const bp = BigInt(Math.round((decimal($("marge").value) ?? 0) * 100));
    const heures = BigInt($("pause").value), d = heures * 36000n; // unités DAA (10 par seconde)
    const cours = decimal($("cours").value);
    const kas = (c) => (cours ? nombre(Number(c) / 100 / cours) : null);
    let ok = agents.length > 0;
    const res = agents.map((a, i) => {
      const u = centimes(a.usage), g = centimes(a.gros), carte = cartes[i];
      const calc = carte.querySelector(".calcule"), err = carte.querySelector(".erreur");
      calc.textContent = ""; err.textContent = "";
      if (!u || !g || u <= 0n || g <= 0n) { err.textContent = t("e_vide"); ok = false; return null; }
      const B = avecMarge(u, bp), C = avecMarge(g, bp);
      let r; try { r = Borne.regles(B, C); } catch { err.textContent = t("e_moitie"); ok = false; return null; }
      calc.textContent = t("plafonds", { b: euros(B), c: euros(C) });
      return { nom: a.nom.trim() || `${t("nom_defaut")} ${i + 1}`, u, B, C, r, perte: Borne.maximumSur(r, d) };
    });
    const vider = () => {
      for (const id of ["pire", "depassement", "v-avec", "v-sans", "par-agent", "pratique", "hypotheses"]) $(id).textContent = "—";
      for (const id of ["pire-detail", "pire-kas", "budget", "par-jour"]) $(id).textContent = "";
      $("scenarios").replaceChildren(); $("delais").replaceChildren(); $("technique").replaceChildren(); $("b-avec").style.width = "0";
    };
    if (!agents.length) { vider(); $("budget").textContent = t("e_aucun"); return; }
    if (!ok) { vider(); return; }

    // Coffre principal : il laisse sortir la somme des budgets par jour ; sa capacité doit permettre de
    // recharger d'un coup l'agent le plus gros (le rechargement sans clé exige au moins la capacité de l'agent).
    const SB = res.reduce((s, x) => s + x.B, 0n), SU = res.reduce((s, x) => s + x.u, 0n);
    // + les frais (paiement du coffre principal et versement du sas, ≈ 0,02 KAS) : sans cette marge, le
    // coffre principal ne pourrait pas faire un versement minimal d'agent (vérifié par tests/sas_tests.rs).
    const FRAIS_KAS = 0.02, frais = BigInt(Math.max(1, Math.ceil(FRAIS_KAS * (cours || 0.5) * 100)));
    const Cm = res.reduce((m, x) => (x.C > m ? x.C : m), 0n) + frais;
    const rm = Borne.regles(SB, Cm);
    const console_ = { nom: null, perte: Borne.maximumSur(rm, d) };
    const pause = $("pause").selectedOptions[0].textContent;

    // Pire incident : un agent piraté, ou la clé de distribution de la console volée.
    const scen = [...res.map((x) => ({ lib: t("sc_agent", { n: x.nom }), perte: x.perte, x })), { lib: t("sc_console"), perte: console_.perte, console: true }];
    const pire = scen.reduce((m, s) => (s.perte > m.perte ? s : m));
    $("pire").textContent = euros(pire.perte);
    $("pire-detail").textContent = pire.console ? t("pire_console", { p: pause }) : t("pire_agent", { n: pire.x.nom, p: pause });
    const pireAgent = res.reduce((m, x) => (x.perte > m.perte ? x : m));
    $("par-agent").textContent = t("par_agent", { v: euros(pireAgent.perte), n: pireAgent.nom });
    $("pratique").textContent = t("pratique");
    $("pire-kas").textContent = cours ? t("kas_txt", { k: kas(pire.perte), c: nombre(cours, 4) }) : "";

    // Dépassement possible sur un an : ce que le coffre principal peut laisser sortir en 365 jours, moins le
    // budget + marge sur la même durée (seul l'arrondi de la période le rend non nul).
    const an = 365n * Borne.JOUR, sortieAn = Borne.maximumSur(rm, an), prevu = 365n * SB;
    const dep = sortieAn > prevu ? sortieAn - prevu : 0n;
    $("depassement").textContent = dep < 100n ? t("presque_zero") : euros(dep);

    // Comparaison
    const lim = $("moyen").value === "carte" ? centimes($("limite").value) : null;
    $("z-limite").style.visibility = $("moyen").value === "carte" ? "visible" : "hidden";
    $("v-sans").textContent = lim ? euros(lim) : t("illimite");
    $("v-avec").textContent = euros(pire.perte);
    const ratio = lim && lim > 0n ? Math.min(100, Number(pire.perte * 10000n / lim) / 100) : 1;
    $("b-avec").style.width = `${Math.max(ratio, 0.5)}%`;

    $("hypotheses").textContent = lim ? t("hyp_carte", { l: euros(lim), p: pause }) : t("hyp_illimite", { p: pause });

    // Effet du délai de mise en pause : pire incident (coffre principal ou agent) pour chaque délai proposé.
    const zd = $("delais"); zd.replaceChildren();
    for (const o of $("pause").options) {
      const dd = BigInt(o.value) * 36000n;
      const v = [Borne.maximumSur(rm, dd), ...res.map((x) => Borne.maximumSur(x.r, dd))].reduce((m, x) => (x > m ? x : m));
      const l = el("div", "ligne" + (o.value === $("pause").value ? " choisi" : "")); l.append(el("span", "", o.textContent), el("b", "", euros(v))); zd.append(l);
    }

    // Scénarios
    const zs = $("scenarios"); zs.replaceChildren();
    for (const s of scen) { const l = el("div", "ligne" + (s === pire ? " alerte" : "")); l.append(el("span", "", s.lib), el("b", "", euros(s.perte))); zs.append(l); }
    $("par-jour").textContent = t("par_jour");

    $("budget").textContent = t("budget", { a: euros(SU * 365n), j: euros(SU), s: euros(SB) });

    // Réglages techniques
    const tab = el("table"), h = el("tr");
    [t("th_coffre"), t("th_jour"), t("th_capacite"), t("th_periode")].forEach((x, i) => h.append(el("th", i ? "n" : "", x)));
    tab.append(h);
    const ligneTech = (nom, B, r) => {
      const tr = el("tr"); tr.append(el("td", "", nom));
      const f = (c) => euros(c) + (cours ? ` · ${kas(c)} KAS` : "");
      tr.append(el("td", "n", f(B)), el("td", "n", f(r.capacite)), el("td", "n", `${r.recharge} (${duree(r.recharge)})`)); tab.append(tr);
    };
    ligneTech(t("principal"), SB, rm);
    res.forEach((x) => ligneTech(x.nom, x.B, x.r));
    $("technique").replaceChildren(tab, el("p", "note", t("tech_note")));
  }

  function langue(l) {
    const avant = L; L = T[l] ? l : "fr"; document.documentElement.lang = L;
    document.querySelectorAll(".langues button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.langue === L)));
    document.querySelectorAll("[data-t]").forEach((e) => { e.textContent = t(e.dataset.t); });
    // Les noms d'exemple suivent la langue tant que l'utilisateur ne les a pas changés.
    if (avant !== L) agents.forEach((a, i) => {
      const fr = ["Agent d'achat de données", "Agent de support client", "Agent de veille"];
      if (L === "en" && a.nom === fr[i]) a.nom = NOMS_EN[i]; else if (L === "fr" && a.nom === NOMS_EN[i]) a.nom = fr[i];
    });
    dessinerAgents(); calculer();
  }

  $("ajouter").onclick = () => { agents.push({ nom: `${t("nom_defaut")} ${agents.length + 1}`, usage: "20", gros: "2" }); dessinerAgents(); calculer(); };
  for (const id of ["marge", "pause", "moyen", "limite", "cours"]) { $(id).oninput = calculer; $(id).onchange = calculer; }
  document.querySelectorAll(".langues button").forEach((b) => { b.onclick = () => langue(b.dataset.langue); });
  const q = new URLSearchParams(location.search).get("lang");
  langue(q || ((navigator.language || "fr").startsWith("en") ? "en" : "fr"));
})();
