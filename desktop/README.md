# VibeForge 2 · alpha pour Windows x64

VibeForge rassemble des terminaux interactifs, sept générateurs paramétriques et une liaison facultative avec Roblox Studio. L’application utilise Tauri et le composant WebView2 de Windows. Elle n’embarque ni Chromium, ni les assistants, ni leurs modèles.

## Démarrer

1. Dans [Actions → VibeForge 2 • Windows](https://github.com/mooncity845-cell/VibeForge/actions/workflows/v2.yml?query=branch%3Av2), ouvre une compilation réussie de la branche `v2`. Connecte-toi à GitHub pour télécharger l’archive **VibeForge-2-Windows-x64**. Les archives sont conservées 30 jours.
2. Extrais le ZIP. Vérifie la provenance de l’installateur avant de lancer le fichier `x64-setup.exe`. Cette alpha est non signée. Tu peux comparer le résultat de `Get-FileHash .\VibeForge_2.0.0-alpha.1_x64-setup.exe` avec le SHA-256 du journal de compilation. L’installation concerne ton compte Windows. Si WebView2 manque, sa récupération nécessite Internet.
3. Lance VibeForge et choisis le dossier de ton jeu. Le premier lancement installe le plugin local. Pour essayer les ateliers, tu peux choisir un dossier vide et laisser le serveur éteint.
4. Si tu as déjà un CLI installé, choisis **Ajouter un agent**. Connecte-toi dans le terminal de ce fournisseur si nécessaire. Les comptes, quotas et conditions restent ceux du fournisseur. VibeForge ne demande aucune clé API. La présence d’un exécutable ne confirme ni la connexion ni les droits de ton compte.

## Agents

VibeForge cherche `codex`, `claude`, `opencode`, `grok`, `agy` et `powershell` dans le PATH et plusieurs dossiers utilisateur, avec prise en charge des lanceurs npm de Codex, Claude Code et OpenCode via Node. Redémarre l’application après un changement du PATH.

- **Ctrl + Maj + N** ouvre le choix des agents. Jusqu’à quatre terminaux peuvent rester actifs dans la fenêtre, tous projets confondus. Déplace un en-tête sur un autre pour les échanger. Fais glisser une séparation pour redimensionner les panneaux. Double-clique dessus pour rétablir les proportions.
- **Ctrl + K** recherche un projet, un agent ou un atelier hors du terminal. **Ctrl + Maj + C** copie la sélection du terminal.
- Le serveur MCP est lancé sur les flux standard par le CLI. Codex et Claude Code reçoivent leur configuration en argument, OpenCode v2 par variable d’environnement. Dans Réglages, **Activer MCP** propose un fichier de projet pour Grok (`.grok/config.toml`) et Antigravity (`.agents/mcp_config.json`). Les configurations existantes sont conservées. Ces fichiers peuvent contenir tes chemins Windows locaux. Vérifie-les avant de partager un projet.
- Pour un client configuré à la main, utilise le chemin de `vibeforge.exe` et les deux arguments `--mcp` et le chemin absolu du projet. Les 19 outils sont décrits dans [tools.json](src-tauri/src/tools.json). Les options et la prise en charge de MCP dépendent de la version du client.

Essaie cette demande dans un agent connecté à MCP.

> Utilise forge_3d pour créer un bâtiment de 3 niveaux, forge_2d pour créer une barre de vie et forge_sfx pour un son de clic. Vérifie avec list_assets et donne-moi les chemins des fichiers. Ne modifie pas Studio.

## Créer et retrouver les fichiers

**Carte** crée un relief à partir d’une graine. **Ateliers** donne accès aux six autres générateurs. **Assets** affiche les fichiers disponibles dans `.vibeforge/assets` avec leurs métadonnées. Actualise la liste après la création par un agent. Le bouton **Fichiers** ouvre ce dossier.

| Création | Résultat et utilisation |
| --- | --- |
| Bâtiment, colonne, arche, sphère, caisse et terrain | GLB avec couleurs par sommet, aperçu 3D orientable et import manuel dans Studio |
| Barre de vie, menu et inventaire | JSON convertible en ScreenGui dans StarterGui. Les comportements des boutons restent à programmer |
| Salut, marche et repos R6/R15 | Poses interpolées sur un mannequin simplifié. Vérifie le brouillon KeyframeSequence sur ton rig avant publication |
| Étincelles, fumée et éclats | Aperçu de particules et insertion d’un ParticleEmitter dans Studio |
| Bruitages et musique | Synthèse WAV mono à 22 050 Hz. Import manuel, avec les autorisations audio Roblox requises |

Ce sont des modèles paramétriques. Le rendu de l’aperçu peut différer de Studio. Les créations s’accumulent dans le dossier du jeu. L’interface liste au plus 500 entrées récentes.

## Connecter Studio

1. Relance Studio après la première ouverture de VibeForge. Dans **Mon jeu**, vérifie l’état du plugin, puis clique sur **Activer le serveur**.
2. Dans Studio, ouvre **Plugins → Sync V2 → Connecter cette scène**. Autorise la requête HTTP locale si Studio la demande. Vérifie la scène avec **Lire la scène**.
3. Le plugin démarre en lecture seule. Pour insérer une interface, une animation ou un effet depuis Assets, active les modifications dans le plugin, hors mode Play. Tous les agents ouverts partagent la même scène. Ne donne cet accès qu’à des projets et des agents de confiance. La lecture seule dans Studio ne limite pas l’accès des CLI aux fichiers locaux.
4. Déconnecte le plugin ou arrête le serveur après utilisation. Sa fermeture est automatique à la sortie de VibeForge. Les scripts créés sont des brouillons sans exécution automatique.

Le serveur écoute uniquement sur `127.0.0.1:49173`. Le plugin ne lance aucune requête avant la connexion. Garde privés les fichiers locaux `%LOCALAPPDATA%\Roblox\Plugins\VibeForgeSyncV2.rbxmx` et `%LOCALAPPDATA%\VibeForge2\sync.keys`. Pour retirer le plugin, ferme les deux applications puis supprime uniquement ce fichier rbxmx. Il sera réinstallé au prochain démarrage de VibeForge.

## Développement

Depuis `desktop`, avec Node 24, Rust stable MSVC, les outils C++ Windows et WebView2, lance les commandes suivantes.

```powershell
npm ci
node studio/package.cjs
npm test
cargo test --locked --release --manifest-path src-tauri/Cargo.toml
npm run tauri -- dev
```

Pour compiler après la fermeture de la fenêtre de développement, lance `npm run tauri -- build --bundles nsis -- --locked` puis `node tests/windows.cjs`. La CI contrôle le protocole MCP, les fichiers, le pseudo-terminal Windows et le démarrage de WebView2. Elle ne s’authentifie pas auprès des fournisseurs et ne lance pas Roblox Studio.
