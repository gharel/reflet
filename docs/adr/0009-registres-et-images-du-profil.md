# ADR 0009 : registres au nom du profil et comparaison d’images

- Statut : **accepté** le 16 décembre 2026 par l’utilisateur, avec les specs 015 et 016 (codé en 2.5.0).

## Contexte

L’ADR 0002 interdit la recherche d’une personne physique. Le nom du profil est celui de l’utilisateur : le chercher dans les registres publics reste dans le périmètre, comme la recherche sur le web (ADR 0005). Sa photo de profil est aussi une donnée exposée.

## Décision

- **Registres** : seuls le prénom et le nom du profil partent, vers la Recherche d’entreprises, le BODACC et le RIDET. L’année de naissance publiée est comparée sur l’ordinateur et n’est jamais envoyée. Une annonce qui nomme quelqu’un d’autre est montrée sans ce nom. Le journal ne garde que l’hôte.
- **Images** : Reflet compare des empreintes d’images, jamais des visages. Il ne garde ni image ni vignette, seulement l’empreinte, chiffrée. La comparaison part d’un clic et ne lit que les pages déjà trouvées.
- **Recherche inversée** : préparée, jamais lancée. Le clic de l’utilisateur transmet l’adresse de la photo au moteur.

## Conséquences

- Un gérant dont le registre ne publie pas l’année de naissance reste « homonyme possible ».
- Une photo recadrée, retournée ou retouchée peut échapper à la comparaison.
- Aucun service de reconnaissance de visages n’est ajouté, même sur demande.
