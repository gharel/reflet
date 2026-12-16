# 012 : Tout vérifier en un clic

Statut : codée (2.3.0), demandée par l’utilisateur le 16 décembre 2026. Dépend de l’ADR 0007.

**Objectif** : un bouton, un bilan, les nouveautés en tête.

- **Accueil** : « Tout vérifier » lance les fuites, la recherche, les comptes et la relecture des demandes. Progression réelle, pages affichées au fil de l’eau, bouton « Arrêter » qui garde ce qui est trouvé.
- **Mes données exposées** réunit l’ancien écran « Ce que le web montre » en trois onglets : Trouvé, Mes demandes, Mes données. Les anciennes ancres `#web` y mènent.
- L’état de chaque donnée est calculé (« Exposée sur 2 pages », « Rien trouvé »), plus de liste à régler à la main.
- « Ce n’est pas moi » écarte une page ou un compte, « Remettre » l’annule.
- Le premier lancement mène au profil.

**Critères** : une seconde recherche ne marque « Nouveau » que les pages jamais vues (test du cœur) ; l’arrêt rend un bilan partiel ; Playwright et axe-core sur les trois onglets.
- **2.3.1** : une recherche coupée par la limite du jour s’affiche « Recherche incomplète », jamais « Rien trouvé » ; la suivante reprend par les questions sans réponse. Les pages que Reflet ne peut pas lire sont listées « à vérifier ».
- **2.3.2** : les pages sont regroupées par domaine (sous-domaines réunis, sauf chez les hébergeurs), en blocs à déplier. Un domaine paraît une seule fois, dans la partie de sa page la plus gênante ; ceux qui montrent des coordonnées sont ouverts d’emblée.
- **2.3.3** : les PDF ont leurs propres questions (filtre `pdf` de Firecrawl) et un filtre à l’écran. Un PDF sans texte, ou dont le prénom et le nom sont séparés, est « à vérifier ».
- **2.3.4** : toutes les écritures d’un numéro sont reconnues. Un numéro absent du profil est signalé, masqué, s’il est dans les 90 caractères après le nom ou les 40 avant, dans toute la page.
- **2.3.5** : Journal officiel NC par la recherche de Leginova, questions `site:nc` ou `site:gouv.fr`, PDF ouvert à la bonne page. Limite connue : Leginova n’indexe pas les annonces légales de tous les anciens numéros.
