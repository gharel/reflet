# ADR 0005 : recherche automatique à partir du profil

- Statut : **accepté** le 16 décembre 2026, à la demande de l’utilisateur (« fais les recherches et affiche ce que tu trouves », « automatise un maximum »). Codé en 2.2.0. Modifie les ADR 0002 et 0004 sur un point. **Le moteur a changé avant publication : Firecrawl, sans clé, remplace Brave Search (ADR 0006).** Le reste de la décision tient.

## Contexte

Les ADR 0002 et 0004 interdisaient toute lecture automatique des résultats : Reflet préparait des dizaines de recherches et l’utilisateur les ouvrait une par une. À l’usage, c’est un guide plus qu’un logiciel, et le travail prend des heures.

Google et Bing n’offrent pas leurs résultats à un logiciel sans contourner leurs conditions. Brave Search a une API publique et documentée (5 $ de crédit offert par mois, carte bancaire demandée, 5 $ les 1 000 requêtes ; lu le 16 décembre 2026).

## Décision

- Un bouton envoie toutes les recherches tirées du profil à l’API de Brave Search, avec la clé de l’utilisateur, puis lit une fois chaque page trouvée (60 au plus) et dit quelles données du profil elle montre.
- *(Remplacé par l’ADR 0007 en 2.3.0 : le bilan est gardé, chiffré.)* **Rien n’est enregistré** : ni les questions, ni les pages, ni le bilan. Le journal note seulement l’hôte appelé. Une page n’entre dans la base que si l’utilisateur clique sur « Demander le retrait ».
- Les hôtes des pages trouvées s’ajoutent à la liste blanche le temps de la lecture ; jamais une adresse IP ni un nom du réseau local.

## Ce qui reste interdit

- Un champ de recherche libre sur une personne, un second profil.
- L’annuaire inversé : un numéro n’est jamais cherché seul par la recherche automatique, toujours avec le nom du profil.
- Révéler un numéro inconnu : un numéro absent du profil est masqué dans les extraits. Reflet signale qu’il y en a un et donne la page à ouvrir.
- Envoyer la date de naissance ou l’adresse postale : elles sont comparées aux pages sur l’ordinateur seulement.

## Conséquences

- Le nom, les numéros, les adresses de courriel et les pseudos du profil partent vers Brave Search. L’écran le dit avant le premier clic.
- Reflet ne peut toujours pas prouver que le profil est celui de l’utilisateur. Les interdits ci-dessus limitent ce qu’un profil au nom d’un tiers apprendrait de plus qu’un moteur de recherche.

## Complément (2.3.3) : PDF liés

Reflet ouvre aussi les PDF vers lesquels pointe une page trouvée, si le profil figure dans le texte de cette page et si le PDF est sur le même site : 8 par page, 60 par vérification. Il ne garde que ceux où le profil figure.

## Complément (2.3.5) : Leginova

Le nom du profil part aussi vers la recherche de Leginova (gouvernement de la Nouvelle-Calédonie) si le profil est en Nouvelle-Calédonie. Un numéro du Journal officiel n’est gardé que si le profil figure dans son texte.

## Complément (2.6.1) : deux passes

Un numéro du profil n’est toujours cherché qu’avec le nom complet. Dans une page lue, il compte aussi près du nom de famille ou d’un pseudo du profil. Une seconde passe cherche le nom sur les sites où le profil figure déjà : le nom de ces sites part alors vers le moteur. Une adresse de courriel absente du profil suit la règle des numéros : signalée, masquée, jamais révélée.
