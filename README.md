# VibeForge 2 pour Windows

La branche `v2` contient la refonte native dans [desktop](desktop). Les agents utilisent sept moteurs de création via MCP. La fenêtre regroupe les terminaux et la bibliothèque de résultats. Le plugin Studio est intégré et la connexion est facultative.

**[Installation et guide de la version 2](desktop/README.md)** · [Compilations Windows x64](https://github.com/mooncity845-cell/VibeForge/actions/workflows/v2.yml?query=branch%3Av2)

---

# Ancienne application Electron

Les dossiers `app`, `core` et `studio` à la racine concernent uniquement la version 0.1.0. Les instructions ci-dessous ne s’appliquent qu’à cette version.

Un atelier IA local pour créer des jeux Roblox depuis Windows. Interface originale, sans terminal permanent et sans abonnement VibeForge. Les CLI et services IA externes conservent leurs propres comptes, conditions d'utilisation et quotas.

## Version 0.1.0 — alpha

- Cinq adaptateurs headless : Codex, Claude Code, OpenCode, Grok Build et Antigravity.
- Détection des exécutables locaux, conversations et reprise de session, choix facultatif du modèle, arrêt des tâches.
- Pont Roblox Studio local, code de jumelage aléatoire, autorisation d'écriture dans le plugin, historique d'annulation.
- 10 outils MCP : inspection, audit, architecture procédurale, routes, primitives 3D, KeyframeSequence, particules, audio spatial et scripts désactivés.
- CI Windows : installeur NSIS et version portable x64.

## Installer

1. Dans **Actions > Build Windows**, ouvrir un run réussi et télécharger l'artefact `VibeForge-Windows`. Aucun fichier .exe ne doit être considéré disponible avant compilation réussie.
2. Extraire le ZIP puis ouvrir l'installeur ou la version portable. L'alpha est non signée : Windows peut afficher un avertissement. Vérifier la provenance du fichier.
3. Installer et authentifier les CLI officiels souhaités. La détection ne garantit pas la connexion.
4. Dans VibeForge, choisir un dossier de projet dédié, puis **Assistants**. Pour Grok Build et Antigravity, cliquer sur **Activer MCP** après choix du projet. Les trois autres reçoivent leur configuration MCP temporaire à chaque tâche.
5. Dans **Roblox Studio**, installer le fichier `VibeForge.rbxmx` via l'app, dans le dossier des plugins locaux (Windows : %LOCALAPPDATA%/Roblox/Plugins). Redémarrer Studio, ouvrir le panneau VibeForge et saisir le port et le code affichés dans l'application. Accepter l'autorisation HTTP de localhost au besoin.
6. Activer les modifications dans le panneau Studio si souhaité. Essayer : « Crée un bâtiment tropical de 35×25 studs sur deux étages. »

## Développement

Node.js 24 et npm. Exécuter :

```sh
npm install
node studio/package-plugin.cjs
npm test
npm start
```

Sous Windows, `npm run build:win` produit les installateurs dans `dist/`.

## Sécurité et limites

- Aucune clé API VibeForge, aucun backend hébergé. Les CLI utilisent leurs mécanismes d'authentification propres. Les prompts sont traités par le fournisseur choisi. L'historique VibeForge est stocké localement.
- Choisir un projet dédié et fiable ; les CLI ont leurs permissions et configurations propres. Codex utilise le sandbox workspace-write, Antigravity le sandbox, aucune option de contournement intégral n'est ajoutée. Les outils Studio exigent le jumelage et l'autorisation d'écriture. Le serveur écoute uniquement sur 127.0.0.1 avec des jetons séparés et aléatoires. Le fichier local bridge.json contient un jeton de session, jamais à partager.
- Les objets générés sont des primitives Roblox modifiables ; ce n'est pas un moteur de génération neuronale de maillages ni un remplaçant complet de Blender. Les KeyframeSequence nécessitent une adaptation au rig, un test et une publication manuelle. L'audio utilise des assets existants dont l'utilisateur possède les droits. Les scripts sont des brouillons non exécutés automatiquement.
- Les versions de CLI évoluent : tester la compatibilité des commandes, de l'authentification, des permissions MCP, des sessions et des sorties JSON sur Windows. OpenCode cible le format de configuration actuel. L'autorisation des outils peut aussi nécessiter une configuration propre à chaque fournisseur.
- Le plugin doit être validé en conditions réelles dans Roblox Studio, notamment le support du fichier local et les permissions HTTP. Les tests Node couvrent les couches de géométrie, protocole, pont et adaptateurs ; ils ne prouvent pas la compatibilité de tous les assistants installés.
- Aucun droit de redistribution, aucune licence open source n'est accordée pour l'instant.

## Documentation de référence

- Codex : https://developers.openai.com/codex/noninteractive
- Claude Code : https://code.claude.com/docs/en/headless
- OpenCode : https://opencode.ai/docs/cli/commands
- Grok Build : https://github.com/xai-org/grok-build
- Antigravity : https://antigravity.google/docs/cli/headless/
- Roblox : https://create.roblox.com/docs/cloud-services/http-service

