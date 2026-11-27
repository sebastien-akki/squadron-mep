## 0.1.0 · 2026-11-27

- Première version : pour chaque projet, sa clé Jira et le statut qui veut dire bon pour la MEP.
- Préparer la MEP ouvre un agent qui liste vos tickets dans ce statut, vérifie que leurs features sont passées en staging et attend votre feu vert.
- L’agent crée la release depuis main, y merge les features, ouvre la PR vers main, puis après votre merge pose le tag, nettoie et merge main dans staging.
- Après le merge, l’agent commente les tickets Jira livrés, les passe dans le statut d’après MEP du projet et les réaffecte à son PO, avec un compte Jira de l’extension.
