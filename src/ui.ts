// Petits outils d'affichage : échappement, sélection, messages, dialogues.

/** Échappe un texte pour l'insérer dans du HTML (toute donnée venue d'une source ou d'une saisie). */
export function esc(v: unknown): string {
  return String(v ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function $<E extends Element = HTMLElement>(sel: string, racine: ParentNode = document): E {
  const e = racine.querySelector<E>(sel);
  if (!e) throw new Error(`Élément absent : ${sel}`);
  return e;
}

export function $$<E extends Element = HTMLElement>(sel: string, racine: ParentNode = document): E[] {
  return Array.from(racine.querySelectorAll<E>(sel));
}

/** Message d'erreur du cœur, lisible. */
export function erreur(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Erreur inattendue";
}

let minuterie = 0;
/** Annonce brève en bas de l'écran, lue par les lecteurs d'écran. */
export function annoncer(texte: string, genre: "info" | "erreur" = "info") {
  const z = $("#annonce");
  z.textContent = texte;
  z.dataset.genre = genre;
  z.hidden = false;
  window.clearTimeout(minuterie);
  minuterie = window.setTimeout(() => (z.hidden = true), genre === "erreur" ? 7000 : 4000);
}

/** Dialogue de confirmation natif (<dialog>), résolu par vrai ou faux. */
export function confirmer(titre: string, texte: string, bouton: string, destructif = false): Promise<boolean> {
  return new Promise((resoudre) => {
    const d = document.createElement("dialog");
    d.className = "dialogue";
    d.setAttribute("aria-labelledby", "dialogue-titre");
    d.innerHTML = `<h2 id="dialogue-titre">${esc(titre)}</h2><p>${esc(texte)}</p>
      <div class="dialogue__actions"><button type="button" class="ui-btn ui-btn--outline" value="non">Annuler</button>
      <button type="button" class="ui-btn ${destructif ? "ui-btn--destructive" : ""}" value="oui">${esc(bouton)}</button></div>`;
    document.body.append(d);
    const fin = (v: boolean) => {
      d.close();
      d.remove();
      resoudre(v);
    };
    d.addEventListener("cancel", (e) => {
      e.preventDefault();
      fin(false);
    });
    for (const b of $$<HTMLButtonElement>("button", d)) b.addEventListener("click", () => fin(b.value === "oui"));
    d.showModal();
    $<HTMLButtonElement>('button[value="non"]', d).focus();
  });
}

/** Bouton occupé pendant une promesse. */
export async function occupe<T>(b: HTMLButtonElement, texte: string, f: () => Promise<T>): Promise<T> {
  const avant = b.innerHTML;
  b.disabled = true;
  b.setAttribute("aria-busy", "true");
  b.textContent = texte;
  try {
    return await f();
  } finally {
    b.disabled = false;
    b.removeAttribute("aria-busy");
    b.innerHTML = avant;
  }
}
