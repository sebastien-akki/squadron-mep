## 0.4.1 · 2026-12-09

- Le panneau MEP suit la langue choisie dans Squadron (Réglages › Préférences), depuis Squadron 0.86. Avant, il garde la langue de votre système.

## 0.4.0 · 2026-12-09

- Le panneau MEP est refait sur une seule feuille : les champs à gauche, les spécificités de déploiement à droite, et Préparer la MEP toujours visible en bas (Ctrl ↵).
- Les tickets de la MEP sont listés dans le panneau, avec leur titre et un lien vers Jira. Ajoutez un ticket hors de la requête par sa clé, ou retirez un ticket ajouté : l’agent les reçoit avec les autres.
- Quand plusieurs personnes correspondent au PO, un bouton par personne permet de choisir la bonne.
- Un tableau montre ce que l’agent fera avec ces réglages, mis à jour à la frappe, et l’état d’enregistrement s’affiche à côté du bouton (Ctrl S enregistre, Échap annule un champ).
- Ajoutez votre compte Jira ou Bitbucket depuis le panneau : le bouton ouvre son formulaire dans les Réglages.
- Le panneau et ses messages suivent votre langue ; ce que reçoit l’agent est en anglais.
- Demande Squadron 0.73.0 ou plus récent.

## 0.3.0 · 2026-12-03

- Spécificités de déploiement : un texte libre par projet dans le panneau MEP, pour ce que sa mise en production demande en plus de la procédure, comme une étape manuelle après le pipeline ou des vérifications avant Jira.
- L’agent le reçoit avec la procédure et le suit en priorité là où il la complète : s’il pose des conditions après la réussite du pipeline, la mise à jour Jira, le tag et le nettoyage les attendent. Laissé vide, rien ne change.

## 0.2.0 · 2026-11-30

- Après votre merge, l’agent suit le pipeline de déploiement Bitbucket : il vous en donne le lien, montre son avancée sur sa ligne dans Squadron et vous prévient quand l’étape en cours change.
- Jira n’est mis à jour, et main taguée et nettoyée, qu’une fois le déploiement réussi. S’il échoue, l’agent vous montre l’étape en échec et attend votre décision.
- Un compte Bitbucket (serveur api.bitbucket.org, jeton d’API en lecture seule) s’ajoute aux sites Jira dans Réglages › Extensions › MEP.

## 0.1.0 · 2026-11-27

- Première version : pour chaque projet, sa clé Jira et le statut qui veut dire bon pour la MEP.
- Préparer la MEP ouvre un agent qui liste vos tickets dans ce statut, vérifie que leurs features sont passées en staging et attend votre feu vert.
- L’agent crée la release depuis main, y merge les features, ouvre la PR vers main, puis après votre merge pose le tag, nettoie et merge main dans staging.
- Après le merge, l’agent commente les tickets Jira livrés, les passe dans le statut d’après MEP du projet et les réaffecte à son PO, avec un compte Jira de l’extension.
