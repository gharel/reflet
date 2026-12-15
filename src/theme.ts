// Thème clair, sombre ou du système (règle commune des outils de gharel.github.io, perso/design.md § 8).
import { I } from "./icones";
import { $ } from "./ui";

type Theme = "light" | "dark" | null;
const CLE = "skazy-outils:theme";
const racine = document.documentElement;

function lire(): Theme {
  try {
    const t = JSON.parse(localStorage.getItem(CLE) ?? "null");
    return t === "light" || t === "dark" ? t : null;
  } catch {
    return null;
  }
}

let courant: Theme = lire();

function appliquer(t: Theme) {
  courant = t;
  if (t) racine.dataset.theme = t;
  else delete racine.dataset.theme;
  const bouton = $<HTMLButtonElement>("#bouton-theme");
  const nom = t === "light" ? "clair" : t === "dark" ? "sombre" : "celui du système";
  bouton.innerHTML = t === "light" ? I.soleil : t === "dark" ? I.lune : I.systemeTheme;
  bouton.setAttribute("aria-label", `Thème : ${nom}. Changer de thème`);
  const couleur = getComputedStyle(racine).getPropertyValue("--theme-color").trim();
  $('meta[name="theme-color"]').setAttribute("content", couleur || "#ffffff");
}

export function initTheme() {
  appliquer(courant);
  $<HTMLButtonElement>("#bouton-theme").addEventListener("click", () => {
    const t: Theme = courant === null ? "light" : courant === "light" ? "dark" : null;
    try {
      if (t) localStorage.setItem(CLE, JSON.stringify(t));
      else localStorage.removeItem(CLE);
    } catch {
      /* stockage indisponible : le thème vaut pour la session */
    }
    appliquer(t);
  });
  window.addEventListener("storage", (e) => {
    if (e.key === CLE) appliquer(lire());
  });
  window.addEventListener("pageshow", () => appliquer(lire()));
}
