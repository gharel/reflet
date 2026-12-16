// Rapports (spec 007) : une page HTML autonome, lisible hors de Reflet, prête à imprimer en PDF.
// Sources et dates de lecture citées ; adresses de courriel masquées ; aucun mot de passe.
import type { Carte } from "./carte";
import { dateHeure, dateLongue, masquerCourriel, nombre, numeroLisible, pluriel } from "./format";
import type { Certificats, Constat, Dns, Enregistrement, EtatFuites, FicheEntreprise, HygieneVue, Site, Trouvaille, Variante, VeilleVue } from "./types";
import { esc } from "./ui";
import { etatDe } from "./ecrans/hygiene";

const NIVEAUX: Record<string, string> = { "a-traiter": "À traiter", "a-surveiller": "À surveiller", "en-ordre": "En ordre", information: "Information" };

const STYLE = `body{font-family:Inter,"Segoe UI",system-ui,sans-serif;color:#1c1917;max-width:800px;margin:40px auto;padding:0 24px;line-height:1.5;font-size:14px}
h1{font-size:26px;margin:0 0 4px;letter-spacing:-.02em}h2{font-size:17px;margin:28px 0 8px;padding-bottom:4px;border-bottom:1px solid #e7e5e4}
.meta{color:#57534e;font-size:13px}table{width:100%;border-collapse:collapse;font-size:13px;margin:6px 0}th,td{text-align:left;padding:5px 8px;border-bottom:1px solid #e7e5e4;vertical-align:top}
th{color:#57534e;font-weight:500;width:32%}.c{padding:8px 10px;border-radius:8px;margin:6px 0;border:1px solid #e7e5e4}.c b{display:block}
.a-traiter{background:#fef2f2;border-color:#fecaca}.a-surveiller{background:#fffbeb;border-color:#fde68a}.en-ordre{background:#f0fdf4;border-color:#bbf7d0}
.src{color:#57534e;font-size:12px}footer{margin-top:40px;color:#57534e;font-size:12px;border-top:1px solid #e7e5e4;padding-top:8px}
.marque{display:flex;align-items:center;gap:8px;color:#746300;font-weight:600;margin-bottom:20px}
@media print{body{margin:0}a{color:inherit}}`;

function page(titre: string, sousTitre: string, corps: string): string {
  const maintenant = new Date().toISOString().slice(0, 19);
  return `<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(titre)}</title><style>${STYLE}</style></head><body>
<div class="marque">Reflet</div><h1>${esc(titre)}</h1><p class="meta">${esc(sousTitre)} · Rapport établi le ${esc(dateHeure(maintenant))}</p>
${corps}
<footer>Établi par Reflet à partir de sources publiques, aux dates indiquées. Ces informations peuvent avoir changé depuis ; elles ne remplacent pas un extrait officiel. Pour imprimer ou enregistrer en PDF : Ctrl+P.</footer>
</body></html>`;
}

function constats(l: Constat[]): string {
  return l.map((c) => `<div class="c ${esc(c.niveau)}"><b>${esc(NIVEAUX[c.niveau] ?? "")} : ${esc(c.titre)}</b>${esc(c.detail)}<div class="src">Source : ${esc(c.source)}</div></div>`).join("");
}

function table(lignes: [string, string | undefined | null][]): string {
  const l = lignes.filter(([, v]) => v);
  return l.length ? `<table>${l.map(([k, v]) => `<tr><th>${esc(k)}</th><td>${esc(v)}</td></tr>`).join("")}</table>` : "<p>Aucune information publiée.</p>";
}

export function rapportEntreprise(f: FicheEntreprise): string {
  const corps = `${constats(f.constats)}<h2>Identité</h2>${table([
    [f.pays === "nc" ? "RIDET" : "SIREN", numeroLisible(f.numero)],
    ["Dénomination", f.denomination],
    ["Sigle", f.sigle],
    ["Enseignes", f.enseignes.slice(0, 10).join(", ")],
    ["Forme juridique", f.forme],
    ["Activité", f.activite],
    ["Créée le", f.date_creation && dateLongue(f.date_creation)],
    ["Fermée le", f.date_fermeture && dateLongue(f.date_fermeture)],
    [f.entrepreneur_individuel ? "Commune" : "Siège", f.lieu],
    ["Effectif", f.effectif],
  ])}${f.dirigeants.length ? `<h2>Dirigeants</h2><table>${f.dirigeants.map((d) => `<tr><td>${esc(d.nom)}</td><td>${esc(d.qualite)}</td></tr>`).join("")}</table>` : ""}
  ${f.etablissements.length ? `<h2>Établissements (${f.etablissements.length})</h2><table>${f.etablissements.slice(0, 30).map((e) => `<tr><td>${esc(e.numero)}</td><td>${esc(e.libelle)}</td><td>${esc(e.lieu)}</td></tr>`).join("")}</table>` : ""}
  ${f.annonces.length ? `<h2>Annonces légales</h2><table>${f.annonces.map((a) => `<tr><td>${esc(dateLongue(a.date))}</td><td>${esc(a.famille)} ${esc(a.nature)}</td><td>${esc(a.tribunal)}</td></tr>`).join("")}</table>` : ""}
  <h2>Sources</h2>${f.sources.map((s) => `<p class="src">${esc(s.nom)}${s.lien ? ` (${esc(s.lien)})` : ""}, ${s.erreur ? `indisponible : ${esc(s.erreur)}` : `lue le ${esc(dateHeure(s.lu_le))}`}</p>`).join("")}`;
  return page(f.denomination || numeroLisible(f.numero), `Fiche entreprise, ${f.pays === "nc" ? "Nouvelle-Calédonie" : "France"}`, corps);
}

export interface PartiesDomaine { domaine: string; enregistrement?: Enregistrement; dns?: Dns; certificats?: Certificats; site?: Site; variantes?: Variante[] }

export function rapportDomaine(p: PartiesDomaine): string {
  const tous = [...(p.site?.constats ?? []), ...(p.enregistrement?.constats ?? []), ...(p.dns?.constats ?? []), ...(p.certificats?.constats ?? [])];
  const ordre = ["a-traiter", "a-surveiller", "en-ordre", "information"];
  tous.sort((a, b) => ordre.indexOf(a.niveau) - ordre.indexOf(b.niveau));
  let corps = constats(tous);
  if (p.site)
    corps += `<h2>Site</h2>${table([
      ["Adresse finale", p.site.adresse_finale],
      ["Titre", p.site.titre],
      ["Certificat", p.site.certificat && `${p.site.certificat.emetteur}, jusqu’au ${dateLongue(p.site.certificat.fin)}`],
      ["Mentions légales", p.site.mentions_legales || "Introuvables"],
      ["Numéros cités", p.site.numeros.map((n) => `${n.genre.toUpperCase()} ${numeroLisible(n.valeur)}`).join(", ")],
    ])}<p class="src">Lu le ${esc(dateHeure(p.site.lu_le))}</p>`;
  if (p.enregistrement)
    corps += `<h2>Enregistrement</h2>${table([
      ["Créé le", p.enregistrement.creation && dateLongue(p.enregistrement.creation)],
      ["Expire le", p.enregistrement.expiration && dateLongue(p.enregistrement.expiration)],
      ["Bureau d’enregistrement", p.enregistrement.registraire],
      ["Titulaire", p.enregistrement.titulaire || "Non publié"],
    ])}<p class="src">${p.enregistrement.source === "rdap" ? "RDAP" : "WHOIS"}, lu le ${esc(dateHeure(p.enregistrement.lu_le))}</p>`;
  if (p.dns)
    corps += `<h2>Serveurs et messagerie</h2>${table([
      ["IPv4", p.dns.ipv4.join(", ")],
      ["Hébergeur", p.dns.hebergeur],
      ["MX", p.dns.mx.join(", ")],
      ["SPF", p.dns.spf],
      ["DMARC", p.dns.dmarc],
    ])}<p class="src">DNS, lu le ${esc(dateHeure(p.dns.lu_le))}</p>`;
  if (p.certificats)
    corps += `<h2>Certificats</h2>${table([
      ["Certificats connus", nombre(p.certificats.nombre)],
      ["Premier vu le", p.certificats.premier_vu && dateLongue(p.certificats.premier_vu)],
    ])}<p class="src">crt.sh, lu le ${esc(dateHeure(p.certificats.lu_le))}</p>`;
  if (p.variantes?.length)
    corps += `<h2>Domaines voisins enregistrés</h2><table>${p.variantes.map((v) => `<tr><td>${esc(v.domaine)}</td><td>${esc(v.genre)}</td></tr>`).join("")}</table>`;
  return page(p.domaine, "Fiche domaine et site", corps);
}

/** Ce que « Tout vérifier » a trouvé : pages, registres et comptes, sans les résultats écartés. */
function trouve(v: VeilleVue): string {
  const b = v.bilan;
  let r = "<h2>Pages trouvées</h2>";
  r += b?.pages.length
    ? `<p>${esc(pluriel(b.pages.length, "page", "pages"))}, à la vérification du ${esc(dateLongue(b.le))}.</p><table><tr><th>Page</th><th>Ce qu’elle montre</th></tr>${b.pages
        .map((p) => `<tr><td>${esc(p.titre || p.hote)}<br><span class="src">${esc(p.adresse)}</span></td><td>${esc([...p.montre, ...(p.autre_numero ? ["Numéro inconnu"] : []), ...(p.autre_courriel ? ["Adresse inconnue"] : [])].join(", ") || "À vérifier")}</td></tr>`)
        .join("")}</table><p class="src">Source : moteur de recherche Firecrawl${v.moteurs.length ? ` et ${esc(v.moteurs.join(", "))}` : ""}, pages lues par Reflet</p>`
    : `<p>${b ? "Aucune page trouvée." : "Pas encore cherchées."}</p>`;
  r += "<h2>Registres officiels</h2>";
  r += v.registres.length
    ? `<table><tr><th>Registre</th><th>Entrée</th><th>Ce qu’elle montre</th></tr>${v.registres
        .map((x) => `<tr><td>${esc(x.registre)}</td><td>${esc([x.titre, x.role, x.lieu].filter(Boolean).join(", "))}<br><span class="src">${esc(x.adresse)}</span></td><td>${esc(x.montre.join(", "))}${x.confirme ? "" : " (homonyme possible)"}</td></tr>`)
        .join("")}</table>`
    : `<p>${v.registres_le ? "Aucune entrée à votre nom." : "Pas encore cherchés."}</p>`;
  r += "<h2>Comptes à vos pseudos</h2>";
  r += v.comptes.length
    ? `<table><tr><th>Service</th><th>Identifiant</th><th>Profil</th></tr>${v.comptes
        .map((c) => `<tr><td>${esc(c.service)}</td><td>${esc(c.identifiant.includes("@") ? masquerCourriel(c.identifiant) : c.identifiant)}</td><td><span class="src">${esc(c.adresse)}</span></td></tr>`)
        .join("")}</table>`
    : `<p>${v.comptes_le ? "Aucun compte trouvé." : "Pas encore cherchés."}</p>`;
  return r;
}

/** La carte en phrases : les données par leur nom, jamais leur valeur. */
function liens(c: Carte): string {
  if (!c.couper.length && !c.chemins.length) return "";
  return `<h2>Ce qui relie vos données</h2>${
    c.chemins.length ? `<ul>${c.chemins.map((e) => `<li>${esc(e.map((x, i) => (i ? `${x.donnee.libelle} (par ${x.par})` : x.donnee.libelle)).join(", puis "))}</li>`).join("")}</ul>` : ""
  }${c.couper.length ? `<p><b>À faire retirer en premier :</b></p><ul>${c.couper.map((p) => `<li>${esc(p.titre || p.hote)} <span class="src">${esc(p.adresse)}</span></li>`).join("")}</ul>` : ""}`;
}

export function rapportMoi(prenom: string, f: EtatFuites, h: HygieneVue, trouvailles: Trouvaille[], v: VeilleVue, carte: Carte): string {
  const ouvertes = f.fuites.filter((x) => x.etat !== "traitee");
  let corps = `<h2>Fuites de données</h2>`;
  corps += f.fuites.length
    ? `<p>${ouvertes.length} à traiter sur ${f.fuites.length}.</p><table><tr><th>Service</th><th>Adresse</th><th>Date</th><th>Données</th><th>État</th></tr>${f.fuites
        .map((x) => `<tr><td>${esc(x.titre || x.nom)}</td><td>${esc(masquerCourriel(x.courriel))}</td><td>${esc(dateLongue(x.date))}</td><td>${esc(x.donnees.join(", "))}</td><td>${x.etat === "traitee" ? "Traitée" : "À traiter"}</td></tr>`)
        .join("")}</table><p class="src">Sources : XposedOrNot, LeakCheck</p>`
    : "<p>Aucune fuite enregistrée.</p>";
  corps += `<h2>Hygiène numérique</h2><table><tr><th>Thème</th><th>Faites</th><th>Restantes</th></tr>${h.themes
    .map((t) => {
      const e = t.fiches.map((x) => etatDe(x, h));
      return `<tr><td>${esc(t.titre)}</td><td>${e.filter((x) => x === "fait").length}</td><td>${e.filter((x) => x === "a-faire").length}</td></tr>`;
    })
    .join("")}</table>`;
  const restantes = h.themes.flatMap((t) => t.fiches.filter((x) => etatDe(x, h) === "a-faire"));
  if (restantes.length) corps += `<p><b>Reste à faire :</b></p><ul>${restantes.map((x) => `<li>${esc(x.titre)}</li>`).join("")}</ul>`;
  corps += trouve(v) + liens(carte);
  corps += `<h2>Demandes de retrait</h2>${
    trouvailles.length
      ? `<table><tr><th>Page</th><th>État</th><th>Demandée le</th></tr>${trouvailles.map((t) => `<tr><td>${esc(t.adresse)}</td><td>${esc(t.etat)}</td><td>${esc(t.demandee_le ? dateLongue(t.demandee_le) : "")}</td></tr>`).join("")}</table>`
      : "<p>Aucune demande.</p>"
  }`;
  return page(prenom ? `Bilan de ${prenom}` : "Mon bilan", "Empreinte numérique et hygiène", corps);
}
