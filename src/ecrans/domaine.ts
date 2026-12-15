// Fiche domaine et site (spec 006) : enregistrement, DNS, certificats, site, variantes.
// Chaque partie se charge à part, en parallèle ; une source en panne n'empêche pas les autres.
import { api } from "../api";
import { chargement, constats, echec, lienExterne, source, teteEcran, valeurs } from "../composants";
import { dateLongue, ilYa, nombre, numeroLisible } from "../format";
import { I, iconeNiveau } from "../icones";
import { signalerChangement } from "../navigation";
import { rapportDomaine, type PartiesDomaine } from "../rapport";
import type { Certificats, Constat, Dns, Enregistrement, Site, Variante } from "../types";
import { $, erreur, esc, occupe } from "../ui";
import { enregistrerRapport } from "./rapports";

const PARTIES = [
  { id: "site", titre: "Site", attente: "Lecture du site et de ses mentions légales…" },
  { id: "enregistrement", titre: "Enregistrement du domaine", attente: "Lecture du registre du domaine…" },
  { id: "dns", titre: "Serveurs et messagerie", attente: "Lecture des enregistrements DNS…" },
  { id: "certificats", titre: "Historique des certificats", attente: "Lecture des journaux de certificats, parfois lente…" },
] as const;

export function vueEnregistrement(e: Enregistrement): string {
  return `${constats(e.constats)}${valeurs([
    ["Créé le", e.creation ? `${dateLongue(e.creation)} (${ilYa(e.creation)})` : ""],
    ["Expire le", e.expiration ? dateLongue(e.expiration) : ""],
    ["Mis à jour le", e.mise_a_jour ? dateLongue(e.mise_a_jour) : ""],
    ["Bureau d’enregistrement", e.registraire],
    ["Titulaire", e.titulaire || "Non publié (masqué ou particulier)"],
    ["Serveurs de noms", e.serveurs_noms.join(", ")],
  ])}${source(e.source === "rdap" ? "RDAP" : "WHOIS", e.lu_le)}`;
}

export function vueDns(d: Dns): string {
  return `${constats(d.constats)}${valeurs([
    ["Adresses IPv4", d.ipv4.join(", ")],
    ["Adresses IPv6", d.ipv6.join(", ")],
    ["Hébergeur", d.hebergeur],
    ["Messagerie (MX)", d.mx.join(", ")],
    ["SPF", d.spf ? `<span class="mono">${esc(d.spf)}</span>` : "", true],
    ["DMARC", d.dmarc ? `<span class="mono">${esc(d.dmarc)}</span>` : "", true],
    ["Serveurs de noms", d.ns.join(", ")],
    ["CAA", d.caa.join(", ")],
  ])}${source("DNS", d.lu_le)}`;
}

export function vueCertificats(c: Certificats): string {
  return `${constats(c.constats)}${valeurs([
    ["Certificats connus", nombre(c.nombre)],
    ["Premier vu le", c.premier_vu ? dateLongue(c.premier_vu) : ""],
  ])}${
    c.sous_domaines.length
      ? `<details><summary class="petit">${esc(nombre(c.sous_domaines.length))} noms cités dans les certificats</summary><p class="petit mono">${c.sous_domaines.slice(0, 200).map(esc).join(", ")}</p></details>`
      : ""
  }${
    c.recents.length
      ? `<div class="defile"><table class="tableau"><thead><tr><th>Noms</th><th>Émetteur</th><th>Valide du</th><th>au</th></tr></thead><tbody>${c.recents
          .slice(0, 10)
          .map((x) => `<tr><td class="mono">${esc(x.noms)}</td><td>${esc(x.emetteur)}</td><td>${esc(dateLongue(x.debut))}</td><td>${esc(dateLongue(x.fin))}</td></tr>`)
          .join("")}</tbody></table></div>`
      : ""
  }${source("crt.sh", c.lu_le, "https://crt.sh/")}`;
}

export function vueSite(s: Site): string {
  const numeros = s.numeros.length
    ? s.numeros
        .map((n) => {
          const lib = `${n.genre.toUpperCase()} ${numeroLisible(n.valeur)}`;
          return n.valide ? `<a class="lien" href="#entreprise/${esc(n.valeur)}">${esc(lib)}</a>` : `<span>${esc(lib)} (numéro invalide)</span>`;
        })
        .join(", ")
    : "";
  return `${constats(s.constats)}${valeurs([
    ["Adresse finale", s.adresse_finale],
    ["Titre de la page", s.titre],
    ["Code de réponse", String(s.statut || "")],
    ["Certificat", s.certificat ? `${s.certificat.emetteur}, valide jusqu’au ${dateLongue(s.certificat.fin)}` : ""],
    ["Mentions légales", s.mentions_legales ? lienExterne(s.mentions_legales, "Ouvrir la page") : "Introuvables", true],
    ["Numéros cités", numeros, true],
  ])}${
    s.en_tetes.length
      ? `<details><summary class="petit">En-têtes de sécurité (${s.en_tetes.filter((e) => e.present).length} sur ${s.en_tetes.length})</summary>
        <table class="tableau"><tbody>${s.en_tetes
          .map((e) => `<tr><td class="mono">${esc(e.nom)}</td><td>${e.present ? "Présent" : "Absent"}</td><td class="petit muet">${esc(e.role)}</td></tr>`)
          .join("")}</tbody></table></details>`
      : ""
  }${source(s.adresse, s.lu_le)}`;
}

export function vueVariantes(v: Variante[]): string {
  if (!v.length) return `<p class="petit">Aucun domaine voisin enregistré parmi les variantes essayées.</p>`;
  return `<p class="petit">Ces domaines ressemblent à celui-ci et existent. Ils peuvent être légitimes : vérifiez avant de conclure.</p>
    <div class="defile"><table class="tableau"><thead><tr><th>Domaine</th><th>Ressemblance</th><th>Adresse IP</th></tr></thead><tbody>${v
      .map((x) => `<tr><td><a class="lien mono" href="#domaine/${esc(x.domaine)}">${esc(x.domaine)}</a></td><td>${esc(x.genre)}</td><td class="mono">${esc(x.ipv4.join(", "))}</td></tr>`)
      .join("")}</tbody></table></div>`;
}

export async function afficher(main: HTMLElement, param = "") {
  const domaine = decodeURIComponent(param).toLowerCase();
  const lues: PartiesDomaine = { domaine };
  main.innerHTML = `<section class="ecran">
    <p><a class="lien" href="#recherche">${I.retour}Rechercher</a></p>
    ${teteEcran(domaine, "Qui l’a enregistré et quand, où il est hébergé, ce que dit le site.", `
      <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="relire">${I.relire}Relire les sources</button>
      <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="rapport">${I.rapport}Enregistrer un rapport</button>
      ${lienExterne(`https://${domaine}`, "Ouvrir le site")}`)}
    <section class="ui-card" aria-labelledby="t-bref"><h2 id="t-bref">En bref</h2><div id="en-bref">${chargement("Lecture des sources…")}</div>
      <nav class="sommaire" aria-label="Parties de la fiche">${[...PARTIES, { id: "var", titre: "Domaines voisins" }].map((p) => `<a href="#t-${p.id}" data-ancre="t-${p.id}">${p.titre}</a>`).join("")}</nav></section>
    ${PARTIES.map((p) => `<section class="ui-card" aria-labelledby="t-${p.id}"><h2 id="t-${p.id}">${p.titre}</h2><div data-partie="${p.id}"></div></section>`).join("")}
    <section class="ui-card" aria-labelledby="t-var"><h2 id="t-var">Domaines voisins</h2><div data-partie="variantes">
      <p class="petit">Cherche les domaines enregistrés qui ressemblent à celui-ci (faute de frappe, lettre doublée, autre extension), souvent utilisés pour l’hameçonnage. Seul le DNS est interrogé.</p>
      <p><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="variantes">Chercher les domaines voisins</button></p></div></section>
  </section>`;

  // Résumé : les points à traiter ou à surveiller de toutes les parties, au fil des lectures.
  const enBref = (fini: boolean) => {
    const parties: [string, { constats: Constat[] } | undefined][] = [
      ["site", lues.site], ["enregistrement", lues.enregistrement], ["dns", lues.dns], ["certificats", lues.certificats],
    ];
    const points = parties.flatMap(([id, p]) => (p?.constats ?? []).filter((c) => c.niveau === "a-traiter" || c.niveau === "a-surveiller").map((c) => ({ id, c })));
    points.sort((a, b) => (a.c.niveau === b.c.niveau ? 0 : a.c.niveau === "a-traiter" ? -1 : 1));
    const lus = parties.filter(([, p]) => p).length;
    const z = $("#en-bref", main);
    z.innerHTML = `${
      points.length
        ? `<ul class="liste-liens">${points
            .map(({ id, c }) => `<li data-niveau="${esc(c.niveau)}"><a href="#t-${id}" data-ancre="t-${id}">${iconeNiveau(c.niveau)}<span>${esc(c.titre)}</span><span class="muet">${esc(PARTIES.find((p) => p.id === id)?.titre ?? "")}</span></a></li>`)
            .join("")}</ul>`
        : lus
          ? `<p class="petit">${I.enOrdre} Rien à signaler dans les parties lues.</p>`
          : ""
    }${fini ? (lus < PARTIES.length ? `<p class="petit muet">${PARTIES.length - lus} partie${PARTIES.length - lus > 1 ? "s" : ""} sans réponse de la source\u00a0: voir plus bas.</p>` : "") : chargement(`${lus} partie${lus > 1 ? "s" : ""} lue${lus > 1 ? "s" : ""} sur ${PARTIES.length}…`)}`;
  };
  // Les ancres internes défilent sans changer l'adresse de l'écran.
  main.addEventListener("click", (ev) => {
    const a = (ev.target as HTMLElement).closest<HTMLAnchorElement>("[data-ancre]");
    if (!a) return;
    ev.preventDefault();
    const cible = document.getElementById(a.dataset.ancre!);
    cible?.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "start" });
    cible?.setAttribute("tabindex", "-1");
    cible?.focus({ preventScroll: true });
  });

  const charger = (forcer: boolean) =>
    Promise.all(
      PARTIES.map(async (p) => {
        const z = $(`[data-partie="${p.id}"]`, main);
        z.innerHTML = chargement(p.attente);
        try {
          switch (p.id) {
            case "site":
              lues.site = await api.domaineSite(domaine, forcer);
              z.innerHTML = vueSite(lues.site);
              break;
            case "enregistrement":
              lues.enregistrement = await api.domaineEnregistrement(domaine, forcer);
              z.innerHTML = vueEnregistrement(lues.enregistrement);
              break;
            case "dns":
              lues.dns = await api.domaineDns(domaine, forcer);
              z.innerHTML = vueDns(lues.dns);
              break;
            case "certificats":
              lues.certificats = await api.domaineCertificats(domaine, forcer);
              z.innerHTML = vueCertificats(lues.certificats);
              break;
          }
          enBref(false);
        } catch (e) {
          z.innerHTML = echec(`${p.titre} : source indisponible`, erreur(e), p.id);
          z.querySelector("[data-relancer]")?.addEventListener("click", () => void charger(true));
        }
      }),
    ).then(() => {
      enBref(true);
      signalerChangement();
    });

  $("#relire", main).addEventListener("click", () => {
    delete lues.site;
    delete lues.enregistrement;
    delete lues.dns;
    delete lues.certificats;
    void charger(true);
  });
  $("#variantes", main).addEventListener("click", async () => {
    const z = $('[data-partie="variantes"]', main);
    z.innerHTML = chargement("Essai de quelques dizaines de variantes dans le DNS…");
    try {
      lues.variantes = await api.domaineVariantes(domaine, false);
      z.innerHTML = vueVariantes(lues.variantes);
    } catch (e) {
      z.innerHTML = echec("Recherche impossible", erreur(e));
    }
  });
  $("#rapport", main).addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Enregistrement…", () => enregistrerRapport(`Domaine ${domaine}`, rapportDomaine(lues))),
  );
  await charger(false);
}
