// Lit la page de résultats affichée. Injectée telle quelle : elle ne dépend de rien d'extérieur.
export function lire() {
  const hote = location.hostname;
  // Heure d'ouverture de la page : fond.js écarte ainsi la page de la recherche précédente.
  const ouverte = performance.timeOrigin;
  const controle =
    /\/sorry\//.test(location.pathname) ||
    !!document.querySelector('#captcha-form, #b_captcha, .anomaly-modal__modal, #challenge-form, #challenge-running, iframe[src*="challenges.cloudflare.com"], iframe[src*="recaptcha"]:not([style*="hidden"])[title*="reCAPTCHA"], .captcha, #captcha');
  if (controle || /^(just a moment|un instant|captcha\b|vérification)/i.test(document.title)) return { etat: "controle", liens: [], ouverte };
  if (/^consent\./.test(hote)) return { etat: "consentement", liens: [], ouverte };

  const MOTEUR = /(^|\.)(google\.[a-z.]+|gstatic\.com|googleusercontent\.com|googleadservices\.com|doubleclick\.net|bing\.com|microsoft\.com|msn\.com|live\.com|microsofttranslator\.com|duckduckgo\.com|duck\.ai|brave\.com|qwant\.com|qwant\.org|ecosia\.org)$/i;
  const PUBLICITE = '#tads, #tadsb, #bottomads, [data-text-ad], .b_ad, [data-testid="ad"], [data-testid*="adResult"], [data-test-id*="ad-"], .result--ad, [data-layout="ad"]';
  const deballer = (a) => {
    try {
      const u = new URL(a, location.href);
      const p = u.searchParams;
      if (/google\./.test(u.hostname) && u.pathname === "/url") return p.get("q") || p.get("url");
      if (/duckduckgo\.com$/.test(u.hostname) && u.pathname === "/l/") return p.get("uddg");
      if (/bing\.com$/.test(u.hostname) && u.pathname.startsWith("/ck/")) {
        const c = (p.get("u") || "").slice(2).replace(/-/g, "+").replace(/_/g, "/");
        return new TextDecoder().decode(Uint8Array.from(atob(c), (x) => x.charCodeAt(0)));
      }
      return u.href;
    } catch {
      return null;
    }
  };
  const propre = (t, n) => (t || "").replace(/\s+/g, " ").trim().slice(0, n);
  const vus = new Map();
  // La colonne des résultats quand on la reconnaît ; sinon la page, sans ses menus.
  const zone = document.querySelector('#rso, #b_results, [data-testid="mainline"], ol.react-results--main, main #results, #results, [data-test-id="mainline"], .mainline, main') ?? document.body;
  for (const a of zone.querySelectorAll("a[href]")) {
    if (a.closest(`${PUBLICITE}, nav, header, footer, [role="navigation"]`)) continue;
    const url = deballer(a.getAttribute("href"));
    if (!url || !/^https?:\/\//i.test(url)) continue;
    let h;
    try {
      h = new URL(url).hostname;
    } catch {
      continue;
    }
    if (MOTEUR.test(h)) continue;
    const titre = propre(a.querySelector("h1, h2, h3, h4")?.textContent || a.textContent, 200);
    const cle = url.split("#")[0];
    const deja = vus.get(cle);
    if (deja) {
      if (a.querySelector("h1, h2, h3, h4") || !deja.titre) deja.titre = titre || deja.titre;
      continue;
    }
    // L'extrait : le plus petit bloc qui contient le lien et une phrase.
    let bloc = a.parentElement;
    let extrait = "";
    for (let i = 0; bloc && i < 7; i++, bloc = bloc.parentElement) {
      const t = propre(bloc.innerText, 900);
      // Au-delà, le bloc contient aussi les résultats voisins.
      if (extrait && (t.length > 600 || bloc === zone || bloc.querySelectorAll("h2, h3").length > 1)) break;
      extrait = t;
      if (t.length > titre.length + 120) break;
    }
    vus.set(cle, { url, titre, extrait: extrait.slice(0, 600) });
    if (vus.size >= 60) break;
  }
  const liens = [...vus.values()];
  return { etat: liens.length ? "resultats" : document.readyState === "complete" ? "vide" : "attente", liens, ouverte };
}
