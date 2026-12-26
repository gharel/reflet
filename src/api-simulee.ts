// Faux cœur du mode essai (npm run essai) : données fictives, aucune requête réseau.
// Sert aux tests Playwright, aux captures et à la maquette. Les noms et numéros sont inventés.
import type { Api } from "./api";
import type * as T from "./types";

const attendre = (ms = 120) => new Promise((r) => setTimeout(r, ms));
const maintenant = () => new Date().toISOString().slice(0, 19);
const jour = (decalage: number) => new Date(Date.now() + decalage * 86_400_000).toISOString().slice(0, 10);

const premierFait = () => new URLSearchParams(location.search).get("premier") !== "1" || sessionStorage.getItem("essai:premier") === "1";

const profil: T.Profil = {
  prenom: "Marie",
  nom: "Exemple",
  commune: "Nouméa",
  courriels: ["marie@exemple.nc", "m.exemple@exemple.com"],
  pseudos: ["marie_ex", "marie98"],
  services: ["google", "facebook", "whatsapp", "banque"],
  territoire: "nc",
  graphies: ["Marie Exemple-Fictif"],
  telephones: [{ numero: "+687123456", nature: "mien" }, { numero: "+687987654", nature: "errone" }],
  naissance: "1990-04-02",
  adresse_postale: "",
};

function lisible(n: string): string {
  return n.startsWith("+687") ? `+687 ${n.slice(4).replace(/(\d{2})(?=\d)/g, "$1 ")}` : n;
}

const ecartees = new Set<string>();
const pagesVues = () => (bilan?.pages ?? []).filter((p) => !ecartees.has(p.adresse));

function lignes(): T.LigneDonnee[] {
  const l = (cle: string, genre: string, libelle: string, valeur: string, nature = "", fuite = 0): T.LigneDonnee => {
    const pages = pagesVues().filter((p) => p.cles.includes(cle)).length;
    const inscrit = registres.filter((r) => !ecartees.has(r.adresse) && r.cles.includes(cle)).length;
    return { cle, genre, libelle, valeur, nature, pages, registres: inscrit, fuites: fuite, etat: pages || fuite || inscrit ? "exposee" : bilan ? (bilan.restantes ? "partiel" : "rien") : "", le: !pages && !fuite && bilan ? bilan.le : "" };
  };
  const natures: Record<string, string> = { errone: "Numéro erroné associé à mon nom", ancien: "Ancien numéro", mien: "Le mien" };
  return [
    ...(profil.nom ? [l("nom", "nom", "Votre nom", [`${profil.prenom} ${profil.nom}`, ...profil.graphies].join(", "))] : []),
    ...profil.telephones.map((t) => l(`tel:${t.numero}`, "telephone", "Numéro de téléphone", lisible(t.numero), natures[t.nature])),
    ...profil.courriels.map((c) => l(`courriel:${c}`, "courriel", "Adresse de courriel", c, "", fuites.filter((f) => f.courriel === c && f.etat !== "traitee").length)),
    ...(profil.naissance ? [l("naissance", "naissance", "Date de naissance", profil.naissance)] : []),
    ...(profil.adresse_postale ? [l("adresse", "adresse", "Adresse postale", profil.adresse_postale)] : []),
  ];
}

const g = (q: string) => `https://www.google.com/search?q=${encodeURIComponent(q).replace(/%20/g, "+")}`;
function recherchesExposition(): T.Recherche[] {
  const v: T.Recherche[] = [];
  const nom = `${profil.prenom} ${profil.nom}`;
  for (const t of profil.telephones) {
    const l = t.numero.slice(4);
    const ou = [lisible(t.numero), l.replace(/(\d{2})(?=\d)/g, "$1 "), l.replace(/(\d{2})(?=\d)/g, "$1."), l].map((x) => `"${x}"`).join(" OR ");
    for (const moteur of ["Google", "Bing", "DuckDuckGo", "Qwant"])
      v.push({ groupe: `Le numéro ${lisible(t.numero)}`, titre: `« ${nom} » et ce numéro, sous toutes ses écritures`, moteur, adresse: g(`"${nom}" (${ou})`) });
  }
  for (const moteur of ["Google", "Bing"]) v.push({ groupe: "Un numéro inconnu à côté de votre nom", titre: `« ${nom} » avec « tél », « portable » ou « contact »`, moteur, adresse: g(`"${nom}" (tél OR téléphone OR portable OR contact)`) });
  v.push({ groupe: "Documents", titre: `« ${nom} » dans des PDF`, moteur: "Google", adresse: g(`"${nom}" filetype:pdf`) });
  v.push({ groupe: "Annuaires", titre: "Votre fiche dans l’annuaire de l’OPT (1012.nc)", moteur: "1012.nc", adresse: "https://www.1012.nc/" });
  v.push({ groupe: "Outils officiels", titre: "Résultats vous concernant (Google) : vos numéros, adresses et courriels dans les résultats", moteur: "Google", adresse: "https://myactivity.google.com/results-about-you" });
  return v;
}

const demarches: T.Demarche[] = [
  { id: "page-web", cas: "page-web", territoire: "tous", titre: "Une page publie vos coordonnées", texte: "Notez la page, puis envoyez le courrier de retrait au site.", lien: "", verifie: "" },
  { id: "numero-errone", cas: "numero-errone", territoire: "tous", titre: "Un numéro qui n’est pas le vôtre est publié à côté de votre nom", texte: "Préparez le courrier de rectification pour chaque page trouvée.", lien: "", verifie: "" },
  { id: "liste-rouge-opt", cas: "annuaire", territoire: "nc", titre: "Liste rouge de l’OPT", texte: "La liste rouge retire vos coordonnées de l’annuaire papier, de 1012.nc et des renseignements téléphoniques. La demande se fait auprès du service clientèle de l’OPT.", lien: "https://service-public.nc/annuaire/opt-nc", verifie: "2026-12-16" },
  { id: "registre-sirene", cas: "registre", territoire: "tous", titre: "Masquer votre nom et votre adresse dans Sirene (entreprise individuelle)", texte: "La demande se fait en ligne avec FranceConnect. Elle ne vaut que pour Sirene.", lien: "https://www.insee.fr/fr/information/7456564", verifie: "2026-12-16" },
  { id: "demarchage-nc", cas: "demarchage", territoire: "nc", titre: "Démarchage téléphonique en Nouvelle-Calédonie", texte: "Aucun dispositif calédonien d’opposition au démarchage n’a été trouvé.", lien: "", verifie: "2026-12-16" },
  { id: "fuite-numero", cas: "fuite", territoire: "tous", titre: "Votre numéro figure dans une fuite de données", texte: "Une base qui a fuité ne s’efface pas. Demandez à votre opérateur un code contre le transfert frauduleux de la ligne.", lien: "", verifie: "" },
  { id: "identite", cas: "identite", territoire: "tous", titre: "Votre pièce d’identité est exposée ou utilisée", texte: "Déposez une main courante ou une plainte, prévenez vos banques.", lien: "https://www.service-public.gouv.fr/particuliers/vosdroits/F37944", verifie: "2026-12-16" },
];

const fuites: T.Fuite[] = [
  { courriel: "marie@exemple.nc", nom: "BoutiqueFictive", titre: "Boutique fictive", domaine: "boutique-fictive.example", date: "2024-03-02", donnees: ["Adresses de courriel", "Mots de passe", "Noms"], description: "In March 2024, a fictitious shop suffered a data breach.", verifiee: true, etat: "a-traiter", vue_le: jour(-2), source: "XposedOrNot" },
  { courriel: "marie@exemple.nc", nom: "ForumFictif", titre: "Forum fictif", domaine: "forum-fictif.example", date: "2019-07-14", donnees: ["Adresses de courriel", "Numéros de téléphone"], description: "", verifiee: true, etat: "a-traiter", vue_le: jour(-2), source: "XposedOrNot" },
  { courriel: "m.exemple@exemple.com", nom: "JeuFictif", titre: "Jeu fictif", domaine: "", date: "2016-01", donnees: [], description: "", verifiee: false, etat: "traitee", vue_le: jour(-40), source: "LeakCheck" },
];
const verifications: Record<string, string> = { "marie@exemple.nc": `${jour(-2)}T08:30:00` };

const services: [string, string][] = [
  ["google", "Google (Gmail, YouTube)"], ["microsoft", "Microsoft (Outlook, Office)"], ["apple", "Apple (iCloud)"], ["facebook", "Facebook"],
  ["instagram", "Instagram"], ["whatsapp", "WhatsApp"], ["tiktok", "TikTok"], ["linkedin", "LinkedIn"], ["x", "X"], ["banque", "Banque en ligne"],
];

const themes: T.Theme[] = [
  { id: "mots-de-passe", titre: "Mots de passe", ordre: 1, intro: "Un mot de passe par service, rangé dans un gestionnaire.", fiches: [
    { id: "gestionnaire", titre: "Installer un gestionnaire de mots de passe", services: [], risque: "Un même mot de passe partout ouvre tous vos comptes quand l’un d’eux fuit.", geste: "Installez un gestionnaire et laissez-le créer vos mots de passe.", chemin: "", lien: "https://cyber.gouv.fr/", verifie: jour(-20) },
    { id: "mdp-google", titre: "Changer le mot de passe Google s’il a servi ailleurs", services: ["google"], risque: "Votre boîte de courriel permet de réinitialiser tous vos autres comptes.", geste: "Choisissez un mot de passe long et unique.", chemin: "Compte Google, Sécurité, Mot de passe", lien: "https://myaccount.google.com/security", verifie: "" },
  ] },
  { id: "double-authentification", titre: "Double authentification", ordre: 2, intro: "Un second facteur bloque la plupart des prises de compte.", fiches: [
    { id: "2fa-google", titre: "Activer la validation en deux étapes sur Google", services: ["google"], risque: "Un mot de passe volé suffit à entrer.", geste: "Activez la validation en deux étapes avec une application.", chemin: "Compte Google, Sécurité, Validation en deux étapes", lien: "https://myaccount.google.com/signinoptions/two-step-verification", verifie: jour(-30) },
    { id: "2fa-facebook", titre: "Activer l’authentification à deux facteurs sur Facebook", services: ["facebook"], risque: "Les comptes Facebook volés servent aux arnaques auprès de vos proches.", geste: "Activez-la avec une application d’authentification.", chemin: "Paramètres, Espace Comptes, Mot de passe et sécurité", lien: "https://accountscenter.facebook.com/password_and_security", verifie: "" },
    { id: "2fa-whatsapp", titre: "Activer la vérification en deux étapes sur WhatsApp", services: ["whatsapp"], risque: "Un code reçu par SMS et transmis à un escroc lui donne votre compte.", geste: "Choisissez un code PIN à six chiffres.", chemin: "Paramètres, Compte, Validation en deux étapes", lien: "", verifie: "" },
    { id: "2fa-tiktok", titre: "Activer la vérification en deux étapes sur TikTok", services: ["tiktok"], risque: "", geste: "", chemin: "", lien: "", verifie: "" },
  ] },
];
const etatsHygiene: Record<string, T.EtatFiche> = { gestionnaire: { etat: "fait", le: jour(-10) } };

const recherches: T.Recherche[] = [
  { groupe: "Votre nom", titre: "\"Marie Exemple\"", moteur: "Google", adresse: "https://www.google.com/search?q=%22Marie+Exemple%22" },
  { groupe: "Votre nom", titre: "\"Marie Exemple\"", moteur: "Bing", adresse: "https://www.bing.com/search?q=%22Marie+Exemple%22" },
  { groupe: "Votre nom", titre: "\"Marie Exemple\" Nouméa", moteur: "Google", adresse: "https://www.google.com/search?q=%22Marie+Exemple%22+Noum%C3%A9a" },
  { groupe: "Vos pseudos", titre: "\"marie_ex\"", moteur: "DuckDuckGo", adresse: "https://duckduckgo.com/?q=%22marie_ex%22" },
  { groupe: "Outils des moteurs", titre: "Résultats vous concernant (Google)", moteur: "Google", adresse: "https://myactivity.google.com/results-about-you" },
  { groupe: "Vos photos", titre: "Recherche par image", moteur: "Google Lens", adresse: "https://lens.google.com/" },
];

// « ?vierge=1 » : aucune vérification encore faite.
const vierge = new URLSearchParams(location.search).get("vierge") === "1";
const MOTEURS: [string, string][] = [["google", "Google"], ["bing", "Bing"], ["duckduckgo", "DuckDuckGo"], ["brave", "Brave Search"], ["qwant", "Qwant"], ["ecosia", "Ecosia"]];
// « ?navigateur=1 » : extension compagnon activée.
let moteurs: string[] = new URLSearchParams(location.search).get("navigateur") === "1" ? ["google", "bing", "duckduckgo"] : [];
const pageDe = (p: Partial<T.PageTrouvee>): T.PageTrouvee => ({
  adresse: "", hote: new URL(p.adresse ?? "https://x.example").hostname, titre: "", extrait: "", montre: [], cles: [], numero: "",
  autre_numero: false, autre_courriel: false, lue: true, dans_page: true, nouvelle: false, pdf: (p.adresse ?? "").endsWith(".pdf"), vue_le: jour(-7), ...p,
});
const pagesConnues = [
  pageDe({ adresse: "https://club-fictif.example/contacts", titre: "Contacts du club fictif", extrait: "Marie Exemple, trésorière, 98 76 54.", montre: ["Nom", "Numéro erroné"], cles: ["nom", "tel:+687987654"], numero: "+687 98 76 54" }),
  pageDe({ adresse: "https://annonces-fictives.example/velo-123", titre: "Vélo de ville, Nouméa", extrait: "Contacter Marie Exemple au 12 34 56 ou par courriel.", montre: ["Nom", "Numéro de téléphone", "Adresse de courriel"], cles: ["nom", "tel:+687123456", "courriel:marie@exemple.nc"], numero: "+687 12 34 56" }),
  pageDe({ adresse: "https://annonces-fictives.example/table-456", titre: "Table en bois, Nouméa", extrait: "Marie Exemple, 12 34 56, après 17 h.", montre: ["Nom", "Numéro de téléphone"], cles: ["nom", "tel:+687123456"], numero: "+687 12 34 56" }),
  pageDe({ adresse: "https://reseau-fictif.example/marie98", titre: "marie98", extrait: "Profil public de marie98.", montre: ["Pseudo"], cles: ["pseudo:marie98"], lue: false, dans_page: false }),
  pageDe({ adresse: "https://fr.reseau-fictif.example/groupes/noumea", titre: "Groupe Nouméa", extrait: "Nouveau membre : marie98 (Marie Exemple).", montre: ["Nom", "Pseudo"], cles: ["nom", "pseudo:marie98"] }),
  pageDe({ adresse: "https://annuaire-fictif.example/e", titre: "Artisans de Nouméa", extrait: "Marie Exemple, couture, [numéro masqué], [adresse masquée].", montre: ["Nom"], cles: ["nom"], autre_numero: true, autre_courriel: true }),
  pageDe({ adresse: "https://photos-fictives.example/p/123", titre: "Photo partagée", extrait: "", lue: false, dans_page: false }),
];
const pageNouvelle = pageDe({ adresse: "https://association-fictive.example/ag-2026.pdf", titre: "Compte rendu d’assemblée (PDF)", extrait: "Présents : Marie Exemple, 12 34 56, et 14 membres.", montre: ["Nom", "Numéro de téléphone"], cles: ["nom", "tel:+687123456"], numero: "+687 12 34 56", nouvelle: true, vue_le: jour(0) });
const bilanDe = (pages: T.PageTrouvee[], le: string): T.Bilan => ({ questions: 18, restantes: 0, ecartees: 41, non_lues: 0, disparues: [], avertissement: "", le, pages });
let bilan: T.Bilan | null = vierge ? null : bilanDe(pagesConnues, `${jour(-7)}T09:12:00`);
let comptes: T.Compte[] = vierge ? [] : [
  { service: "GitHub", identifiant: "marie_ex", adresse: "https://github.com/marie_ex", vu_le: jour(-7), nouveau: false, photo: "" },
  { service: "Lichess", identifiant: "marie_ex", adresse: "https://lichess.org/@/marie_ex", vu_le: jour(-7), nouveau: false, photo: "" },
];
let derniere: T.Resume | null = vierge ? null : { le: `${jour(-7)}T09:12:00`, nouvelles_fuites: 0, nouvelles_pages: 0, nouveaux_comptes: 0, nouveaux_registres: 0, demandes_disparues: 0, avertissements: [], arretee: false, limite: false };
let registres: T.Inscription[] = vierge ? [] : [
  { registre: "Recherche d’entreprises", adresse: "https://annuaire-entreprises.data.gouv.fr/entreprise/123456782", numero: "123456782", titre: "Marie Exemple", role: "Entrepreneur individuel", lieu: "Nouméa", montre: ["Nom", "Année de naissance", "Adresse postale"], cles: ["nom", "adresse"], confirme: true, active: true, date: jour(-900), vu_le: jour(-7), nouveau: false },
  { registre: "BODACC", adresse: "https://www.bodacc.fr/pages/annonces-commerciales-detail/?q.id=id:X1", numero: "", titre: "Atelier Fictif", role: "Immatriculations", lieu: "Lyon", montre: ["Nom"], cles: ["nom"], confirme: false, active: true, date: jour(-2000), vu_le: jour(-7), nouveau: false },
];
let album: T.Album = { photos: [], copies: [], le: "", images: 0, pages: 0 };
const suiveurs: ((p: T.Progression) => void)[] = [];
const suiveur = (p: T.Progression) => suiveurs.forEach((f) => f(p));
let arretDemande = false;
let hebdo = false;

const sansContact: T.Contact = { courriels: [], formulaire: "", source: "", le: "" };
const suite = { relancee_le: "", releve: "", releve_le: "", deja_lue: true, contact: sansContact };
let trouvailles: T.Trouvaille[] = [
  { ...suite, id: "t1", adresse: "https://annuaire-fictif.example/marie-exemple", montre: ["Adresse postale", "Numéro de téléphone"], souhait: "retirer", etat: "demandee", demandee_le: jour(-45), notes: "Formulaire de contact du site rempli.", ajoutee_le: jour(-50), numero: "", releve: "visible", releve_le: jour(-7) },
  { ...suite, id: "t2", adresse: "https://club-fictif.example/membres.pdf", montre: ["Numéro erroné"], souhait: "corriger", etat: "a-demander", demandee_le: "", notes: "Le numéro de la liste n’est pas le mien.", ajoutee_le: jour(-3), numero: "+687 98 76 54" },
];

const courriers: T.Courriers = {
  fondement: {
    metropole: "En application de l’article 17 du règlement général sur la protection des données (RGPD)",
    nc: "En application de la loi n° 78-17 du 6 janvier 1978 relative à l’informatique, aux fichiers et aux libertés, applicable en Nouvelle-Calédonie",
  },
  fondement_rectification: {
    metropole: "l’article 16 du RGPD",
    nc: "l’article 50 de la loi n° 78-17 du 6 janvier 1978, applicable en Nouvelle-Calédonie",
  },
  modeles: [
    { id: "retrait-site", titre: "Demande de retrait à un site", destinataire: "le responsable du site (mentions légales)", objet: "Demande d’effacement de données personnelles", corps: "Madame, Monsieur,\n\n{fondement}, je vous demande d’effacer les données me concernant ({donnees}) publiées à l’adresse {adresse_page}.\n\nJe vous remercie de me répondre dans un délai d’un mois.\n\n{nom}" },
    { id: "dereferencement-moteur", titre: "Demande de déréférencement", destinataire: "le moteur de recherche, par son formulaire", objet: "Demande de déréférencement", corps: "Je demande le déréférencement de la page {adresse_page}, qui affiche {donnees}.\n\n{nom}" },
    { id: "rectification", titre: "Demande de rectification", destinataire: "le responsable du site ou de l’annuaire", objet: "Demande de rectification de données personnelles inexactes", corps: "Madame, Monsieur,\n\nLa page {adresse_page} publie à côté de mon nom des informations inexactes : {donnees}. Sur le fondement de {fondement_rectification}, je vous demande de les corriger ou de les retirer.\n\n{nom}" },
    { id: "relance-un-mois", titre: "Relance après un mois", destinataire: "le responsable du site", objet: "Relance : demande d’effacement du {date}", corps: "Madame, Monsieur,\n\nLe {date}, je vous ai demandé d’effacer mes données publiées à l’adresse {adresse_page}. Sans réponse de votre part, je vous relance.\n\n{nom}" },
  ],
  recours: [
    { territoire: "tous", titre: "Plainte auprès de la CNIL", texte: "Sans réponse après un mois, vous pouvez adresser une plainte en ligne à la CNIL.", lien: "https://www.cnil.fr/fr/plaintes", verifie: "" },
    { territoire: "nc", titre: "Signaler un contenu illicite", texte: "Un contenu manifestement illicite se signale sur la plateforme Pharos.", lien: "https://www.internet-signalement.gouv.fr/", verifie: "" },
  ],
};

const historique: T.Historique[] = [
  { genre: "entreprise", cle: "1234567", titre: "Boulangerie du Lagon", le: `${jour(-1)}T10:00:00` },
  { genre: "domaine", cle: "exemple.nc", titre: "exemple.nc", le: `${jour(-3)}T14:00:00` },
];

const journal: T.EntreeJournal[] = [
  { heure: `${jour(-1)}T10:00:01`, source: "RIDET", adresse: "https://data.gouv.nc/api/explore/v2.1/catalog/datasets/entreprises-actives-au-ridet/records?where=rid7%3D%221234567%22", resultat: "200", duree_ms: 412 },
  { heure: `${jour(-1)}T10:00:02`, source: "LeakCheck", adresse: "https://leakcheck.io/api/public?check=6b1c0f0a52de4c19a7be3d11", resultat: "200", duree_ms: 380 },
  { heure: `${jour(-1)}T10:00:03`, source: "crt.sh", adresse: "https://crt.sh/?q=exemple.nc&output=json", resultat: "délai dépassé", duree_ms: 60000 },
];

const ficheNc: T.FicheEntreprise = {
  pays: "nc", numero: "1234567", denomination: "Boulangerie du Lagon", sigle: "BDL", enseignes: ["Le Pain du Lagon", "Lagon Express"], forme: "Société à responsabilité limitée",
  date_creation: "", date_fermeture: "", etat: "active", activite: "Boulangerie et boulangerie-pâtisserie", lieu: "Nouméa, Province Sud", effectif: "",
  entrepreneur_individuel: false,
  etablissements: [
    { numero: "1234567.001", libelle: "Le Pain du Lagon", lieu: "Nouméa", actif: true, siege: true },
    { numero: "1234567.002", libelle: "Lagon Express", lieu: "Dumbéa", actif: true, siege: false },
  ],
  dirigeants: [], annonces: [],
  sources: [{ nom: "RIDET (ISEE, données ouvertes)", lien: "https://data.gouv.nc/", lu_le: maintenant(), erreur: "" }],
  constats: [
    { niveau: "en-ordre", titre: "Entreprise active au RIDET", detail: "Elle figure parmi les entreprises actives publiées par l’ISEE.", source: "RIDET" },
    { niveau: "information", titre: "Date de création non publiée", detail: "Le RIDET en données ouvertes ne publie pas la date de création.", source: "RIDET" },
  ],
  lu_le: maintenant(),
};

const ficheFr: T.FicheEntreprise = {
  pays: "france", numero: "123456782", denomination: "Atelier Fictif", sigle: "", enseignes: [], forme: "Société par actions simplifiée",
  date_creation: jour(-120), date_fermeture: "", etat: "active", activite: "Commerce de détail", lieu: "Lyon (69003)", effectif: "Aucun salarié",
  entrepreneur_individuel: false, etablissements: [{ numero: "12345678200015", libelle: "Siège", lieu: "Lyon", actif: true, siege: true }],
  dirigeants: [{ nom: "Société Mère Fictive", qualite: "Président", personne_morale: true }],
  annonces: [{ date: jour(-118), famille: "Immatriculation", nature: "Création", tribunal: "Greffe du tribunal de commerce de Lyon", lien: "https://www.bodacc.fr/" }],
  sources: [{ nom: "Recherche d’entreprises", lien: "https://recherche-entreprises.api.gouv.fr/", lu_le: maintenant(), erreur: "" }, { nom: "BODACC", lien: "https://bodacc-datadila.opendatasoft.com/", lu_le: maintenant(), erreur: "" }],
  constats: [{ niveau: "a-surveiller", titre: "Créée il y a 4 mois", detail: "Une société très récente n’a pas d’historique : demandez des références.", source: "Recherche d’entreprises" }],
  lu_le: maintenant(),
};

function reconnaitre(s: string): T.Requete {
  const t = s.trim();
  const c = t.replace(/[\s.]/g, "");
  if (/^\d{7}$/.test(c)) return { type: "ridet", valeur: { entreprise: c, etablissement: null } };
  if (/^\d{10}$/.test(c)) return { type: "ridet", valeur: { entreprise: c.slice(0, 7), etablissement: c.slice(7) } };
  if (/^\d{9}$/.test(c)) return { type: "siren", valeur: c };
  if (/^\d{14}$/.test(c)) return { type: "siret", valeur: c };
  if (/\n/.test(t) && /^(received|from|subject):/im.test(t)) return { type: "en-tetes", valeur: t };
  if (/^[^@\s]+@[^@\s]+\.[a-z]{2,}$/i.test(t)) return { type: "courriel", valeur: t };
  const d = t.replace(/^https?:\/\//, "").replace(/\/.*$/, "").replace(/^www\./, "");
  if (/^[a-z0-9-]+(\.[a-z0-9-]+)+$/i.test(d)) return { type: "domaine", valeur: d.toLowerCase() };
  return { type: "nom", valeur: t };
}

export const api: Api = {
  etatInitial: async () => {
    await attendre(20);
    const tout = themes.flatMap((t) => t.fiches).filter((f) => !f.services.length || f.services.some((s) => profil.services.includes(s)));
    return {
      version: "essai", premier_lancement_fait: premierFait(), profil: structuredClone(profil), services,
      fuites_a_traiter: fuites.filter((f) => f.etat !== "traitee").length, derniere_verification: Object.values(verifications).sort().pop() ?? "",
      hygiene_faites: tout.filter((f) => etatsHygiene[f.id]?.etat === "fait").length, hygiene_total: tout.length, historique: structuredClone(historique),
      pages_exposees: pagesVues().filter((p) => p.montre.length > 1).length, pages_nouvelles: pagesVues().filter((p) => p.nouvelle).length,
      pages_a_traiter: pagesVues().filter((p) => (p.autre_numero || p.autre_courriel || p.montre.some((m) => m !== "Nom" && m !== "Pseudo")) && !trouvailles.some((t) => t.adresse === p.adresse)).length,
      comptes: comptes.filter((c) => !ecartees.has(c.adresse)).length, a_demander: trouvailles.filter((t) => t.etat === "a-demander").length,
      a_relancer: trouvailles.filter((t) => t.etat === "demandee" && t.releve !== "disparue" && (t.relancee_le || t.demandee_le) < jour(-30)).length,
      a_confirmer: trouvailles.filter((t) => t.etat !== "retiree" && t.releve === "disparue").length, derniere, veille_hebdo: hebdo,
    };
  },
  terminerPremierLancement: async () => void sessionStorage.setItem("essai:premier", "1"),
  profilEnregistrer: async (p) => (Object.assign(profil, p), structuredClone(profil)),
  fuitesVerifier: async () => {
    await attendre(400);
    return profil.courriels.map((c) => ((verifications[c] = maintenant()), { courriel: c, statut: "verifiee" as const, message: "", nouvelles: 0 }));
  },
  fuitesListe: async () => ({ fuites: structuredClone(fuites), verifications: { ...verifications } }),
  fuiteMarquer: async (courriel, nom, etat) => {
    const f = fuites.find((x) => x.courriel === courriel && x.nom === nom);
    if (f) f.etat = etat;
  },
  motDePasseVerifier: async (m) => (await attendre(), m === "motdepasse" || m === "123456" ? 1_234_567 : 0),
  hygieneLire: async () => ({ themes: structuredClone(themes), etats: structuredClone(etatsHygiene), services: [...profil.services] }),
  hygieneMarquer: async (id, etat) => void (etatsHygiene[id] = { etat, le: maintenant() }),
  recherchesLire: async () => structuredClone(recherches),
  trouvaillesLire: async () => ({ trouvailles: structuredClone(trouvailles), courriers, territoire: profil.territoire, nom: `${profil.prenom} ${profil.nom}`.trim() }),
  trouvailleEnregistrer: async (t) => {
    const n = { ...t, id: t.id || `t${Date.now()}${trouvailles.length}`, ajoutee_le: t.ajoutee_le || jour(0) };
    trouvailles = [n, ...trouvailles.filter((x) => x.id !== n.id)];
    return n;
  },
  trouvailleSupprimer: async (id) => void (trouvailles = trouvailles.filter((x) => x.id !== id)),
  expositionLire: async () => (await attendre(60), { lignes: lignes(), recherches: recherchesExposition(), demarches: structuredClone(demarches), territoire: profil.territoire }),
  telephoneAjouter: async (numero, nature) => {
    const n = `+687${numero.replace(/\D/g, "").slice(-6)}`;
    if (!profil.telephones.some((t) => t.numero === n)) profil.telephones.push({ numero: n, nature });
    return structuredClone(profil);
  },
  reconnaitre: async (s) => reconnaitre(s),
  entrepriseChercher: async (nom) => {
    await attendre(300);
    if (/^zzz/i.test(nom)) return { candidats: [], erreurs: [] };
    return {
      candidats: [
        { pays: "nc", numero: "1234567", denomination: "Boulangerie du Lagon", lieu: "Nouméa", activite: "Boulangerie", actif: true },
        { pays: "france", numero: "123456782", denomination: "Atelier Fictif", lieu: "Lyon (69003)", activite: "Commerce de détail", actif: true },
      ],
      erreurs: [],
    };
  },
  entrepriseFiche: async (saisie) => {
    await attendre(300);
    const c = saisie.replace(/\D/g, "");
    if (c.length >= 9 && c.startsWith("123456782")) return structuredClone(ficheFr);
    if (c.length <= 10 && c.startsWith("1234567")) return structuredClone(ficheNc);
    throw "Numéro absent des entreprises actives du RIDET";
  },
  domaineEnregistrement: async () => (await attendre(200), {
    source: "whois", creation: "2012-05-03", expiration: jour(40), mise_a_jour: "2025-05-03", registraire: "OPT-NC", titulaire: "Boulangerie du Lagon",
    serveurs_noms: ["ns1.exemple.nc", "ns2.exemple.nc"], statuts: [],
    constats: [{ niveau: "a-surveiller", titre: "Expire dans 40 jours", detail: "Un domaine non renouvelé peut être racheté par un tiers.", source: "WHOIS" }], lu_le: maintenant(),
  }),
  domaineDns: async () => (await attendre(150), {
    ipv4: ["203.0.113.10"], ipv6: [], mx: ["10 mx.exemple.nc"], ns: ["ns1.exemple.nc"], spf: "v=spf1 mx -all", dmarc: "v=DMARC1; p=none", caa: [], hebergeur: "Hébergeur fictif, NC",
    constats: [{ niveau: "a-surveiller", titre: "DMARC en mode observation", detail: "La politique p=none ne bloque pas les courriels usurpant ce domaine.", source: "DNS" }], lu_le: maintenant(),
  }),
  domaineCertificats: async () => {
    await attendre(600);
    throw "crt.sh ne répond pas (502). Réessayez plus tard.";
  },
  domaineSite: async (d) => (await attendre(250), {
    adresse: `https://${d}`, adresse_finale: `https://www.${d}/`, statut: 200, https: true, http_redirige: true, redirection_externe: "", titre: "Boulangerie du Lagon, Nouméa",
    certificat: { emetteur: "Let's Encrypt", sujet: `CN=${d}`, debut: jour(-30), fin: jour(60), noms: [d, `www.${d}`] },
    en_tetes: [
      { nom: "strict-transport-security", present: true, valeur: "max-age=31536000", role: "Impose HTTPS" },
      { nom: "content-security-policy", present: false, valeur: "", role: "Limite les scripts chargés" },
    ],
    mentions_legales: `https://www.${d}/mentions-legales`, numeros: [{ genre: "ridet", valeur: "1234567", valide: true }],
    constats: [{ niveau: "en-ordre", titre: "Mentions légales trouvées", detail: "Elles citent le RIDET 1 234 567.", source: "Site" }], lu_le: maintenant(),
  }),
  domaineVariantes: async (d) => (await attendre(500), [{ domaine: d.replace(".", "-nc."), genre: "Trait d’union ajouté", ipv4: ["198.51.100.7"] }]),
  courrielAnalyser: async (s) => {
    await attendre(200);
    const entetes = /\n/.test(s);
    const de = (/^from:.*?<([^>]+)>/im.exec(s)?.[1] ?? /[^\s<]+@[^\s>]+/.exec(s)?.[0] ?? s).trim();
    const repondre = (/^reply-to:\s*<?([^>\s]+)/im.exec(s)?.[1] ?? "").trim();
    const auth = (k: string) => new RegExp(`${k}=(\\w+)`).exec(s)?.[1] ?? "";
    const constats: T.Constat[] = [];
    if (!entetes) constats.push({ niveau: "information", titre: "Adresse seule", detail: "Collez les en-têtes complets pour vérifier l’authentification du message.", source: "Reflet" });
    if (repondre && repondre.split("@")[1] !== de.split("@")[1])
      constats.push({ niveau: "a-traiter", titre: "Les réponses partent vers un autre domaine", detail: `Répondre envoie votre message à ${repondre}, pas à l’expéditeur affiché.`, source: "En-têtes du message" });
    if (auth("dmarc") === "fail" || auth("spf") === "fail")
      constats.push({ niveau: "a-traiter", titre: "Authentification échouée", detail: "Le domaine de l’expéditeur n’a pas autorisé ce serveur d’envoi : l’adresse affichée est probablement usurpée.", source: "En-têtes du message" });
    return {
      expediteur: de, domaine: de.split("@")[1] ?? "", repondre_a: repondre, chemin_retour: (/^return-path:\s*<([^>]+)>/im.exec(s)?.[1] ?? ""),
      spf: auth("spf"), dkim: auth("dkim"), dmarc: auth("dmarc"), relais: (s.match(/^received:/gim) ?? []).length, constats,
    };
  },
  historiqueEffacer: async () => void historique.splice(0),
  reglagesLire: async () => ({ conservation_jours: 7, veille_hebdo: hebdo, a_cle_firecrawl: false, moteurs: [...moteurs], moteurs_proposes: MOTEURS, dossier_extension: "C:\\Users\\vous\\AppData\\Roaming\\Reflet\\extension", taille: 18_432, dossier: "C:\\Users\\vous\\AppData\\Roaming\\Reflet\\donnees.bin", hotes: ["data.gouv.nc", "recherche-entreprises.api.gouv.fr", "crt.sh", "api.xposedornot.com", "leakcheck.io", "api.firecrawl.dev"] }),
  reglagesConservation: async () => {},
  veilleLire: async () => structuredClone({
    questions: 18, bilan: bilan && { ...bilan, pages: pagesVues() }, ecartees: (bilan?.pages ?? []).filter((p) => ecartees.has(p.adresse)),
    comptes: comptes.filter((c) => !ecartees.has(c.adresse)), comptes_ecartes: comptes.filter((c) => ecartees.has(c.adresse)),
    registres: registres.filter((r) => !ecartees.has(r.adresse)), registres_ecartes: registres.filter((r) => ecartees.has(r.adresse)), registres_le: derniere?.le ?? "",
    comptes_le: derniere?.le ?? "", derniere, en_cours: false,
    moteurs: MOTEURS.filter(([m]) => moteurs.includes(m)).map(([, n]) => n),
  }),
  veilleEcarter: async (a, oui) => void (oui ? ecartees.add(a) : ecartees.delete(a)),
  veilleOublier: async () => {
    bilan = derniere = null;
    comptes = [];
    registres = [];
    album = { photos: [], copies: [], le: "", images: 0, pages: 0 };
    ecartees.clear();
  },
  navigateurRegler: async (m) => void (moteurs = m),
  navigateurTester: async () => {
    await attendre(200);
    return true;
  },
  navigateurDossier: async () => {},
  veilleHebdoRegler: async (a) => void (hebdo = a),
  suivre: async (f) => void suiveurs.push(f),
  verificationArreter: async () => void (arretDemande = true),
  photosLire: async () => structuredClone(album),
  photosComparer: async () => {
    for (let fait = 0; fait <= 7; fait++) {
      suiveur({ etape: "photos", fait, total: 7, page: null });
      await attendre(40);
    }
    const choisies = album.photos.filter((p) => !p.compte);
    album = {
      photos: [...choisies, { id: "p1", nom: "GitHub, marie_ex", image: "https://avatars.githubusercontent.com/u/1?v=4", compte: "https://github.com/marie_ex", empreinte: "00", ajoutee_le: maintenant() }],
      copies: [{ photo: "p1", page: "https://annonces-fictives.example/velo-123", hote: "annonces-fictives.example", titre: "Vélo de ville, Nouméa", image: "https://annonces-fictives.example/v.jpg", vu_le: maintenant() }],
      le: maintenant(), images: 38, pages: 7,
    };
    return structuredClone(album);
  },
  photoExaminer: async () => ({ empreinte: "ab", largeur: 4000, hauteur: 3000, cachees: [["Latitude", "22 deg 16 min 30 sec S"], ["Longitude", "166 deg 26 min 0 sec E"], ["Date de prise de vue", "2026-11-02 08:14:00"], ["Modèle de l’appareil", "Téléphone fictif"]], position: true }),
  photoSuivre: async (empreinte) => void album.photos.push({ id: empreinte, nom: "Photo choisie", image: "", compte: "", empreinte, ajoutee_le: maintenant() }),
  photoRetirer: async (id) => void (album.photos = album.photos.filter((p) => p.id !== id)),
  photoNettoyer: async (_d, nom) => `C:\\Users\\vous\\Documents\\Reflet\\${nom.replace(/\.[^.]+$/, "")}-propre.jpg`,
  toutVerifier: async () => {
    arretDemande = false;
    const premiere = !bilan;
    const pages = [{ ...pageNouvelle, nouvelle: !premiere }, ...pagesConnues];
    const etapes: [string, number][] = [["fuites", 2], ["recherche", 18], ["lecture", 12], ["precision", 8], ["comptes", 12], ["registres", 3], ["demandes", 2], ...(moteurs.length ? ([["navigateur", 23 * moteurs.length], ["liens", 30]] as [string, number][]) : [])];
    // « ?lent=1 » : le temps de regarder la progression.
    const pas = new URLSearchParams(location.search).get("lent") === "1" ? 250 : 12;
    for (const [etape, total] of etapes)
      for (let fait = 0; fait <= total && !arretDemande; fait++) {
        suiveur({ etape, fait, total, page: etape === "lecture" && fait >= 1 && fait <= 4 ? pages[fait - 1] : null, controles: etape === "navigateur" && fait > 8 && fait < 40 ? ["Google"] : [] });
        await attendre(pas);
      }
    const le = maintenant();
    bilan = bilanDe(structuredClone(arretDemande ? pages.slice(0, 2) : pages), le);
    if (!arretDemande) {
      const t1 = trouvailles.find((t) => t.id === "t1");
      if (t1) Object.assign(t1, { releve: "disparue", releve_le: le });
    }
    // « ?limite=1 » : le moteur refuse en cours de route.
    const limite = new URLSearchParams(location.search).get("limite") === "1";
    if (limite) Object.assign(bilan, { questions: 5, restantes: 13 });
    derniere = { le, nouvelles_fuites: 0, nouvelles_pages: premiere ? 0 : 1, nouveaux_comptes: 0, nouveaux_registres: 0, demandes_disparues: arretDemande ? 0 : 1, avertissements: [], arretee: arretDemande, limite };
    return structuredClone(derniere);
  },
  demandeRelire: async (id) => {
    await attendre(200);
    const t = trouvailles.find((x) => x.id === id)!;
    Object.assign(t, { releve: "visible", releve_le: maintenant() });
    return structuredClone(t);
  },
  demandeContact: async (id) => {
    await attendre(250);
    const t = trouvailles.find((x) => x.id === id)!;
    const h = new URL(t.adresse).hostname;
    t.contact = { courriels: [`contact@${h}`], formulaire: `https://${h}/contact`, source: `https://${h}/mentions-legales`, le: maintenant() };
    return structuredClone(t.contact);
  },
  cleFirecrawlEnregistrer: async () => {},
  cleFirecrawlTester: async () => "Clé valide",
  versionChercher: async () => (await attendre(), { version: "9.0.0", plus_recente: true }),
  journalLire: async () => structuredClone(journal),
  journalEffacer: async () => void journal.splice(0),
  donneesExporter: async () => "C:\\Users\\vous\\Documents\\Reflet\\reflet-export.json",
  donneesImporter: async () => {},
  toutEffacer: async () => {},
  rapportEnregistrer: async (nom, html) => {
    // Lu par les tests : le rapport n'a pas de fichier en mode essai.
    (window as unknown as { dernierRapport?: string }).dernierRapport = html;
    return `C:\\Users\\vous\\Documents\\Reflet\\${nom}.html`;
  },
  ouvrirLien: async () => {},
  ouvrirFichier: async () => {},
  montrerDossier: async () => {},
};
