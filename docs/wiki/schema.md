# Schéma et maintenance du wiki

Le wiki est versionné en Markdown et sert de mémoire persistante aux agents. Le code et les résultats des essais établissent les faits. Chaque information durable a une seule page de référence, que les autres pages citent par lien relatif.

1. **Consulter.** Lire l’index, l’état actif et la page du sujet avant d’agir. Suivre la référence vers le code ou la preuve si elle est nécessaire à la décision.
2. **Intégrer.** Déposer une synthèse dans la page du sujet. Indiquer la date, la révision ou la source, le contexte et la limite. Employer **observé** pour les résultats, **hypothèse** pour une explication à tester et **décision** pour un choix acté.
3. **Relier.** Ajouter une page à l’index si un sujet apparaît, puis relier les dépendances utiles. Utiliser des liens Markdown relatifs. Garder les données brutes hors dépôt et enregistrer seulement les identifiants de mesure nécessaires à leur recherche.
4. **Entretenir.** Mettre à jour l’état actif quand un statut change. Ajouter au journal une entrée datée pour un changement durable, une décision ou une correction importante. Vérifier les liens modifiés et `git diff --check` avant de clôturer.

Format du journal. `AAAA-MM-JJ — Résultat ou décision`. Ajouter une phrase, la page concernée et l’élément de preuve. Pour une correction, conserver la date et ajouter ce qui a changé. Voir la [politique des données](../asset-policy.md).
